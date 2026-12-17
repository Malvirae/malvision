use chrono::Utc;
use malvision_core::{
    ConnectionId, Snippet, SnippetId, Tag, TagId, VaultId, validate_non_empty_name,
};
use rusqlite::{OptionalExtension, Row, params};

use crate::error::{VaultError, VaultResult};
use crate::schema::MAX_ENTITY_NAME_LEN;
use crate::storage::connections::{
    parse_protocol, replace_conn_tags_tx as write_connection_tags_tx,
    serialize_conn_protocol as serialize_protocol,
};
use crate::storage::{VaultStore, parse_dt, parse_uuid};

impl VaultStore {
    /// Creates or updates a tag in this vault.
    pub fn upsert_tag(&mut self, mut tag: Tag) -> VaultResult<Tag> {
        self.require_writable()?;
        self.require_unlocked()?;
        if tag.vault_id != self.vault_id {
            return Err(VaultError::InvalidState(
                "tag vault_id does not match target store".into(),
            ));
        }
        tag.name = validate_non_empty_name("tag name", &tag.name, MAX_ENTITY_NAME_LEN)?;

        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO tags (id, name, color) VALUES (?1, ?2, ?3)
             ON CONFLICT(id) DO UPDATE SET name = excluded.name, color = excluded.color",
            params![tag.id.to_string(), tag.name, tag.color],
        )?;
        let rev = Self::bump_revision_tx(&tx)?;
        tx.commit()?;
        self.record_local_revision(rev)?;
        Ok(tag)
    }

    /// Lists all tags in this vault ordered by name.
    pub fn list_tags(&self) -> VaultResult<Vec<Tag>> {
        self.require_unlocked()?;
        let vault_id = self.vault_id;
        let mut stmt = self
            .conn
            .prepare("SELECT id, name, color FROM tags ORDER BY name COLLATE NOCASE ASC")?;
        let rows = stmt.query_map([], |row| Ok(map_tag_row(row, vault_id)))?;
        let mut out = Vec::new();
        for item in rows {
            out.push(item??);
        }
        Ok(out)
    }

    /// Deletes a tag and clears its associations from `connection_tags`.
    pub fn delete_tag(&mut self, id: TagId) -> VaultResult<()> {
        self.require_writable()?;
        self.require_unlocked()?;
        let id_str = id.to_string();
        let tx = self.conn.transaction()?;
        tx.execute(
            "DELETE FROM connection_tags WHERE tag_id = ?1",
            params![id_str],
        )?;
        let deleted = tx.execute("DELETE FROM tags WHERE id = ?1", params![id_str])?;
        if deleted == 0 {
            return Err(VaultError::EntityNotFound(format!("tag {id}")));
        }
        let rev = Self::bump_revision_tx(&tx)?;
        tx.commit()?;
        self.record_local_revision(rev)?;
        Ok(())
    }

    /// Replaces the tag set assigned to a connection within this vault.
    pub fn set_connection_tags(
        &mut self,
        connection_id: ConnectionId,
        tags: &[TagId],
    ) -> VaultResult<()> {
        self.require_writable()?;
        self.require_unlocked()?;
        let exists: Option<String> = self
            .conn
            .query_row(
                "SELECT id FROM connections WHERE id = ?1",
                params![connection_id.to_string()],
                |row| row.get(0),
            )
            .optional()?;
        if exists.is_none() {
            return Err(VaultError::EntityNotFound(format!(
                "connection {connection_id}"
            )));
        }

        let tx = self.conn.transaction()?;
        write_connection_tags_tx(&tx, connection_id, tags)?;
        tx.execute(
            "UPDATE connections SET updated_at = ?2 WHERE id = ?1",
            params![connection_id.to_string(), Utc::now().to_rfc3339()],
        )?;
        let rev = Self::bump_revision_tx(&tx)?;
        tx.commit()?;
        self.record_local_revision(rev)?;
        Ok(())
    }

    /// Inserts a new command snippet.
    pub fn create_snippet(&mut self, mut snippet: Snippet) -> VaultResult<Snippet> {
        self.require_writable()?;
        self.require_unlocked()?;
        if snippet.vault_id != self.vault_id {
            return Err(VaultError::InvalidState(
                "snippet vault_id does not match target store".into(),
            ));
        }
        snippet.name = validate_non_empty_name("snippet name", &snippet.name, MAX_ENTITY_NAME_LEN)?;
        let tags_json = serde_json::to_string(&snippet.tags)?;

        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO snippets (id, name, description, command, protocol_filter, tags_json, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                snippet.id.to_string(),
                snippet.name,
                snippet.description,
                snippet.command,
                snippet.protocol_filter.map(serialize_protocol),
                tags_json,
                snippet.created_at.to_rfc3339(),
                snippet.updated_at.to_rfc3339(),
            ],
        )?;
        let rev = Self::bump_revision_tx(&tx)?;
        tx.commit()?;
        self.record_local_revision(rev)?;
        Ok(snippet)
    }

    /// Fetches a snippet by ID.
    pub fn get_snippet(&self, id: SnippetId) -> VaultResult<Option<Snippet>> {
        self.require_unlocked()?;
        let vault_id = self.vault_id;
        self.conn
            .query_row(
                "SELECT id, name, description, command, protocol_filter, tags_json, created_at, updated_at
                 FROM snippets WHERE id = ?1",
                params![id.to_string()],
                |row| Ok(map_snippet_row(row, vault_id)),
            )
            .optional()?
            .transpose()
    }

    /// Lists all snippets in this vault ordered by name.
    pub fn list_snippets(&self) -> VaultResult<Vec<Snippet>> {
        self.require_unlocked()?;
        let vault_id = self.vault_id;
        let mut stmt = self.conn.prepare(
            "SELECT id, name, description, command, protocol_filter, tags_json, created_at, updated_at
             FROM snippets ORDER BY name COLLATE NOCASE ASC",
        )?;
        let rows = stmt.query_map([], |row| Ok(map_snippet_row(row, vault_id)))?;
        let mut out = Vec::new();
        for item in rows {
            out.push(item??);
        }
        Ok(out)
    }

    /// Updates an existing snippet.
    pub fn update_snippet(&mut self, mut snippet: Snippet) -> VaultResult<Snippet> {
        self.require_writable()?;
        self.require_unlocked()?;
        if snippet.vault_id != self.vault_id {
            return Err(VaultError::InvalidState(
                "snippet vault_id does not match target store".into(),
            ));
        }
        snippet.name = validate_non_empty_name("snippet name", &snippet.name, MAX_ENTITY_NAME_LEN)?;
        snippet.updated_at = Utc::now();
        let tags_json = serde_json::to_string(&snippet.tags)?;

        let tx = self.conn.transaction()?;
        let updated = tx.execute(
            "UPDATE snippets SET name = ?2, description = ?3, command = ?4, protocol_filter = ?5,
             tags_json = ?6, updated_at = ?7 WHERE id = ?1",
            params![
                snippet.id.to_string(),
                snippet.name,
                snippet.description,
                snippet.command,
                snippet.protocol_filter.map(serialize_protocol),
                tags_json,
                snippet.updated_at.to_rfc3339(),
            ],
        )?;
        if updated == 0 {
            return Err(VaultError::EntityNotFound(format!(
                "snippet {}",
                snippet.id
            )));
        }
        let rev = Self::bump_revision_tx(&tx)?;
        tx.commit()?;
        self.record_local_revision(rev)?;
        Ok(snippet)
    }

    /// Deletes a snippet by ID.
    pub fn delete_snippet(&mut self, id: SnippetId) -> VaultResult<()> {
        self.require_writable()?;
        self.require_unlocked()?;
        let tx = self.conn.transaction()?;
        let deleted = tx.execute(
            "DELETE FROM snippets WHERE id = ?1",
            params![id.to_string()],
        )?;
        if deleted == 0 {
            return Err(VaultError::EntityNotFound(format!("snippet {id}")));
        }
        let rev = Self::bump_revision_tx(&tx)?;
        tx.commit()?;
        self.record_local_revision(rev)?;
        Ok(())
    }
}

fn map_tag_row(row: &Row<'_>, vault_id: VaultId) -> VaultResult<Tag> {
    let id_str: String = row.get(0)?;
    Ok(Tag {
        id: TagId::from_uuid(parse_uuid(&id_str)?),
        vault_id,
        name: row.get(1)?,
        color: row.get(2)?,
    })
}

fn map_snippet_row(row: &Row<'_>, vault_id: VaultId) -> VaultResult<Snippet> {
    let id_str: String = row.get(0)?;
    let proto_opt: Option<String> = row.get(4)?;
    let tags_json: String = row.get(5)?;
    let created_raw: String = row.get(6)?;
    let updated_raw: String = row.get(7)?;

    Ok(Snippet {
        id: SnippetId::from_uuid(parse_uuid(&id_str)?),
        vault_id,
        name: row.get(1)?,
        description: row.get(2)?,
        command: row.get(3)?,
        protocol_filter: proto_opt.map(|s| parse_protocol(&s)).transpose()?,
        tags: serde_json::from_str(&tags_json)?,
        created_at: parse_dt(&created_raw)?,
        updated_at: parse_dt(&updated_raw)?,
    })
}
