use std::path::Path;

use malvision_core::VaultKind;
use rusqlite::Connection;

use crate::error::{VaultError, VaultResult};
use crate::fs_util::is_unc_path;

/// Current `.mvault` SQLite schema version (`PRAGMA user_version`).
pub const CURRENT_SCHEMA_VERSION: i64 = 1;

/// Default maximum character length enforced when validating entity names.
pub const MAX_ENTITY_NAME_LEN: usize = 128;

const SCHEMA_V1_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS vault_meta (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS folders (
    id TEXT PRIMARY KEY,
    parent_id TEXT NULL,
    name TEXT NOT NULL,
    icon TEXT NULL,
    color TEXT NULL,
    notes_markdown TEXT NOT NULL,
    sort_order INTEGER NOT NULL,
    sort_mode TEXT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS credentials (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    kind TEXT NOT NULL,
    username TEXT NOT NULL,
    domain TEXT NOT NULL,
    encrypted_secret BLOB NULL,
    description TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS connections (
    id TEXT PRIMARY KEY,
    folder_id TEXT NULL,
    credential_id TEXT NULL,
    name TEXT NOT NULL,
    protocol TEXT NOT NULL,
    host TEXT NOT NULL,
    port INTEGER NOT NULL,
    username TEXT NOT NULL,
    encrypted_secret BLOB NULL,
    protocol_config_json TEXT NOT NULL,
    wol_json TEXT NULL,
    icon TEXT NULL,
    color TEXT NULL,
    notes_markdown TEXT NOT NULL,
    is_priority INTEGER NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS tags (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    color TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS connection_tags (
    connection_id TEXT NOT NULL,
    tag_id TEXT NOT NULL,
    PRIMARY KEY (connection_id, tag_id)
);

CREATE TABLE IF NOT EXISTS snippets (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT NOT NULL,
    command TEXT NOT NULL,
    protocol_filter TEXT NULL,
    tags_json TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS personal_overrides (
    target_id TEXT PRIMARY KEY,
    target_kind TEXT NOT NULL,
    is_favorite INTEGER NOT NULL,
    is_pinned INTEGER NOT NULL,
    override_credential_id TEXT NULL,
    personal_notes_markdown TEXT NOT NULL,
    custom_color TEXT NULL,
    last_connected_at TEXT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS recent_connections (
    connection_id TEXT PRIMARY KEY,
    connected_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_folders_parent_id ON folders(parent_id);
CREATE INDEX IF NOT EXISTS idx_connections_folder_id ON connections(folder_id);
CREATE INDEX IF NOT EXISTS idx_connections_protocol ON connections(protocol);
CREATE INDEX IF NOT EXISTS idx_recent_connections_at ON recent_connections(connected_at DESC);
"#;

/// Applies safe SQLite pragmas depending on local vs SMB/shared mode.
/// Avoids unnecessary header writes when opening in read-only mode or when journal_mode already matches.
pub fn configure_pragmas(
    conn: &Connection,
    kind: VaultKind,
    path: &Path,
    read_only: bool,
) -> VaultResult<()> {
    let smb_safe = kind == VaultKind::Shared || is_unc_path(path);
    let busy_ms = if smb_safe { 8000 } else { 5000 };
    conn.busy_timeout(std::time::Duration::from_millis(busy_ms))?;
    // Borne le cache de pages SQLite à 1 MiB par coffre ouvert (lecture seule incluse).
    let _ = conn.execute_batch("PRAGMA cache_size = -1024;");

    if read_only {
        return Ok(());
    }

    let target_mode = if smb_safe { "delete" } else { "wal" };
    let current_mode: String = conn.query_row("PRAGMA journal_mode", [], |row| row.get(0))?;
    if !current_mode.eq_ignore_ascii_case(target_mode) {
        let _: String =
            conn.query_row(&format!("PRAGMA journal_mode = {target_mode}"), [], |r| {
                r.get(0)
            })?;
    }

    if smb_safe {
        conn.execute_batch("PRAGMA synchronous = FULL;")?;
    } else {
        conn.execute_batch("PRAGMA synchronous = NORMAL;")?;
    }

    Ok(())
}

/// Returns `true` if `column` exists on `table` (via `PRAGMA table_info`).
pub fn table_has_column(conn: &Connection, table: &str, column: &str) -> VaultResult<bool> {
    let mut stmt = conn.prepare(&format!("PRAGMA table_info(\"{table}\")"))?;
    let rows = stmt.query_map([], |row| row.get::<_, String>(1))?;
    for row in rows {
        if row?.eq_ignore_ascii_case(column) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Validates schema version and creates/migrates tables up to `CURRENT_SCHEMA_VERSION`.
pub fn initialize_and_migrate(conn: &mut Connection, read_only: bool) -> VaultResult<()> {
    let user_version: i64 = conn.query_row("PRAGMA user_version", [], |row| row.get(0))?;

    if user_version > CURRENT_SCHEMA_VERSION {
        return Err(VaultError::SchemaTooNew {
            found: user_version,
            supported: CURRENT_SCHEMA_VERSION,
        });
    }

    if user_version == CURRENT_SCHEMA_VERSION {
        if !read_only && !table_has_column(conn, "folders", "sort_mode")? {
            conn.execute("ALTER TABLE folders ADD COLUMN sort_mode TEXT NULL", [])?;
        }
        return Ok(());
    }

    if read_only {
        return Err(VaultError::InvalidState(
            "cannot initialize an empty or older vault opened in read-only mode".into(),
        ));
    }

    let tx = conn.transaction()?;
    if user_version == 0 {
        tx.execute_batch(SCHEMA_V1_SQL)?;
        tx.pragma_update(None, "user_version", CURRENT_SCHEMA_VERSION)?;
    }
    tx.commit()?;

    Ok(())
}
