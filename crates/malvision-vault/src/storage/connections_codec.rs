use malvision_core::{
    Connection, ConnectionId, CredentialId, FolderId, Protocol, ProtocolConfig, TagId, VaultId,
    WolConfig,
};
use rusqlite::{Row, Transaction, params};

use crate::error::{VaultError, VaultResult};
use crate::storage::{parse_dt, parse_uuid};

pub(crate) fn write_connection_tags_tx(
    tx: &Transaction<'_>,
    conn_id: ConnectionId,
    tags: &[TagId],
) -> VaultResult<()> {
    let conn_str = conn_id.to_string();
    tx.execute(
        "DELETE FROM connection_tags WHERE connection_id = ?1",
        params![conn_str],
    )?;
    for tag_id in tags {
        tx.execute(
            "INSERT OR IGNORE INTO connection_tags (connection_id, tag_id) VALUES (?1, ?2)",
            params![conn_str, tag_id.to_string()],
        )?;
    }
    Ok(())
}

pub(crate) fn serialize_protocol(protocol: Protocol) -> &'static str {
    match protocol {
        Protocol::Rdp => "rdp",
        Protocol::Ssh => "ssh",
        Protocol::Sftp => "sftp",
        Protocol::Ftps => "ftps",
        Protocol::Ftp => "ftp",
        Protocol::Web => "web",
        Protocol::AnyDesk => "anydesk",
        Protocol::RustDesk => "rustdesk",
    }
}

pub(crate) fn parse_protocol(raw: &str) -> VaultResult<Protocol> {
    match raw {
        "rdp" => Ok(Protocol::Rdp),
        "ssh" => Ok(Protocol::Ssh),
        "sftp" => Ok(Protocol::Sftp),
        "ftps" => Ok(Protocol::Ftps),
        "ftp" => Ok(Protocol::Ftp),
        "web" => Ok(Protocol::Web),
        "anydesk" => Ok(Protocol::AnyDesk),
        "rustdesk" => Ok(Protocol::RustDesk),
        other => Err(VaultError::InvalidState(format!(
            "unknown protocol '{other}'"
        ))),
    }
}

pub(crate) fn map_connection_row(row: &Row<'_>, vault_id: VaultId) -> VaultResult<Connection> {
    let id_str: String = row.get(0)?;
    let folder_raw: Option<String> = row.get(1)?;
    let cred_raw: Option<String> = row.get(2)?;
    let proto_str: String = row.get(4)?;
    let port_i64: i64 = row.get(6)?;
    let user_str: String = row.get(7)?;
    let cfg_json: String = row.get(8)?;
    let wol_json: Option<String> = row.get(9)?;
    let is_prio_i64: i64 = row.get(13)?;
    let created_raw: String = row.get(14)?;
    let updated_raw: String = row.get(15)?;

    let protocol = parse_protocol(&proto_str)?;
    let port = if matches!(protocol, Protocol::AnyDesk | Protocol::RustDesk) || port_i64 <= 0 {
        None
    } else {
        Some(
            u16::try_from(port_i64)
                .map_err(|_| VaultError::InvalidState(format!("invalid stored port {port_i64}")))?,
        )
    };
    let protocol_config: ProtocolConfig = serde_json::from_str(&cfg_json)?;
    let wol: Option<WolConfig> = wol_json.map(|s| serde_json::from_str(&s)).transpose()?;

    Ok(Connection {
        id: ConnectionId::from_uuid(parse_uuid(&id_str)?),
        vault_id,
        folder_id: match folder_raw {
            Some(s) => Some(FolderId::from_uuid(parse_uuid(&s)?)),
            None => None,
        },
        credential_id: match cred_raw {
            Some(s) => Some(CredentialId::from_uuid(parse_uuid(&s)?)),
            None => None,
        },
        name: row.get(3)?,
        protocol,
        host: row.get(5)?,
        port,
        username: (!user_str.is_empty()).then_some(user_str),
        protocol_config,
        wol,
        tags: Vec::new(),
        icon: row.get(10)?,
        color: row.get(11)?,
        notes_markdown: row.get(12)?,
        is_priority: is_prio_i64 != 0,
        created_at: parse_dt(&created_raw)?,
        updated_at: parse_dt(&updated_raw)?,
    })
}
