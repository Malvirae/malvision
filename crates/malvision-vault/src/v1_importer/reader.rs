use std::collections::HashSet;

use chrono::{DateTime, Utc};
use rusqlite::{Connection as SqlConnection, params};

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
    let sql = format!(
        "SELECT id, parent_id, name, sort_order, {pin_expr}, created_at, updated_at
         FROM folders ORDER BY sort_order ASC, id ASC"
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, i64>(0)?,
            row.get::<_, Option<i64>>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, i32>(3)?,
            row.get::<_, i64>(4)? != 0,
            row.get::<_, Option<String>>(5)?,
            row.get::<_, Option<String>>(6)?,
        ))
    })?;

    let mut out = Vec::new();
    for r in rows {
        let (id, parent_id, name, sort_order, is_pinned, c, u) = r?;
        out.push(V1FolderRow {
            id,
            parent_id,
            name,
            sort_order,
            is_pinned,
            created_at: parse_v1_dt(c.as_deref()),
            updated_at: parse_v1_dt(u.as_deref()),
        });
    }
    Ok(out)
}

pub(crate) fn read_v1_credentials(conn: &SqlConnection) -> VaultResult<Vec<V1CredRow>> {
    if !table_exists(conn, "credentials")? {
        return Ok(Vec::new());
    }
    let mut stmt = conn.prepare(
        "SELECT id, name, username, domain, encrypted_password, description, created_at, updated_at
         FROM credentials",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, i64>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, Option<String>>(3)?,
            row.get::<_, Option<Vec<u8>>>(4)?,
            row.get::<_, Option<String>>(5)?,
            row.get::<_, Option<String>>(6)?,
            row.get::<_, Option<String>>(7)?,
        ))
    })?;

    let mut out = Vec::new();
    for r in rows {
        let (id, name, username, domain, enc, desc, c, u) = r?;
        out.push(V1CredRow {
            id,
            name,
            username,
            domain: domain.filter(|d| !d.is_empty()),
            encrypted_password: enc,
            description: desc.unwrap_or_default(),
            created_at: parse_v1_dt(c.as_deref()),
            updated_at: parse_v1_dt(u.as_deref()),
        });
    }
    Ok(out)
}

pub(crate) fn read_v1_connections(conn: &SqlConnection) -> VaultResult<Vec<V1ConnRow>> {
    let cols = table_columns(conn, "connections")?;
    let cred_expr = if cols.contains("credential_id") {
        "credential_id"
    } else {
        "NULL"
    };
    let pin_expr = if cols.contains("is_pinned") {
        "is_pinned"
    } else {
        "0"
    };
    let prio_expr = if cols.contains("is_priority") {
        "is_priority"
    } else {
        "0"
    };
    let last_expr = if cols.contains("last_connected_at") {
        "last_connected_at"
    } else {
        "NULL"
    };
    let wol_h = if cols.contains("wol_host") {
        "wol_host"
    } else {
        "NULL"
    };
    let wol_m = if cols.contains("wol_mac") {
        "wol_mac"
    } else {
        "NULL"
    };
    let wol_p = if cols.contains("wol_port") {
        "wol_port"
    } else {
        "NULL"
    };

    let sql = format!(
        "SELECT folder_id, {cred_expr}, name, protocol, host, port, username, domain, description,
                is_favorite, {pin_expr}, save_password, encrypted_password, dynamic_resolution,
                redirect_clipboard, {prio_expr}, created_at, updated_at, {last_expr},
                {wol_h}, {wol_m}, {wol_p}
         FROM connections ORDER BY id ASC"
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map([], |row| {
        Ok(V1ConnRow {
            folder_id: row.get(0)?,
            credential_id: row.get(1)?,
            name: row.get(2)?,
            protocol: row.get(3)?,
            host: row.get(4)?,
            port: row.get(5)?,
            username: row.get::<_, Option<String>>(6)?.unwrap_or_default(),
            domain: row.get::<_, Option<String>>(7)?.unwrap_or_default(),
            description: row.get::<_, Option<String>>(8)?.unwrap_or_default(),
            is_favorite: row.get::<_, i64>(9)? != 0,
            is_pinned: row.get::<_, i64>(10)? != 0,
            save_password: row.get::<_, i64>(11)? != 0,
            encrypted_password: row.get(12)?,
            dynamic_resolution: row.get::<_, i64>(13)? != 0,
            redirect_clipboard: row.get::<_, i64>(14)? != 0,
            is_priority: row.get::<_, i64>(15)? != 0,
            created_at: parse_v1_dt(row.get::<_, Option<String>>(16)?.as_deref()),
            updated_at: parse_v1_dt(row.get::<_, Option<String>>(17)?.as_deref()),
            last_connected_at: row.get::<_, Option<String>>(18)?.and_then(|s| {
                DateTime::parse_from_rfc3339(&s)
                    .ok()
                    .map(|d| d.with_timezone(&Utc))
            }),
            wol_host: row.get(19)?,
            wol_mac: row.get(20)?,
            wol_port: row.get(21)?,
        })
    })?;

    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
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

fn parse_v1_dt(raw: Option<&str>) -> DateTime<Utc> {
    raw.and_then(|s| DateTime::parse_from_rfc3339(s).ok())
        .map(|d| d.with_timezone(&Utc))
        .unwrap_or_else(Utc::now)
}
