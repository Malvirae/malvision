use std::path::Path;

use malvision_core::{VaultId, VaultProtection};
use malvision_crypto::{KdfParams, SecretString, WindowsDpapiSealer};
use malvision_vault::VaultSecurityChange;
use tauri::{AppHandle, Emitter, State};

use crate::dto::{
    BootstrapStateDto, V1ImportReportDto, VaultSummaryDto, WorkspaceSnapshotDto,
    build_bootstrap_state, build_vault_summaries, build_workspace_snapshot,
};
use crate::dto_requests::{
    ChangeVaultSecurityRequest, CreateVaultRequest, ImportV1Request, OpenVaultRequest,
    UnlockVaultRequest,
};
use crate::state::AppState;

#[tauri::command]
pub fn get_bootstrap_state(state: State<'_, AppState>) -> Result<BootstrapStateDto, String> {
    let mgr = state.lock_manager()?;
    let settings = state.lock_settings()?;
    let data_dir = state.data_dir.display().to_string();
    Ok(build_bootstrap_state(
        &mgr,
        &settings,
        &data_dir,
        state.is_portable,
    ))
}

#[tauri::command]
pub fn set_onboarding_completed(
    completed: bool,
    state: State<'_, AppState>,
) -> Result<BootstrapStateDto, String> {
    let mut mgr = state.lock_manager()?;
    mgr.set_onboarding_completed(completed)
        .map_err(|e| e.to_string())?;
    let settings = state.lock_settings()?;
    let data_dir = state.data_dir.display().to_string();
    Ok(build_bootstrap_state(
        &mgr,
        &settings,
        &data_dir,
        state.is_portable,
    ))
}

#[tauri::command]
pub fn create_vault(
    req: CreateVaultRequest,
    state: State<'_, AppState>,
) -> Result<Vec<VaultSummaryDto>, String> {
    let mut mgr = state.lock_manager()?;
    let sealer = WindowsDpapiSealer;
    let pw = req
        .password
        .filter(|s| !s.is_empty())
        .map(SecretString::new);
    mgr.register_and_create_vault(
        &req.path,
        req.name,
        req.kind,
        pw.as_ref(),
        KdfParams::default_production(),
        req.remember_on_this_pc,
        req.color,
        &sealer,
    )
    .map_err(|e| e.to_string())?;
    Ok(build_vault_summaries(&mgr))
}

#[tauri::command]
pub fn open_existing_vault(
    req: OpenVaultRequest,
    state: State<'_, AppState>,
) -> Result<Vec<VaultSummaryDto>, String> {
    let mut mgr = state.lock_manager()?;
    let sealer = WindowsDpapiSealer;
    mgr.register_existing_vault(
        &req.path,
        req.read_only,
        req.remember_on_this_pc,
        req.color,
        &sealer,
    )
    .map_err(|e| e.to_string())?;
    Ok(build_vault_summaries(&mgr))
}

#[tauri::command]
pub fn unlock_vault(
    req: UnlockVaultRequest,
    state: State<'_, AppState>,
) -> Result<WorkspaceSnapshotDto, String> {
    let mut mgr = state.lock_manager()?;
    let sealer = WindowsDpapiSealer;
    let pw = SecretString::new(req.password);
    mgr.unlock_vault_with_password(req.vault_id, &pw, req.remember_on_this_pc, &sealer)
        .map_err(|e| e.to_string())?;
    let snapshot = build_workspace_snapshot(&mgr)?;
    drop(mgr);
    state.net_notify.notify_one();
    Ok(snapshot)
}

#[tauri::command]
pub fn lock_vault(
    vault_id: VaultId,
    state: State<'_, AppState>,
) -> Result<WorkspaceSnapshotDto, String> {
    let mut mgr = state.lock_manager()?;
    mgr.lock_vault(vault_id).map_err(|e| e.to_string())?;
    state.purge_clipboard_if_owned();
    build_workspace_snapshot(&mgr)
}

#[tauri::command]
pub fn lock_all_vaults(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<WorkspaceSnapshotDto, String> {
    let mut mgr = state.lock_manager()?;
    let ids: Vec<VaultId> = mgr
        .registry()
        .vaults()
        .iter()
        .filter(|v| v.protection == VaultProtection::MasterPassword)
        .map(|v| v.id)
        .collect();
    for id in ids {
        let _ = mgr.lock_vault(id);
    }
    state.purge_clipboard_if_owned();
    let snapshot = build_workspace_snapshot(&mgr)?;
    let _ = app.emit("vaults:locked", ());
    let _ = app.emit("vaults:changed", ());
    let _ = app.emit("app:locked", "manual");
    Ok(snapshot)
}

#[tauri::command]
pub fn remove_vault(
    vault_id: VaultId,
    state: State<'_, AppState>,
) -> Result<WorkspaceSnapshotDto, String> {
    let mut mgr = state.lock_manager()?;
    mgr.remove_vault(vault_id).map_err(|e| e.to_string())?;
    build_workspace_snapshot(&mgr)
}

#[tauri::command]
pub fn change_vault_security(
    req: ChangeVaultSecurityRequest,
    state: State<'_, AppState>,
) -> Result<Vec<VaultSummaryDto>, String> {
    let mut mgr = state.lock_manager()?;
    let sealer = WindowsDpapiSealer;
    let change = match req.mode.as_str() {
        "enable" => {
            let pw = req
                .new_password
                .filter(|s| !s.is_empty())
                .ok_or_else(|| "le mot de passe maître ne peut pas être vide".to_string())?;
            VaultSecurityChange::Enable(SecretString::new(pw))
        }
        "change" => {
            let pw = req
                .new_password
                .filter(|s| !s.is_empty())
                .ok_or_else(|| "le nouveau mot de passe ne peut pas être vide".to_string())?;
            VaultSecurityChange::Change(SecretString::new(pw))
        }
        "remove" => VaultSecurityChange::Remove,
        other => return Err(format!("mode de sécurité inconnu '{other}'")),
    };
    mgr.update_vault_security(
        req.vault_id,
        change,
        KdfParams::default_production(),
        req.remember_on_this_pc,
        &sealer,
    )
    .map_err(|e| e.to_string())?;
    Ok(build_vault_summaries(&mgr))
}

#[tauri::command]
pub fn import_v1_database(
    req: ImportV1Request,
    state: State<'_, AppState>,
) -> Result<V1ImportReportDto, String> {
    let mut mgr = state.lock_manager()?;
    let target = req
        .target_vault_id
        .unwrap_or_else(|| mgr.personal_vault_id());
    let report = mgr
        .import_v1_into(Path::new(&req.v1_db_path), target)
        .map_err(|e| e.to_string())?;
    Ok(report.into())
}

#[tauri::command]
pub fn refresh_vaults(state: State<'_, AppState>) -> Result<WorkspaceSnapshotDto, String> {
    let mut mgr = state.lock_manager()?;
    mgr.poll_shared_vaults_for_changes()
        .map_err(|e| e.to_string())?;
    build_workspace_snapshot(&mgr)
}
