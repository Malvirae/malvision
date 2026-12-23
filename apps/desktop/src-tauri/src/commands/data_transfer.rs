use std::collections::HashMap;
use std::fs;
use std::path::Path;

use chrono::Utc;
use malvision_core::{Connection, ConnectionId, Folder, FolderId, Tag, TagId, VaultId};
use malvision_vault::VaultManager;
use serde::Serialize;
use tauri::State;

use crate::commands::data_transfer_codec::{
    CATALOG_FORMAT, CatalogExportV2, ExportedFolderDto, JsonExportReportDto, export_catalog_to_path,
};
use crate::dto::{WorkspaceSnapshotDto, build_workspace_snapshot};
use crate::state::AppState;

#[derive(Debug, Clone, Serialize)]
pub struct JsonImportReportDto {
    pub folders_imported: usize,
    pub connections_imported: usize,
    pub tags_created: usize,
    pub snapshot: WorkspaceSnapshotDto,
}

fn import_catalog_from_path(
    mgr: &mut VaultManager,
    source: &Path,
    target_vault_id: VaultId,
) -> Result<(usize, usize, usize), String> {
    let raw = fs::read(source).map_err(|e| format!("Lecture JSON impossible : {e}"))?;
    let catalog: CatalogExportV2 =
        serde_json::from_slice(&raw).map_err(|e| format!("Catalogue JSON invalide : {e}"))?;
    if catalog.format != CATALOG_FORMAT {
        return Err(format!(
            "Format JSON non pris en charge : {}",
            catalog.format
        ));
    }

    let store = mgr.store_mut(target_vault_id).map_err(|e| e.to_string())?;
    let now = Utc::now();

    let mut existing_tags: HashMap<String, TagId> = store
        .list_tags()
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|t| (t.name.to_lowercase(), t.id))
        .collect();

    let mut folder_id_map: HashMap<String, FolderId> = HashMap::new();
    for f in &catalog.folders {
        folder_id_map.insert(f.id.clone(), FolderId::new());
    }

    let mut remaining: Vec<&ExportedFolderDto> = catalog.folders.iter().collect();
    let mut created_folders: HashMap<String, FolderId> = HashMap::new();
    let mut folders_imported = 0usize;

    while !remaining.is_empty() {
        let mut next_remaining = Vec::new();
        let mut progress = false;
        for f in remaining {
            let parent_ready = match f.parent_id.as_deref() {
                None => true,
                Some(pid) => !folder_id_map.contains_key(pid) || created_folders.contains_key(pid),
            };
            if !parent_ready {
                next_remaining.push(f);
                continue;
            }
            let Some(&new_id) = folder_id_map.get(&f.id) else {
                continue;
            };
            let new_parent = f
                .parent_id
                .as_deref()
                .and_then(|pid| created_folders.get(pid).copied());
            let folder = Folder {
                id: new_id,
                vault_id: target_vault_id,
                parent_id: new_parent,
                name: f.name.clone(),
                icon: f.icon.clone(),
                color: f.color.clone(),
                notes_markdown: f.notes_markdown.clone(),
                sort_order: f.sort_order,
                sort_mode: f.sort_mode,
                created_at: now,
                updated_at: now,
            };
            store.create_folder(folder).map_err(|e| e.to_string())?;
            created_folders.insert(f.id.clone(), new_id);
            folders_imported += 1;
            progress = true;
        }
        if !progress {
            for f in next_remaining {
                let Some(&new_id) = folder_id_map.get(&f.id) else {
                    continue;
                };
                let folder = Folder {
                    id: new_id,
                    vault_id: target_vault_id,
                    parent_id: None,
                    name: f.name.clone(),
                    icon: f.icon.clone(),
                    color: f.color.clone(),
                    notes_markdown: f.notes_markdown.clone(),
                    sort_order: f.sort_order,
                    sort_mode: f.sort_mode,
                    created_at: now,
                    updated_at: now,
                };
                store.create_folder(folder).map_err(|e| e.to_string())?;
                folders_imported += 1;
            }
            break;
        }
        remaining = next_remaining;
    }

    let mut tags_created = 0usize;
    let mut connections_imported = 0usize;

    for c in &catalog.connections {
        let mut tag_ids = Vec::new();
        for name in &c.tags {
            let clean = name.trim();
            if clean.is_empty() {
                continue;
            }
            let key = clean.to_lowercase();
            let id = if let Some(&existing) = existing_tags.get(&key) {
                existing
            } else {
                let new_tag = Tag {
                    id: TagId::new(),
                    vault_id: target_vault_id,
                    name: clean.to_string(),
                    color: "#6366F1".to_string(),
                };
                store.upsert_tag(new_tag).map_err(|e| e.to_string())?;
                let id = store
                    .list_tags()
                    .map_err(|e| e.to_string())?
                    .into_iter()
                    .find(|t| t.name.eq_ignore_ascii_case(clean))
                    .map(|t| t.id)
                    .ok_or_else(|| format!("Impossible de relire le tag '{clean}'"))?;
                existing_tags.insert(key, id);
                tags_created += 1;
                id
            };
            if !tag_ids.contains(&id) {
                tag_ids.push(id);
            }
        }

        let new_folder_id = c
            .folder_id
            .as_deref()
            .and_then(|fid| folder_id_map.get(fid).copied());
        let conn = Connection {
            id: ConnectionId::new(),
            vault_id: target_vault_id,
            folder_id: new_folder_id,
            credential_id: None,
            name: c.name.clone(),
            protocol: c.protocol,
            host: c.host.clone(),
            port: c.port,
            username: c.username.clone(),
            protocol_config: c.protocol_config.clone(),
            wol: c.wol.clone(),
            tags: tag_ids,
            icon: c.icon.clone(),
            color: c.color.clone(),
            notes_markdown: c.notes_markdown.clone(),
            is_priority: c.is_priority,
            created_at: now,
            updated_at: now,
        };
        store
            .create_connection(conn, None)
            .map_err(|e| e.to_string())?;
        connections_imported += 1;
    }

    Ok((folders_imported, connections_imported, tags_created))
}

#[tauri::command]
pub fn export_vault_backup(
    vault_id: VaultId,
    destination_path: String,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let mgr = state.lock_manager()?;
    mgr.store(vault_id)
        .map_err(|e| e.to_string())?
        .backup_to(Path::new(&destination_path))
        .map_err(|e| e.to_string())?;
    Ok(destination_path)
}

#[tauri::command]
pub fn export_connections_json(
    vault_id: Option<VaultId>,
    destination_path: String,
    state: State<'_, AppState>,
) -> Result<JsonExportReportDto, String> {
    let mgr = state.lock_manager()?;
    export_catalog_to_path(&mgr, vault_id, Path::new(&destination_path))
}

#[tauri::command]
pub fn import_connections_json(
    source_path: String,
    target_vault_id: Option<VaultId>,
    state: State<'_, AppState>,
) -> Result<JsonImportReportDto, String> {
    let mut mgr = state.lock_manager()?;
    let target = target_vault_id
        .or_else(|| mgr.personal_vault_id())
        .or_else(|| mgr.first_writable_vault_id())
        .ok_or_else(|| "Aucun coffre ouvert en écriture.".to_string())?;
    let (folders_imported, connections_imported, tags_created) =
        import_catalog_from_path(&mut mgr, Path::new(&source_path), target)?;
    let snapshot = build_workspace_snapshot(&mgr)?;
    Ok(JsonImportReportDto {
        folders_imported,
        connections_imported,
        tags_created,
        snapshot,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use malvision_core::{Protocol, ProtocolConfig, RdpConfig, VaultKind};
    use malvision_crypto::{KdfParams, SecretString, WindowsDpapiSealer};
    use tempfile::tempdir;

    #[test]
    fn json_export_never_leaks_secrets_and_roundtrips_import() {
        let dir = tempdir().expect("tempdir");
        let sealer = WindowsDpapiSealer;
        let mut mgr = VaultManager::initialize(dir.path(), &sealer).expect("init");
        let src_vault = mgr.personal_vault_id().expect("personal");
        let now = Utc::now();

        let folder = Folder {
            id: FolderId::new(),
            vault_id: src_vault,
            parent_id: None,
            name: "Infra".to_string(),
            icon: None,
            color: None,
            notes_markdown: String::new(),
            sort_order: 0,
            sort_mode: None,
            created_at: now,
            updated_at: now,
        };
        let folder_id = folder.id;
        mgr.store_mut(src_vault)
            .expect("store")
            .create_folder(folder)
            .expect("folder");

        let tag_id = TagId::new();
        mgr.store_mut(src_vault)
            .expect("store")
            .upsert_tag(Tag {
                id: tag_id,
                vault_id: src_vault,
                name: "Prod".to_string(),
                color: "#6366F1".to_string(),
            })
            .expect("tag");

        let conn = Connection {
            id: ConnectionId::new(),
            vault_id: src_vault,
            folder_id: Some(folder_id),
            credential_id: None,
            name: "SRV-RDP-01".to_string(),
            protocol: Protocol::Rdp,
            host: "10.1.2.3".to_string(),
            port: Some(3389),
            username: Some("admin".to_string()),
            protocol_config: ProtocolConfig::Rdp(RdpConfig::default()),
            wol: None,
            tags: vec![tag_id],
            icon: None,
            color: None,
            notes_markdown: String::new(),
            is_priority: false,
            created_at: now,
            updated_at: now,
        };
        let secret = SecretString::new("UltraSecretPwd!99".to_string());
        mgr.create_connection(src_vault, conn, Some(&secret))
            .expect("create");

        let json_path = dir.path().join("catalog.json");
        let exp = export_catalog_to_path(&mgr, Some(src_vault), &json_path).expect("export");
        assert_eq!((exp.folders_exported, exp.connections_exported), (1, 1));

        let raw = fs::read_to_string(&json_path).expect("read json");
        assert!(raw.contains("SRV-RDP-01") && raw.contains("10.1.2.3"));
        assert!(!raw.contains("UltraSecretPwd!99"));

        let dst_path = dir.path().join("dst.mvault");
        let dst_vault = mgr
            .register_and_create_vault(
                &dst_path,
                "Cible".to_string(),
                VaultKind::Shared,
                None,
                KdfParams::fast_for_tests(),
                false,
                None,
                &sealer,
            )
            .expect("create dst");

        let (fi, ci, ti) = import_catalog_from_path(&mut mgr, &json_path, dst_vault).expect("imp");
        assert_eq!((fi, ci, ti), (1, 1, 1));
    }
}
