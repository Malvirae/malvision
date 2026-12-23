use malvision_core::{FolderId, FolderSortMode, VaultId};
use malvision_crypto::SecretString;
use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

use crate::dto::{WorkspaceSnapshotDto, build_workspace_snapshot};
use crate::state::AppState;

#[derive(Debug, Clone, Serialize)]
pub struct SortFolderResultDto {
    pub folders_updated: usize,
    pub connections_affected: usize,
    pub mode: FolderSortMode,
    pub snapshot: WorkspaceSnapshotDto,
}

#[tauri::command]
pub fn sort_folder_recursive(
    vault_id: String,
    folder_id: String,
    mode: String,
    admin_password: Option<String>,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<SortFolderResultDto, String> {
    let vid = VaultId::parse(&vault_id).map_err(|e| e.to_string())?;
    let fid = FolderId::parse(&folder_id).map_err(|e| e.to_string())?;
    let sort_mode = FolderSortMode::parse_str(&mode).map_err(|e| e.to_string())?;
    let admin_pw = admin_password
        .filter(|s| !s.is_empty())
        .map(SecretString::new);

    let (summary, snapshot) = {
        let mut mgr = state.lock_manager()?;
        let summary = mgr
            .sort_folder_recursive(vid, fid, sort_mode, admin_pw.as_ref())
            .map_err(|e| e.to_string())?;
        let snapshot = build_workspace_snapshot(&mgr)?;
        (summary, snapshot)
    };

    let _ = app.emit("workspace:changed", ());

    Ok(SortFolderResultDto {
        folders_updated: summary.folders_updated,
        connections_affected: summary.connections_affected,
        mode: summary.mode,
        snapshot,
    })
}
