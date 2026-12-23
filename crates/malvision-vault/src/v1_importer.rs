use std::collections::{HashMap, HashSet};
use std::path::Path;

use chrono::{DateTime, Utc};
use malvision_core::{
    Connection, ConnectionId, Credential, CredentialId, CredentialKind, Folder, FolderId,
    OverrideTarget, PersonalOverride, Protocol, validate_host,
};
use rusqlite::{Connection as SqlConnection, OpenFlags};

use crate::error::{VaultError, VaultResult};
use crate::storage::VaultStore;

mod dpapi;
mod mapper;
mod reader;

use dpapi::decrypt_v1_secret;
use mapper::{
    build_v1_protocol_config, build_v1_wol, fallback_name, map_v1_protocol,
    normalize_v1_connection_fields,
};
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
    pub backup_path: Option<String>,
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
                    sort_mode: None,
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
                    sort_mode: None,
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
        let (clean_host, normalized_port, normalized_username) =
            normalize_v1_connection_fields(protocol, row);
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
            port: normalized_port,
            username: normalized_username,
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
