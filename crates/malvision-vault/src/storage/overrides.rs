use chrono::{DateTime, Utc};
use malvision_core::{
    ConnectionId, CredentialId, FolderId, OverrideTarget, PersonalOverride, VaultId,
};
use rusqlite::{OptionalExtension, Row, params};

use crate::error::{VaultError, VaultResult};
use crate::storage::{VaultStore, parse_dt, parse_uuid};

const MAX_RECENT_CONNECTIONS: i64 = 50;

/// Entry stored in the local `recent_connections` table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecentEntry {
    pub connection_id: ConnectionId,
    pub connected_at: DateTime<Utc>,
}

impl VaultStore {
    /// Inserts or updates a personal overlay targeting a connection or folder in any vault.
    pub fn upsert_personal_override(
        &mut self,
        mut ov: PersonalOverride,
    ) -> VaultResult<PersonalOverride> {
        self.require_writable()?;
        self.require_unlocked()?;
        ov.updated_at = Utc::now();

        let (target_id, target_kind) = serialize_target(ov.target);
        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO personal_overrides (
                target_id, target_kind, is_favorite, is_pinned, override_credential_id,
                personal_notes_markdown, custom_color, last_connected_at, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
             ON CONFLICT(target_id) DO UPDATE SET
                target_kind = excluded.target_kind,
                is_favorite = excluded.is_favorite,
                is_pinned = excluded.is_pinned,
                override_credential_id = excluded.override_credential_id,
                personal_notes_markdown = excluded.personal_notes_markdown,
                custom_color = excluded.custom_color,
                last_connected_at = excluded.last_connected_at,
                updated_at = excluded.updated_at",
            params![
                target_id,
                target_kind,
                i64::from(ov.is_favorite),
                i64::from(ov.is_pinned),
                ov.override_credential_id.map(|id| id.to_string()),
                ov.personal_notes_markdown.as_deref().unwrap_or(""),
                ov.custom_color,
                ov.last_connected_at.map(|dt| dt.to_rfc3339()),
                ov.updated_at.to_rfc3339(),
            ],
        )?;
        let rev = Self::bump_revision_tx(&tx)?;
        tx.commit()?;
        self.record_local_revision(rev)?;
        Ok(ov)
    }

    /// Fetches a single personal override by target.
    pub fn get_personal_override(
        &self,
        target: OverrideTarget,
    ) -> VaultResult<Option<PersonalOverride>> {
        self.require_unlocked()?;
        let (target_id, _) = serialize_target(target);
        let vault_id = self.vault_id;
        self.conn
            .query_row(
                "SELECT target_id, target_kind, is_favorite, is_pinned, override_credential_id,
                        personal_notes_markdown, custom_color, last_connected_at, updated_at
                 FROM personal_overrides WHERE target_id = ?1",
                params![target_id],
                |row| Ok(map_override_row(row, vault_id)),
            )
            .optional()?
            .transpose()
    }

    /// Lists all personal overrides stored in this vault.
    pub fn list_personal_overrides(&self) -> VaultResult<Vec<PersonalOverride>> {
        self.require_unlocked()?;
        let vault_id = self.vault_id;
        let mut stmt = self.conn.prepare(
            "SELECT target_id, target_kind, is_favorite, is_pinned, override_credential_id,
                    personal_notes_markdown, custom_color, last_connected_at, updated_at
             FROM personal_overrides",
        )?;
        let rows = stmt.query_map([], |row| Ok(map_override_row(row, vault_id)))?;
        let mut out = Vec::new();
        for item in rows {
            out.push(item??);
        }
        Ok(out)
    }

    /// Deletes a personal override by target.
    pub fn delete_personal_override(&mut self, target: OverrideTarget) -> VaultResult<()> {
        self.require_writable()?;
        self.require_unlocked()?;
        let (target_id, _) = serialize_target(target);
        let tx = self.conn.transaction()?;
        tx.execute(
            "DELETE FROM personal_overrides WHERE target_id = ?1",
            params![target_id],
        )?;
        let rev = Self::bump_revision_tx(&tx)?;
        tx.commit()?;
        self.record_local_revision(rev)?;
        Ok(())
    }

    /// Records a connection timestamp and caps `recent_connections` at the 50 most recent entries.
    pub fn record_recent_connection(
        &mut self,
        connection_id: ConnectionId,
        connected_at: DateTime<Utc>,
    ) -> VaultResult<()> {
        self.require_writable()?;
        self.require_unlocked()?;
        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO recent_connections (connection_id, connected_at) VALUES (?1, ?2)
             ON CONFLICT(connection_id) DO UPDATE SET connected_at = excluded.connected_at",
            params![connection_id.to_string(), connected_at.to_rfc3339()],
        )?;
        tx.execute(
            "DELETE FROM recent_connections WHERE connection_id NOT IN (
                SELECT connection_id FROM recent_connections ORDER BY connected_at DESC LIMIT ?1
             )",
            params![MAX_RECENT_CONNECTIONS],
        )?;
        let rev = Self::bump_revision_tx(&tx)?;
        tx.commit()?;
        self.record_local_revision(rev)?;
        Ok(())
    }

    /// Lists up to 50 recent connections ordered most-recent first.
    pub fn list_recent_connections(&self) -> VaultResult<Vec<RecentEntry>> {
        self.require_unlocked()?;
        let mut stmt = self.conn.prepare(
            "SELECT connection_id, connected_at FROM recent_connections
             ORDER BY connected_at DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![MAX_RECENT_CONNECTIONS], |row| {
            let id_str: String = row.get(0)?;
            let at_str: String = row.get(1)?;
            Ok((id_str, at_str))
        })?;
        let mut out = Vec::new();
        for item in rows {
            let (id_str, at_str) = item?;
            out.push(RecentEntry {
                connection_id: ConnectionId::from_uuid(parse_uuid(&id_str)?),
                connected_at: parse_dt(&at_str)?,
            });
        }
        Ok(out)
    }
}

fn serialize_target(target: OverrideTarget) -> (String, &'static str) {
    match target {
        OverrideTarget::Connection(id) => (id.to_string(), "connection"),
        OverrideTarget::Folder(id) => (id.to_string(), "folder"),
    }
}

fn map_override_row(row: &Row<'_>, vault_id: VaultId) -> VaultResult<PersonalOverride> {
    let target_id: String = row.get(0)?;
    let target_kind: String = row.get(1)?;
    let is_fav: i64 = row.get(2)?;
    let is_pin: i64 = row.get(3)?;
    let cred_raw: Option<String> = row.get(4)?;
    let notes_raw: String = row.get(5)?;
    let custom_color: Option<String> = row.get(6)?;
    let last_conn_raw: Option<String> = row.get(7)?;
    let updated_raw: String = row.get(8)?;

    let target_uuid = parse_uuid(&target_id)?;
    let target = match target_kind.as_str() {
        "connection" => OverrideTarget::Connection(ConnectionId::from_uuid(target_uuid)),
        "folder" => OverrideTarget::Folder(FolderId::from_uuid(target_uuid)),
        other => {
            return Err(VaultError::InvalidState(format!(
                "unknown override target_kind '{other}'"
            )));
        }
    };

    Ok(PersonalOverride {
        target,
        source_vault_id: vault_id,
        is_favorite: is_fav != 0,
        is_pinned: is_pin != 0,
        override_credential_id: match cred_raw {
            Some(s) => Some(CredentialId::from_uuid(parse_uuid(&s)?)),
            None => None,
        },
        personal_notes_markdown: (!notes_raw.is_empty()).then_some(notes_raw),
        custom_color,
        last_connected_at: last_conn_raw.as_deref().map(parse_dt).transpose()?,
        updated_at: parse_dt(&updated_raw)?,
    })
}
