use std::collections::HashSet;

use chrono::{DateTime, Utc};
use rusqlite::types::ValueRef;
use rusqlite::{Connection as SqlConnection, Row, params};

use crate::error::{VaultError, VaultResult};

pub(crate) struct V1FolderRow {
    pub(crate) id: i64,
    pub(crate) parent_id: Option<i64>,
    pub(crate) name: String,
    pub(crate) sort_order: i32,
    pub(crate) is_pinned: bool,
    pub(crate) created_at: DateTime<Utc>,
    pub(crate) updated_at: DateTime<Utc>,
}

pub(crate) struct V1CredRow {
    pub(crate) id: i64,
    pub(crate) name: String,
    pub(crate) username: String,
    pub(crate) domain: Option<String>,
    pub(crate) encrypted_password: Option<Vec<u8>>,
    pub(crate) description: String,
    pub(crate) created_at: DateTime<Utc>,
    pub(crate) updated_at: DateTime<Utc>,
}

pub(crate) struct V1ConnRow {
    pub(crate) folder_id: Option<i64>,
    pub(crate) credential_id: Option<i64>,
    pub(crate) name: String,
    pub(crate) protocol: String,
    pub(crate) host: String,
    pub(crate) port: i64,
    pub(crate) username: String,
    pub(crate) domain: String,
    pub(crate) description: String,
    pub(crate) is_favorite: bool,
    pub(crate) is_pinned: bool,
    pub(crate) save_password: bool,
    pub(crate) encrypted_password: Option<Vec<u8>>,
    pub(crate) dynamic_resolution: bool,
    pub(crate) redirect_clipboard: bool,
    pub(crate) is_priority: bool,
    pub(crate) created_at: DateTime<Utc>,
    pub(crate) updated_at: DateTime<Utc>,
    pub(crate) last_connected_at: Option<DateTime<Utc>>,
    pub(crate) wol_host: Option<String>,
    pub(crate) wol_mac: Option<String>,
    pub(crate) wol_port: Option<i64>,
}

pub(crate) fn read_v1_folders(conn: &SqlConnection) -> VaultResult<Vec<V1FolderRow>> {
    let cols = table_columns(conn, "folders")?;
    let pin_expr = if cols.contains("is_pinned") {
        "is_pinned"
    } else {
        "0"
    };
    let sort_expr = if cols.contains("sort_order") {
        "sort_order"
    } else {
        "0"
    };
    let created_expr = if cols.contains("created_at") {
        "created_at"
    } else {
        "NULL"
    };
    let updated_expr = if cols.contains("updated_at") {
        "updated_at"
    } else {
        "NULL"
    };

    let sql = format!(
        "SELECT id, parent_id, name, {sort_expr}, {pin_expr}, {created_expr}, {updated_expr}
         FROM folders ORDER BY {sort_expr} ASC, id ASC"
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map([], |row| {
        Ok(V1FolderRow {
            id: read_opt_i64(row, 0)?.unwrap_or(0),
            parent_id: read_opt_i64(row, 1)?,
            name: read_opt_string(row, 2)?.unwrap_or_default(),
            sort_order: read_opt_i64(row, 3)?.unwrap_or(0) as i32,
            is_pinned: read_bool(row, 4)?,
            created_at: read_timestamp_or_now(row, 5)?,
            updated_at: read_timestamp_or_now(row, 6)?,
        })
    })?;

    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

pub(crate) fn read_v1_credentials(conn: &SqlConnection) -> VaultResult<Vec<V1CredRow>> {
    if !table_exists(conn, "credentials")? {
        return Ok(Vec::new());
    }
    let cols = table_columns(conn, "credentials")?;
    let domain_expr = if cols.contains("domain") {
        "domain"
    } else {
        "NULL"
    };
    let desc_expr = if cols.contains("description") {
        "description"
    } else {
        "''"
    };
    let created_expr = if cols.contains("created_at") {
        "created_at"
    } else {
        "NULL"
    };
    let updated_expr = if cols.contains("updated_at") {
        "updated_at"
    } else {
        "NULL"
    };

    let sql = format!(
        "SELECT id, name, username, {domain_expr}, encrypted_password, {desc_expr}, {created_expr}, {updated_expr}
         FROM credentials"
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map([], |row| {
        Ok(V1CredRow {
            id: read_opt_i64(row, 0)?.unwrap_or(0),
            name: read_opt_string(row, 1)?.unwrap_or_default(),
            username: read_opt_string(row, 2)?.unwrap_or_default(),
            domain: read_opt_string(row, 3)?.filter(|d| !d.is_empty()),
            encrypted_password: read_opt_blob(row, 4)?,
            description: read_opt_string(row, 5)?.unwrap_or_default(),
            created_at: read_timestamp_or_now(row, 6)?,
            updated_at: read_timestamp_or_now(row, 7)?,
        })
    })?;

    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

pub(crate) fn read_v1_connections(conn: &SqlConnection) -> VaultResult<Vec<V1ConnRow>> {
    let cols = table_columns(conn, "connections")?;
    let col_or = |name: &str, fallback: &str| -> String {
        if cols.contains(name) {
            name.to_string()
        } else {
            fallback.to_string()
        }
    };

    let sql = format!(
        "SELECT folder_id, {}, name, protocol, host, port, {}, {}, {},
                {}, {}, {}, encrypted_password, {}, {}, {},
                {}, {}, {}, {}, {}, {}, {}
         FROM connections ORDER BY id ASC",
        col_or("credential_id", "NULL"),
        col_or("username", "''"),
        col_or("domain", "''"),
        col_or("description", "''"),
        col_or("is_favorite", "0"),
        col_or("is_pinned", "0"),
        col_or("save_password", "0"),
        col_or("dynamic_resolution", "1"),
        col_or("redirect_clipboard", "1"),
        col_or("is_priority", "0"),
        col_or("created_at", "NULL"),
        col_or("updated_at", "NULL"),
        col_or("last_connected_at", "NULL"),
        col_or("wol_host", "NULL"),
        col_or("wol_mac", "NULL"),
        col_or("wol_port", "NULL"),
        col_or("remote_id", "NULL"),
    );

    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map([], |row| {
        let host_raw = read_opt_string(row, 4)?.unwrap_or_default();
        let remote_id_raw = read_opt_string(row, 22)?.unwrap_or_default();
        let resolved_host = if host_raw.trim().is_empty() && !remote_id_raw.trim().is_empty() {
            remote_id_raw
        } else {
            host_raw
        };
        Ok(V1ConnRow {
            folder_id: read_opt_i64(row, 0)?,
            credential_id: read_opt_i64(row, 1)?,
            name: read_opt_string(row, 2)?.unwrap_or_default(),
            protocol: read_opt_string(row, 3)?.unwrap_or_else(|| "rdp".to_string()),
            host: resolved_host,
            port: read_opt_i64(row, 5)?.unwrap_or(0),
            username: read_opt_string(row, 6)?.unwrap_or_default(),
            domain: read_opt_string(row, 7)?.unwrap_or_default(),
            description: read_opt_string(row, 8)?.unwrap_or_default(),
            is_favorite: read_bool(row, 9)?,
            is_pinned: read_bool(row, 10)?,
            save_password: read_bool(row, 11)?,
            encrypted_password: read_opt_blob(row, 12)?,
            dynamic_resolution: read_bool(row, 13)?,
            redirect_clipboard: read_bool(row, 14)?,
            is_priority: read_bool(row, 15)?,
            created_at: read_timestamp_or_now(row, 16)?,
            updated_at: read_timestamp_or_now(row, 17)?,
            last_connected_at: read_opt_timestamp(row, 18)?,
            wol_host: read_opt_string(row, 19)?,
            wol_mac: read_opt_string(row, 20)?,
            wol_port: read_opt_i64(row, 21)?,
        })
    })?;

    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn read_opt_timestamp(row: &Row<'_>, idx: usize) -> rusqlite::Result<Option<DateTime<Utc>>> {
    match row.get_ref(idx)? {
        ValueRef::Null => Ok(None),
        ValueRef::Integer(i) => Ok(unix_to_utc(i)),
        ValueRef::Real(f) => Ok(unix_to_utc(f as i64)),
        ValueRef::Text(bytes) => {
            let s = std::str::from_utf8(bytes).unwrap_or("").trim();
            if s.is_empty() {
                return Ok(None);
            }
            if let Ok(dt) = DateTime::parse_from_rfc3339(s) {
                return Ok(Some(dt.with_timezone(&Utc)));
            }
            if let Ok(num) = s.parse::<i64>() {
                return Ok(unix_to_utc(num));
            }
            Ok(None)
        }
        ValueRef::Blob(_) => Ok(None),
    }
}

fn read_timestamp_or_now(row: &Row<'_>, idx: usize) -> rusqlite::Result<DateTime<Utc>> {
    Ok(read_opt_timestamp(row, idx)?.unwrap_or_else(Utc::now))
}

fn unix_to_utc(raw: i64) -> Option<DateTime<Utc>> {
    if raw == 0 {
        return None;
    }
    if raw.abs() >= 100_000_000_000 {
        DateTime::from_timestamp_millis(raw)
    } else {
        DateTime::from_timestamp(raw, 0)
    }
}

fn read_bool(row: &Row<'_>, idx: usize) -> rusqlite::Result<bool> {
    match row.get_ref(idx)? {
        ValueRef::Null => Ok(false),
        ValueRef::Integer(i) => Ok(i != 0),
        ValueRef::Real(f) => Ok(f != 0.0),
        ValueRef::Text(bytes) => {
            let s = std::str::from_utf8(bytes).unwrap_or("").trim();
            Ok(s == "1" || s.eq_ignore_ascii_case("true"))
        }
        ValueRef::Blob(_) => Ok(false),
    }
}

fn read_opt_i64(row: &Row<'_>, idx: usize) -> rusqlite::Result<Option<i64>> {
    match row.get_ref(idx)? {
        ValueRef::Null => Ok(None),
        ValueRef::Integer(i) => Ok(Some(i)),
        ValueRef::Real(f) => Ok(Some(f as i64)),
        ValueRef::Text(bytes) => Ok(std::str::from_utf8(bytes)
            .ok()
            .and_then(|s| s.trim().parse::<i64>().ok())),
        ValueRef::Blob(_) => Ok(None),
    }
}

fn read_opt_string(row: &Row<'_>, idx: usize) -> rusqlite::Result<Option<String>> {
    match row.get_ref(idx)? {
        ValueRef::Null => Ok(None),
        ValueRef::Text(bytes) => Ok(Some(String::from_utf8_lossy(bytes).into_owned())),
        ValueRef::Integer(i) => Ok(Some(i.to_string())),
        ValueRef::Real(f) => Ok(Some(f.to_string())),
        ValueRef::Blob(_) => Ok(None),
    }
}

fn read_opt_blob(row: &Row<'_>, idx: usize) -> rusqlite::Result<Option<Vec<u8>>> {
    match row.get_ref(idx)? {
        ValueRef::Null => Ok(None),
        ValueRef::Blob(b) => Ok(Some(b.to_vec())),
        ValueRef::Text(b) => Ok(Some(b.to_vec())),
        _ => Ok(None),
    }
}

fn table_exists(conn: &SqlConnection, name: &str) -> VaultResult<bool> {
    match conn.query_row(
        "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1 LIMIT 1",
        params![name],
        |row| row.get::<_, i64>(0),
    ) {
        Ok(_) => Ok(true),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(false),
        Err(e) => Err(VaultError::Sqlite(e)),
    }
}

fn table_columns(conn: &SqlConnection, table: &str) -> VaultResult<HashSet<String>> {
    let mut stmt = conn.prepare(&format!("PRAGMA table_info({table})"))?;
    let rows = stmt.query_map([], |row| row.get::<_, String>(1))?;
    let mut cols = HashSet::new();
    for r in rows {
        cols.insert(r?);
    }
    Ok(cols)
}
