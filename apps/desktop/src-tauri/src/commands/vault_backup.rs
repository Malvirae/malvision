use std::path::{Path, PathBuf};

use malvision_core::VaultId;
use malvision_crypto::SecretString;
use malvision_vault::{strip_win32_verbatim_prefix, validate_authorized_backup_path};
use tauri::{AppHandle, Emitter, State};

use crate::dto::{WorkspaceSnapshotDto, build_workspace_snapshot};
use crate::state::AppState;

/// Restores an unlocked writable vault from a verified `.mvault` file inside an authorized `backups/` dir.
#[tauri::command]
pub fn restore_vault_backup(
    vault_id: VaultId,
    backup_path: String,
    admin_password: Option<String>,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<WorkspaceSnapshotDto, String> {
    let admin_pw = admin_password
        .filter(|s| !s.is_empty())
        .map(SecretString::new);

    let mut mgr = state.lock_manager()?;
    mgr.restore_vault_from_backup(vault_id, Path::new(&backup_path), admin_pw.as_ref())
        .map_err(|e| e.to_string())?;
    let snapshot = build_workspace_snapshot(&mgr)?;
    drop(mgr);

    let _ = app.emit("vaults:changed", ());
    let _ = app.emit("workspace:changed", ());
    state.net_notify.notify_one();
    Ok(snapshot)
}

/// Opens Windows Explorer selecting the authorized backup `.mvault` file.
#[tauri::command]
pub fn open_backup_folder(backup_path: String, state: State<'_, AppState>) -> Result<(), String> {
    let authorized_vault_paths: Vec<PathBuf> = {
        let mgr = state.lock_manager()?;
        mgr.registry()
            .vaults()
            .iter()
            .map(|v| v.path.clone())
            .collect()
    };

    let canon = validate_authorized_backup_path(
        Path::new(&backup_path),
        &authorized_vault_paths,
        &state.data_dir,
    )
    .map_err(|e| e.to_string())?;
    let display = strip_win32_verbatim_prefix(&canon);

    #[cfg(windows)]
    {
        std::process::Command::new("explorer.exe")
            .arg(format!("/select,{}", display.display()))
            .spawn()
            .map_err(|e| format!("Impossible d'ouvrir l'Explorateur Windows : {e}"))?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = display;
        Err("Ouverture de l'Explorateur non supportée sur cet OS.".to_string())
    }
}
