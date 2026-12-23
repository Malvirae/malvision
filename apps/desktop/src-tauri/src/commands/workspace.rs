use chrono::Utc;
use malvision_core::{
    Connection, ConnectionId, Folder, FolderId, OverrideTarget, PersonalOverride, Protocol,
    ProtocolConfig, normalize_and_parse_web_url,
};
use malvision_crypto::SecretString;
use malvision_vault::SecretUpdate;
use tauri::State;

use crate::dto::{WorkspaceSnapshotDto, build_workspace_snapshot};
use crate::dto_requests::{
    CreateConnectionRequest, CreateFolderRequest, DeleteFolderRequest, DuplicateConnectionRequest,
    MoveConnectionRequest, MoveFolderRequest, OverrideTargetKindDto, PersonalOverrideRequest,
    TransferConnectionToVaultRequest, UpdateConnectionRequest, UpdateFolderRequest,
};
use crate::state::AppState;

#[tauri::command]
pub fn get_workspace(state: State<'_, AppState>) -> Result<WorkspaceSnapshotDto, String> {
    let mgr = state.lock_manager()?;
    build_workspace_snapshot(&mgr)
}

#[tauri::command]
pub fn create_folder(
    req: CreateFolderRequest,
    state: State<'_, AppState>,
) -> Result<WorkspaceSnapshotDto, String> {
    let mut mgr = state.lock_manager()?;
    let now = Utc::now();
    let folder = Folder {
        id: FolderId::new(),
        vault_id: req.vault_id,
        parent_id: req.parent_id,
        name: req.name,
        icon: req.icon,
        color: req.color,
        notes_markdown: req.notes_markdown,
        sort_order: req.sort_order,
        sort_mode: None,
        created_at: now,
        updated_at: now,
    };
    mgr.create_folder(req.vault_id, folder)
        .map_err(|e| e.to_string())?;
    build_workspace_snapshot(&mgr)
}

#[tauri::command]
pub fn update_folder(
    req: UpdateFolderRequest,
    state: State<'_, AppState>,
) -> Result<WorkspaceSnapshotDto, String> {
    let mut mgr = state.lock_manager()?;
    let vault_id = mgr.find_folder_vault(req.id).map_err(|e| e.to_string())?;
    let store = mgr.store_mut(vault_id).map_err(|e| e.to_string())?;
    let mut existing = store
        .get_folder(req.id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("dossier introuvable: {}", req.id))?;
    existing.parent_id = req.parent_id;
    existing.name = req.name;
    existing.icon = req.icon;
    existing.color = req.color;
    existing.notes_markdown = req.notes_markdown;
    existing.sort_order = req.sort_order;
    store.update_folder(existing).map_err(|e| e.to_string())?;
    build_workspace_snapshot(&mgr)
}

#[tauri::command]
pub fn move_folder(
    req: MoveFolderRequest,
    state: State<'_, AppState>,
) -> Result<WorkspaceSnapshotDto, String> {
    let mut mgr = state.lock_manager()?;
    let vault_id = mgr.find_folder_vault(req.id).map_err(|e| e.to_string())?;
    mgr.store_mut(vault_id)
        .map_err(|e| e.to_string())?
        .move_folder(req.id, req.new_parent_id, req.sort_order)
        .map_err(|e| e.to_string())?;
    build_workspace_snapshot(&mgr)
}

#[tauri::command]
pub fn delete_folder(
    req: DeleteFolderRequest,
    state: State<'_, AppState>,
) -> Result<WorkspaceSnapshotDto, String> {
    let mut mgr = state.lock_manager()?;
    let vault_id = mgr.find_folder_vault(req.id).map_err(|e| e.to_string())?;
    mgr.store_mut(vault_id)
        .map_err(|e| e.to_string())?
        .delete_folder(req.id, req.mode.into())
        .map_err(|e| e.to_string())?;
    build_workspace_snapshot(&mgr)
}

fn strip_port_suffix(raw: &str) -> &str {
    let trimmed = raw.trim();
    if let Some((left, right)) = trimmed.rsplit_once(':')
        && !left.is_empty()
        && !left.contains(':')
        && !right.is_empty()
        && right.bytes().all(|b| b.is_ascii_digit())
    {
        return left.trim();
    }
    trimmed
}

fn normalize_connection_fields(
    protocol: Protocol,
    host: &mut String,
    port: &mut Option<u16>,
    username: &mut Option<String>,
    config: &mut ProtocolConfig,
) -> Result<(), String> {
    if protocol == Protocol::Web
        && let ProtocolConfig::Web(web) = config
    {
        let target = if web.url.trim().is_empty() {
            host.trim().to_string()
        } else {
            web.url.trim().to_string()
        };
        let (norm_url, parsed_host, parsed_port) =
            normalize_and_parse_web_url(&target).map_err(|e| e.to_string())?;
        web.url = norm_url;
        *host = parsed_host;
        *port = Some(parsed_port);
    } else if matches!(protocol, Protocol::AnyDesk | Protocol::RustDesk)
        && let ProtocolConfig::ExternalApp(ext) = config
    {
        let raw_id = if ext.remote_id.trim().is_empty() {
            host.trim()
        } else {
            ext.remote_id.trim()
        };
        let remote_id = strip_port_suffix(raw_id).to_string();
        ext.remote_id = remote_id.clone();
        *host = remote_id;
        *port = None;
        *username = None;
    }
    Ok(())
}

#[tauri::command]
pub fn create_connection(
    mut req: CreateConnectionRequest,
    state: State<'_, AppState>,
) -> Result<WorkspaceSnapshotDto, String> {
    normalize_connection_fields(
        req.protocol,
        &mut req.host,
        &mut req.port,
        &mut req.username,
        &mut req.protocol_config,
    )?;
    let mut mgr = state.lock_manager()?;
    let now = Utc::now();
    let inline = req
        .inline_secret
        .filter(|s| !s.is_empty())
        .map(SecretString::new);
    let conn = Connection {
        id: ConnectionId::new(),
        vault_id: req.vault_id,
        folder_id: req.folder_id,
        credential_id: req.credential_id,
        name: req.name,
        protocol: req.protocol,
        host: req.host,
        port: req.port,
        username: req.username.filter(|s| !s.is_empty()),
        protocol_config: req.protocol_config,
        wol: req.wol,
        tags: req.tags,
        icon: req.icon,
        color: req.color,
        notes_markdown: req.notes_markdown,
        is_priority: req.is_priority,
        created_at: now,
        updated_at: now,
    };
    mgr.create_connection(req.vault_id, conn, inline.as_ref())
        .map_err(|e| e.to_string())?;
    build_workspace_snapshot(&mgr)
}

#[tauri::command]
pub fn update_connection(
    mut req: UpdateConnectionRequest,
    state: State<'_, AppState>,
) -> Result<WorkspaceSnapshotDto, String> {
    normalize_connection_fields(
        req.protocol,
        &mut req.host,
        &mut req.port,
        &mut req.username,
        &mut req.protocol_config,
    )?;
    let mut mgr = state.lock_manager()?;
    let vault_id = mgr
        .find_connection_vault(req.id)
        .map_err(|e| e.to_string())?;
    let store = mgr.store_mut(vault_id).map_err(|e| e.to_string())?;
    let mut existing = store
        .get_connection(req.id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("connexion introuvable: {}", req.id))?;
    existing.folder_id = req.folder_id;
    existing.credential_id = req.credential_id;
    existing.name = req.name;
    existing.protocol = req.protocol;
    existing.host = req.host;
    existing.port = req.port;
    existing.username = req.username.filter(|s| !s.is_empty());
    existing.protocol_config = req.protocol_config;
    existing.wol = req.wol;
    existing.tags = req.tags;
    existing.icon = req.icon;
    existing.color = req.color;
    existing.notes_markdown = req.notes_markdown;
    existing.is_priority = req.is_priority;
    let secret_update: SecretUpdate = req.secret_patch.into();
    store
        .update_connection(existing, secret_update)
        .map_err(|e| e.to_string())?;
    build_workspace_snapshot(&mgr)
}

#[tauri::command]
pub fn move_connection(
    req: MoveConnectionRequest,
    state: State<'_, AppState>,
) -> Result<WorkspaceSnapshotDto, String> {
    let mut mgr = state.lock_manager()?;
    let vault_id = mgr
        .find_connection_vault(req.id)
        .map_err(|e| e.to_string())?;
    mgr.store_mut(vault_id)
        .map_err(|e| e.to_string())?
        .move_connection(req.id, req.folder_id)
        .map_err(|e| e.to_string())?;
    build_workspace_snapshot(&mgr)
}

#[tauri::command]
pub fn duplicate_connection(
    req: DuplicateConnectionRequest,
    state: State<'_, AppState>,
) -> Result<WorkspaceSnapshotDto, String> {
    let mut mgr = state.lock_manager()?;
    let vault_id = mgr
        .find_connection_vault(req.id)
        .map_err(|e| e.to_string())?;
    mgr.store_mut(vault_id)
        .map_err(|e| e.to_string())?
        .duplicate_connection(req.id, req.new_name)
        .map_err(|e| e.to_string())?;
    build_workspace_snapshot(&mgr)
}

#[tauri::command]
pub fn move_connection_to_vault(
    req: TransferConnectionToVaultRequest,
    state: State<'_, AppState>,
) -> Result<WorkspaceSnapshotDto, String> {
    let mut mgr = state.lock_manager()?;
    mgr.move_connection_to_vault(req.id, req.target_vault_id, req.target_folder_id)
        .map_err(|e| e.to_string())?;
    build_workspace_snapshot(&mgr)
}

#[tauri::command]
pub fn duplicate_connection_to_vault(
    req: TransferConnectionToVaultRequest,
    state: State<'_, AppState>,
) -> Result<WorkspaceSnapshotDto, String> {
    let mut mgr = state.lock_manager()?;
    mgr.duplicate_connection_to_vault(req.id, req.target_vault_id, req.target_folder_id)
        .map_err(|e| e.to_string())?;
    build_workspace_snapshot(&mgr)
}

#[tauri::command]
pub fn delete_connection(
    id: ConnectionId,
    state: State<'_, AppState>,
) -> Result<WorkspaceSnapshotDto, String> {
    let mut mgr = state.lock_manager()?;
    let vault_id = mgr.find_connection_vault(id).map_err(|e| e.to_string())?;
    mgr.store_mut(vault_id)
        .map_err(|e| e.to_string())?
        .delete_connection(id)
        .map_err(|e| e.to_string())?;
    build_workspace_snapshot(&mgr)
}

#[tauri::command]
pub fn upsert_personal_override(
    req: PersonalOverrideRequest,
    state: State<'_, AppState>,
) -> Result<WorkspaceSnapshotDto, String> {
    let mut mgr = state.lock_manager()?;
    let target = match req.target_kind {
        OverrideTargetKindDto::Connection => OverrideTarget::Connection(
            ConnectionId::parse(&req.target_id).map_err(|e| e.to_string())?,
        ),
        OverrideTargetKindDto::Folder => {
            OverrideTarget::Folder(FolderId::parse(&req.target_id).map_err(|e| e.to_string())?)
        }
    };
    let personal_id = mgr.personal_vault_id().ok_or_else(|| {
        "Aucun espace personnel configuré pour les favoris/notes perso.".to_string()
    })?;
    let existing_last_connected = mgr
        .store(personal_id)
        .map_err(|e| e.to_string())?
        .get_personal_override(target)
        .map_err(|e| e.to_string())?
        .and_then(|o| o.last_connected_at);

    mgr.upsert_personal_override(PersonalOverride {
        target,
        source_vault_id: personal_id,
        is_favorite: req.is_favorite,
        is_pinned: req.is_pinned,
        override_credential_id: req.override_credential_id,
        personal_notes_markdown: req.personal_notes_markdown.filter(|s| !s.trim().is_empty()),
        custom_color: req.custom_color.filter(|s| !s.trim().is_empty()),
        last_connected_at: existing_last_connected,
        updated_at: Utc::now(),
    })
    .map_err(|e| e.to_string())?;
    build_workspace_snapshot(&mgr)
}

#[tauri::command]
pub fn record_connection_launch(
    id: ConnectionId,
    state: State<'_, AppState>,
) -> Result<WorkspaceSnapshotDto, String> {
    let mut mgr = state.lock_manager()?;
    mgr.record_connection_used(id, Utc::now())
        .map_err(|e| e.to_string())?;
    build_workspace_snapshot(&mgr)
}
