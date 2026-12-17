use std::collections::{HashMap, HashSet};
use std::path::Path;

use chrono::{DateTime, Utc};
use malvision_core::{
    Connection, ConnectionId, Credential, CredentialId, CredentialKind, ExternalAppConfig,
    FileTransferConfig, Folder, FolderId, OverrideTarget, PersonalOverride, Protocol,
    ProtocolConfig, RdpConfig, SshConfig, WebConfig, WolConfig, validate_host,
};
use rusqlite::{Connection as SqlConnection, OpenFlags};

use crate::error::{VaultError, VaultResult};
use crate::storage::VaultStore;

mod dpapi;
mod reader;

use dpapi::decrypt_v1_secret;
use reader::{
    V1ConnRow, V1CredRow, V1FolderRow, read_v1_connections, read_v1_credentials, read_v1_folders,
};

/// Summary produced after importing a Malvision v1 SQLite database in strict read-only mode.
#[derive(Debug, Clone, Default)]
pub struct V1ImportReport {
    pub folders_imported: usize,
    pub credentials_imported: usize,
    pub connections_imported: usize,
    pub personal_overrides_created: usize,
    pub passwords_migrated: usize,
    pub passwords_skipped: Vec<String>,
}

/// Imports folders, credentials, connections and personal overlays from a Malvision v1 DB (read-only).
pub fn import_v1_database(
    v1_db_path: &Path,
    target_store: &mut VaultStore,
    mut personal_overlay_store: Option<&mut VaultStore>,
) -> VaultResult<V1ImportReport> {
    if !v1_db_path.exists() {
        return Err(VaultError::ImportError(format!(
            "v1 database does not exist: {}",
            v1_db_path.display()
        )));
    }
    let v1_conn = SqlConnection::open_with_flags(v1_db_path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let mut report = V1ImportReport::default();

    let v1_folders = read_v1_folders(&v1_conn)?;
    let folder_id_map = import_folders_pass(
        &v1_folders,
        target_store,
        &mut personal_overlay_store,
        &mut report,
    )?;

    let v1_creds = read_v1_credentials(&v1_conn)?;
    let cred_id_map = import_credentials_pass(&v1_creds, target_store, &mut report)?;

    let v1_conns = read_v1_connections(&v1_conn)?;
    import_connections_pass(
        &v1_conns,
        &folder_id_map,
        &cred_id_map,
        target_store,
        &mut personal_overlay_store,
        &mut report,
    )?;

    Ok(report)
}

fn import_folders_pass(
    rows: &[V1FolderRow],
    target: &mut VaultStore,
    overlay: &mut Option<&mut VaultStore>,
    report: &mut V1ImportReport,
) -> VaultResult<HashMap<i64, FolderId>> {
    let mut map: HashMap<i64, FolderId> = HashMap::new();
    let mut remaining: Vec<&V1FolderRow> = rows.iter().collect();
    let known_ids: HashSet<i64> = rows.iter().map(|r| r.id).collect();
    let target_vault_id = target.vault_id();

    while !remaining.is_empty() {
        let mut progressed = false;
        let mut next = Vec::new();
        for row in remaining {
            let parent_ready = match row.parent_id {
                Some(pid) if known_ids.contains(&pid) => map.contains_key(&pid),
                _ => true,
            };
            if parent_ready {
                let new_id = FolderId::new();
                let folder = Folder {
                    id: new_id,
                    vault_id: target_vault_id,
                    parent_id: row.parent_id.and_then(|pid| map.get(&pid).copied()),
                    name: fallback_name(&row.name, "Folder"),
                    icon: None,
                    color: None,
                    notes_markdown: String::new(),
                    sort_order: row.sort_order,
                    created_at: row.created_at,
                    updated_at: row.updated_at,
                };
                target.create_folder(folder)?;
                map.insert(row.id, new_id);
                report.folders_imported += 1;

                if row.is_pinned {
                    write_overlay_for_item(
                        target,
                        overlay,
                        OverrideTarget::Folder(new_id),
                        false,
                        true,
                        None,
                        row.updated_at,
                    )?;
                    report.personal_overrides_created += 1;
                }
                progressed = true;
            } else {
                next.push(row);
            }
        }
        if !progressed {
            for row in next {
                let new_id = FolderId::new();
                target.create_folder(Folder {
                    id: new_id,
                    vault_id: target_vault_id,
                    parent_id: None,
                    name: fallback_name(&row.name, "Folder"),
                    icon: None,
                    color: None,
                    notes_markdown: String::new(),
                    sort_order: row.sort_order,
                    created_at: row.created_at,
                    updated_at: row.updated_at,
                })?;
                map.insert(row.id, new_id);
                report.folders_imported += 1;
            }
            break;
        }
        remaining = next;
    }
    Ok(map)
}

fn import_credentials_pass(
    rows: &[V1CredRow],
    target: &mut VaultStore,
    report: &mut V1ImportReport,
) -> VaultResult<HashMap<i64, CredentialId>> {
    let mut map = HashMap::new();
    let target_vault_id = target.vault_id();

    for row in rows {
        let new_id = CredentialId::new();
        let secret = match row.encrypted_password.as_deref() {
            Some(blob) if !blob.is_empty() => match decrypt_v1_secret(blob) {
                Ok(s) => {
                    report.passwords_migrated += 1;
                    Some(s)
                }
                Err(()) => {
                    report.passwords_skipped.push(row.name.clone());
                    None
                }
            },
            _ => None,
        };

        let cred = Credential {
            id: new_id,
            vault_id: target_vault_id,
            name: fallback_name(&row.name, "Credential"),
            kind: CredentialKind::Password,
            username: row.username.clone(),
            domain: row.domain.clone(),
            has_secret: secret.is_some(),
            description: row.description.clone(),
            created_at: row.created_at,
            updated_at: row.updated_at,
        };
        target.create_credential(cred, secret.as_ref())?;
        map.insert(row.id, new_id);
        report.credentials_imported += 1;
    }
    Ok(map)
}

fn import_connections_pass(
    rows: &[V1ConnRow],
    folder_map: &HashMap<i64, FolderId>,
    cred_map: &HashMap<i64, CredentialId>,
    target: &mut VaultStore,
    overlay: &mut Option<&mut VaultStore>,
    report: &mut V1ImportReport,
) -> VaultResult<()> {
    let target_vault_id = target.vault_id();
    for row in rows {
        let protocol = map_v1_protocol(&row.protocol)?;
        let clean_host = row.host.trim().to_string();
        if clean_host.is_empty() {
            return Err(VaultError::ImportError(format!(
                "v1 connection '{}' has empty host",
                row.name
            )));
        }
        if matches!(
            protocol,
            Protocol::Rdp | Protocol::Ssh | Protocol::Sftp | Protocol::Ftps | Protocol::Ftp
        ) {
            validate_host(&clean_host)?;
        }

        let new_id = ConnectionId::new();
        let secret = if row.save_password {
            match row.encrypted_password.as_deref() {
                Some(blob) if !blob.is_empty() => match decrypt_v1_secret(blob) {
                    Ok(s) => {
                        report.passwords_migrated += 1;
                        Some(s)
                    }
                    Err(()) => {
                        report.passwords_skipped.push(row.name.clone());
                        None
                    }
                },
                _ => None,
            }
        } else {
            None
        };

        let conn = Connection {
            id: new_id,
            vault_id: target_vault_id,
            folder_id: row.folder_id.and_then(|id| folder_map.get(&id).copied()),
            credential_id: row.credential_id.and_then(|id| cred_map.get(&id).copied()),
            name: fallback_name(&row.name, &clean_host),
            protocol,
            host: clean_host.clone(),
            port: u16::try_from(row.port).ok().filter(|&p| p > 0),
            username: (!row.username.is_empty()).then_some(row.username.clone()),
            protocol_config: build_v1_protocol_config(protocol, row, &clean_host),
            wol: build_v1_wol(row)?,
            tags: Vec::new(),
            icon: None,
            color: None,
            notes_markdown: row.description.clone(),
            is_priority: row.is_priority,
            created_at: row.created_at,
            updated_at: row.updated_at,
        };
        target.create_connection(conn, secret.as_ref())?;
        report.connections_imported += 1;

        if row.is_favorite || row.is_pinned || row.last_connected_at.is_some() {
            write_overlay_for_item(
                target,
                overlay,
                OverrideTarget::Connection(new_id),
                row.is_favorite,
                row.is_pinned,
                row.last_connected_at,
                row.updated_at,
            )?;
            report.personal_overrides_created += 1;
        }
    }
    Ok(())
}

fn write_overlay_for_item(
    target: &mut VaultStore,
    overlay: &mut Option<&mut VaultStore>,
    item_target: OverrideTarget,
    is_favorite: bool,
    is_pinned: bool,
    last_connected_at: Option<DateTime<Utc>>,
    updated_at: DateTime<Utc>,
) -> VaultResult<()> {
    let dest = match overlay.as_deref_mut() {
        Some(o) => o,
        None => target,
    };
    dest.upsert_personal_override(PersonalOverride {
        target: item_target,
        source_vault_id: dest.vault_id(),
        is_favorite,
        is_pinned,
        override_credential_id: None,
        personal_notes_markdown: None,
        custom_color: None,
        last_connected_at,
        updated_at,
    })?;
    Ok(())
}

fn build_v1_protocol_config(
    protocol: Protocol,
    row: &V1ConnRow,
    clean_host: &str,
) -> ProtocolConfig {
    let domain_opt = (!row.domain.trim().is_empty()).then(|| row.domain.trim().to_string());
    match protocol {
        Protocol::Rdp => ProtocolConfig::Rdp(RdpConfig {
            domain: domain_opt,
            dynamic_resolution: row.dynamic_resolution,
            redirect_clipboard: row.redirect_clipboard,
            ..RdpConfig::default()
        }),
        Protocol::Ssh => ProtocolConfig::Ssh(SshConfig {
            private_key_path: domain_opt,
            ..SshConfig::default()
        }),
        Protocol::Sftp | Protocol::Ftps | Protocol::Ftp => {
            ProtocolConfig::FileTransfer(FileTransferConfig {
                initial_remote_path: domain_opt,
                ..FileTransferConfig::default()
            })
        }
        Protocol::Web => {
            let url = if clean_host.starts_with("http://") || clean_host.starts_with("https://") {
                clean_host.to_string()
            } else {
                format!("https://{clean_host}")
            };
            ProtocolConfig::Web(WebConfig {
                url,
                ..WebConfig::default()
            })
        }
        Protocol::AnyDesk | Protocol::RustDesk => ProtocolConfig::ExternalApp(ExternalAppConfig {
            remote_id: clean_host.to_string(),
            custom_args: domain_opt,
        }),
    }
}

fn build_v1_wol(row: &V1ConnRow) -> VaultResult<Option<WolConfig>> {
    match (&row.wol_host, &row.wol_mac) {
        (Some(host), Some(mac)) if !host.trim().is_empty() && !mac.trim().is_empty() => {
            let port = row
                .wol_port
                .and_then(|p| u16::try_from(p).ok())
                .filter(|&p| p > 0)
                .unwrap_or(malvision_core::DEFAULT_WOL_PORT);
            let cfg = WolConfig {
                host: host.trim().to_string(),
                mac: mac.trim().to_string(),
                port,
            };
            if cfg.validate().is_ok() {
                Ok(Some(cfg))
            } else {
                Ok(None)
            }
        }
        _ => Ok(None),
    }
}

fn map_v1_protocol(raw: &str) -> VaultResult<Protocol> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "rdp" => Ok(Protocol::Rdp),
        "ssh" => Ok(Protocol::Ssh),
        "sftp" => Ok(Protocol::Sftp),
        "ftps" => Ok(Protocol::Ftps),
        "ftp" => Ok(Protocol::Ftp),
        "web" | "http" | "https" => Ok(Protocol::Web),
        "anydesk" => Ok(Protocol::AnyDesk),
        "rustdesk" => Ok(Protocol::RustDesk),
        other => Err(VaultError::ImportError(format!(
            "unsupported v1 protocol '{other}'"
        ))),
    }
}

fn fallback_name(raw: &str, default: &str) -> String {
    let t = raw.trim();
    if t.is_empty() {
        default.to_string()
    } else {
        t.to_string()
    }
}
