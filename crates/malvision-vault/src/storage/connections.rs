use std::collections::HashMap;

use chrono::Utc;
use malvision_core::{Connection, ConnectionId, FolderId, TagId};
use malvision_crypto::SecretString;
use rusqlite::{OptionalExtension, params};

use crate::error::{SecretUpdate, VaultError, VaultResult};
use crate::storage::connections_codec::{
    map_connection_row, serialize_protocol, write_connection_tags_tx,
};
pub(crate) use crate::storage::connections_codec::{
    parse_protocol, serialize_protocol as serialize_conn_protocol,
    write_connection_tags_tx as replace_conn_tags_tx,
};
use crate::storage::{VaultStore, parse_uuid};

impl VaultStore {
    /// Creates a connection with an optional inline secret encrypted using the vault DEK + AAD.
    pub fn create_connection(
        &mut self,
        conn_item: Connection,
        inline_secret: Option<&SecretString>,
    ) -> VaultResult<Connection> {
        self.require_writable()?;
        if conn_item.vault_id != self.vault_id {
            return Err(VaultError::InvalidState(
                "connection vault_id does not match target store".into(),
            ));
        }
        conn_item.validate()?;

        let key = self.require_unlocked()?;
        let aad = Self::connection_aad(self.vault_id, conn_item.id);
        let encrypted_blob: Option<Vec<u8>> = match inline_secret {
            Some(s) => Some(key.encrypt_secret(s.expose_secret().as_bytes(), &aad)?),
            None => None,
        };

        let config_json = serde_json::to_string(&conn_item.protocol_config)?;
        let wol_json = conn_item
            .wol
            .as_ref()
            .map(serde_json::to_string)
            .transpose()?;

        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO connections (
                id, folder_id, credential_id, name, protocol, host, port, username,
                encrypted_secret, protocol_config_json, wol_json, icon, color,
                notes_markdown, is_priority, created_at, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)",
            params![
                conn_item.id.to_string(),
                conn_item.folder_id.map(|id| id.to_string()),
                conn_item.credential_id.map(|id| id.to_string()),
                conn_item.name,
                serialize_protocol(conn_item.protocol),
                conn_item.host,
                i64::from(conn_item.port.unwrap_or(0)),
                conn_item.username.as_deref().unwrap_or(""),
                encrypted_blob,
                config_json,
                wol_json,
                conn_item.icon,
                conn_item.color,
                conn_item.notes_markdown,
                i64::from(conn_item.is_priority),
                conn_item.created_at.to_rfc3339(),
                conn_item.updated_at.to_rfc3339(),
            ],
        )?;
        write_connection_tags_tx(&tx, conn_item.id, &conn_item.tags)?;
        let rev = Self::bump_revision_tx(&tx)?;
        tx.commit()?;
        self.record_local_revision(rev)?;
        Ok(conn_item)
    }

    /// Fetches a connection by ID (including its tag IDs).
    pub fn get_connection(&self, id: ConnectionId) -> VaultResult<Option<Connection>> {
        self.require_unlocked()?;
        let vault_id = self.vault_id;
        let maybe_conn = self
            .conn
            .query_row(
                "SELECT id, folder_id, credential_id, name, protocol, host, port, username,
                        protocol_config_json, wol_json, icon, color, notes_markdown,
                        is_priority, created_at, updated_at
                 FROM connections WHERE id = ?1",
                params![id.to_string()],
                |row| Ok(map_connection_row(row, vault_id)),
            )
            .optional()?
            .transpose()?;

        let Some(mut conn_item) = maybe_conn else {
            return Ok(None);
        };
        conn_item.tags = self.load_tags_for_connection(id)?;
        Ok(Some(conn_item))
    }

    /// Lists all connections in this vault ordered by priority desc, then name.
    pub fn list_connections(&self) -> VaultResult<Vec<Connection>> {
        self.require_unlocked()?;
        let vault_id = self.vault_id;
        let mut tag_map = self.load_all_connection_tags()?;
        let mut stmt = self.conn.prepare(
            "SELECT id, folder_id, credential_id, name, protocol, host, port, username,
                    protocol_config_json, wol_json, icon, color, notes_markdown,
                    is_priority, created_at, updated_at
             FROM connections ORDER BY is_priority DESC, name COLLATE NOCASE ASC",
        )?;
        let rows = stmt.query_map([], |row| Ok(map_connection_row(row, vault_id)))?;
        let mut out = Vec::new();
        for item in rows {
            let mut conn_item = item??;
            if let Some(tags) = tag_map.remove(&conn_item.id) {
                conn_item.tags = tags;
            }
            out.push(conn_item);
        }
        Ok(out)
    }

    /// Returns whether the connection has an inline encrypted secret stored.
    pub fn has_inline_secret(&self, id: ConnectionId) -> VaultResult<bool> {
        self.require_unlocked()?;
        let has_blob: Option<i64> = self
            .conn
            .query_row(
                "SELECT encrypted_secret IS NOT NULL FROM connections WHERE id = ?1",
                params![id.to_string()],
                |row| row.get(0),
            )
            .optional()?;
        match has_blob {
            Some(v) => Ok(v != 0),
            None => Err(VaultError::EntityNotFound(format!("connection {id}"))),
        }
    }

    /// Decrypts the connection's inline secret if present.
    pub fn decrypt_inline_secret(&self, id: ConnectionId) -> VaultResult<Option<SecretString>> {
        let key = self.require_unlocked()?;
        let blob: Option<Vec<u8>> = self
            .conn
            .query_row(
                "SELECT encrypted_secret FROM connections WHERE id = ?1",
                params![id.to_string()],
                |row| row.get(0),
            )
            .optional()?
            .ok_or_else(|| VaultError::EntityNotFound(format!("connection {id}")))?;

        match blob {
            Some(bytes) => {
                let aad = Self::connection_aad(self.vault_id, id);
                let secret = key.decrypt_secret(&bytes, &aad)?;
                let utf8 = std::str::from_utf8(secret.as_bytes()).map_err(|_| {
                    VaultError::InvalidState(
                        "decrypted connection secret is not valid UTF-8".into(),
                    )
                })?;
                Ok(Some(SecretString::new(utf8.to_string())))
            }
            None => Ok(None),
        }
    }

    /// Updates a connection and optionally updates its inline encrypted secret.
    pub fn update_connection(
        &mut self,
        mut conn_item: Connection,
        secret_update: SecretUpdate,
    ) -> VaultResult<Connection> {
        self.require_writable()?;
        if conn_item.vault_id != self.vault_id {
            return Err(VaultError::InvalidState(
                "connection vault_id does not match target store".into(),
            ));
        }
        conn_item.validate()?;
        conn_item.updated_at = Utc::now();

        let existing_blob: Option<Vec<u8>> = self
            .conn
            .query_row(
                "SELECT encrypted_secret FROM connections WHERE id = ?1",
                params![conn_item.id.to_string()],
                |row| row.get(0),
            )
            .optional()?
            .ok_or_else(|| VaultError::EntityNotFound(format!("connection {}", conn_item.id)))?;

        let key = self.require_unlocked()?;
        let next_blob = match secret_update {
            SecretUpdate::Keep => existing_blob,
            SecretUpdate::Clear => None,
            SecretUpdate::Set(s) => {
                let aad = Self::connection_aad(self.vault_id, conn_item.id);
                Some(key.encrypt_secret(s.expose_secret().as_bytes(), &aad)?)
            }
        };

        let config_json = serde_json::to_string(&conn_item.protocol_config)?;
        let wol_json = conn_item
            .wol
            .as_ref()
            .map(serde_json::to_string)
            .transpose()?;

        let tx = self.conn.transaction()?;
        tx.execute(
            "UPDATE connections SET
                folder_id = ?2, credential_id = ?3, name = ?4, protocol = ?5, host = ?6,
                port = ?7, username = ?8, encrypted_secret = ?9, protocol_config_json = ?10,
                wol_json = ?11, icon = ?12, color = ?13, notes_markdown = ?14,
                is_priority = ?15, updated_at = ?16
             WHERE id = ?1",
            params![
                conn_item.id.to_string(),
                conn_item.folder_id.map(|id| id.to_string()),
                conn_item.credential_id.map(|id| id.to_string()),
                conn_item.name,
                serialize_protocol(conn_item.protocol),
                conn_item.host,
                i64::from(conn_item.port.unwrap_or(0)),
                conn_item.username.as_deref().unwrap_or(""),
                next_blob,
                config_json,
                wol_json,
                conn_item.icon,
                conn_item.color,
                conn_item.notes_markdown,
                i64::from(conn_item.is_priority),
                conn_item.updated_at.to_rfc3339(),
            ],
        )?;
        write_connection_tags_tx(&tx, conn_item.id, &conn_item.tags)?;
        let rev = Self::bump_revision_tx(&tx)?;
        tx.commit()?;
        self.record_local_revision(rev)?;
        Ok(conn_item)
    }

    /// Moves a connection into another folder (which may live in this vault or a shared vault).
    pub fn move_connection(
        &mut self,
        id: ConnectionId,
        folder_id: Option<FolderId>,
    ) -> VaultResult<Connection> {
        let mut conn_item = self
            .get_connection(id)?
            .ok_or_else(|| VaultError::EntityNotFound(format!("connection {id}")))?;
        conn_item.folder_id = folder_id;
        self.update_connection(conn_item, SecretUpdate::Keep)
    }

    /// Duplicates a connection completely (protocol config, WoL, tags, and re-encrypted inline secret).
    pub fn duplicate_connection(
        &mut self,
        id: ConnectionId,
        new_name: Option<String>,
    ) -> VaultResult<Connection> {
        self.require_writable()?;
        let source = self
            .get_connection(id)?
            .ok_or_else(|| VaultError::EntityNotFound(format!("connection {id}")))?;
        let inline_secret = self.decrypt_inline_secret(id)?;

        let now = Utc::now();
        let copy = Connection {
            id: ConnectionId::new(),
            vault_id: self.vault_id,
            folder_id: source.folder_id,
            credential_id: source.credential_id,
            name: new_name.unwrap_or_else(|| format!("{} (Copy)", source.name)),
            protocol: source.protocol,
            host: source.host,
            port: source.port,
            username: source.username,
            protocol_config: source.protocol_config,
            wol: source.wol,
            tags: source.tags,
            icon: source.icon,
            color: source.color,
            notes_markdown: source.notes_markdown,
            is_priority: source.is_priority,
            created_at: now,
            updated_at: now,
        };

        self.create_connection(copy, inline_secret.as_ref())
    }

    /// Deletes a connection and its local tag/recent entries.
    pub fn delete_connection(&mut self, id: ConnectionId) -> VaultResult<()> {
        self.require_writable()?;
        self.require_unlocked()?;
        let id_str = id.to_string();
        let tx = self.conn.transaction()?;
        tx.execute(
            "DELETE FROM connection_tags WHERE connection_id = ?1",
            params![id_str],
        )?;
        tx.execute(
            "DELETE FROM recent_connections WHERE connection_id = ?1",
            params![id_str],
        )?;
        let deleted = tx.execute("DELETE FROM connections WHERE id = ?1", params![id_str])?;
        if deleted == 0 {
            return Err(VaultError::EntityNotFound(format!("connection {id}")));
        }
        let rev = Self::bump_revision_tx(&tx)?;
        tx.commit()?;
        self.record_local_revision(rev)?;
        Ok(())
    }

    fn load_tags_for_connection(&self, id: ConnectionId) -> VaultResult<Vec<TagId>> {
        let mut stmt = self.conn.prepare(
            "SELECT tag_id FROM connection_tags WHERE connection_id = ?1 ORDER BY tag_id",
        )?;
        let rows = stmt.query_map(params![id.to_string()], |row| row.get::<_, String>(0))?;
        let mut tags = Vec::new();
        for item in rows {
            tags.push(TagId::from_uuid(parse_uuid(&item?)?));
        }
        Ok(tags)
    }

    fn load_all_connection_tags(&self) -> VaultResult<HashMap<ConnectionId, Vec<TagId>>> {
        let mut stmt = self
            .conn
            .prepare("SELECT connection_id, tag_id FROM connection_tags ORDER BY tag_id")?;
        let rows = stmt.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        let mut map: HashMap<ConnectionId, Vec<TagId>> = HashMap::new();
        for item in rows {
            let (conn_s, tag_s) = item?;
            let conn_id = ConnectionId::from_uuid(parse_uuid(&conn_s)?);
            let tag_id = TagId::from_uuid(parse_uuid(&tag_s)?);
            map.entry(conn_id).or_default().push(tag_id);
        }
        Ok(map)
    }
}
