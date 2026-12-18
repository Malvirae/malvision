use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

use malvision_core::{VaultId, VaultKind};
use malvision_crypto::{KdfParams, SecretString, WindowsDpapiSealer};
use malvision_vault::{VaultSecurityChange, VaultStatus};
use tauri::{AppHandle, Emitter, State};
use uuid::Uuid;

use crate::dto::{
    BootstrapStateDto, V1ImportReportDto, VaultSummaryDto, WorkspaceSnapshotDto,
    build_bootstrap_state, build_vault_summaries, build_workspace_snapshot,
};
use crate::dto_requests::{
    ChangeVaultSecurityRequest, CreateVaultRequest, ImportV1Request, OpenVaultRequest,
    UnlockVaultRequest,
};
use crate::rdp_manager::hide_all_rdp_sessions;
use crate::session_lock::lock_application;
use crate::state::AppState;
use crate::web_manager::hide_all_web_sessions;

fn resolve_auto_personal_vault_path(data_dir: &Path, name: &str) -> PathBuf {
    let default_path = data_dir.join("personal.mvault");
    if !default_path.exists() {
        return default_path;
    }
    let slug: String = name
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .trim_matches('-')
        .to_string();
    let slug = if slug.is_empty() {
        "espace".to_string()
    } else {
        slug
    };
    let candidate = data_dir.join(format!("personal-{slug}.mvault"));
    if !candidate.exists() {
        return candidate;
    }
    let short_id = &Uuid::now_v7().simple().to_string()[..8];
    data_dir.join(format!("personal-{slug}-{short_id}.mvault"))
}

fn mark_unlocked_if_ready(app: &AppHandle, state: &AppState, unlocked_count: usize) {
    if unlocked_count > 0 && state.app_locked.swap(false, Ordering::SeqCst) {
        let _ = app.emit("app:unlocked", ());
    }
}

#[tauri::command]
pub fn get_bootstrap_state(state: State<'_, AppState>) -> Result<BootstrapStateDto, String> {
    let mgr = state.lock_manager()?;
    let settings = state.lock_settings()?;
    let data_dir = state.data_dir.display().to_string();
    let is_locked = state.app_locked.load(Ordering::SeqCst);
    Ok(build_bootstrap_state(
        &mgr,
        &settings,
        &data_dir,
        state.is_portable,
        is_locked,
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
    let is_locked = state.app_locked.load(Ordering::SeqCst);
    Ok(build_bootstrap_state(
        &mgr,
        &settings,
        &data_dir,
        state.is_portable,
        is_locked,
    ))
}

#[tauri::command]
pub fn create_vault(
    app: AppHandle,
    req: CreateVaultRequest,
    state: State<'_, AppState>,
) -> Result<Vec<VaultSummaryDto>, String> {
    let trimmed_name = req.name.trim().to_string();
    if trimmed_name.is_empty() {
        return Err("Veuillez indiquer un nom pour le coffre.".to_string());
    }
    let resolved_path = match req.path.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(p) => PathBuf::from(p),
        None if req.kind == VaultKind::Personal => {
            resolve_auto_personal_vault_path(&state.data_dir, &trimmed_name)
        }
        None => {
            return Err("Veuillez indiquer l'emplacement du coffre partagé.".to_string());
        }
    };

    let mut mgr = state.lock_manager()?;
    let sealer = WindowsDpapiSealer;
    let pw = req
        .password
        .filter(|s| !s.is_empty())
        .map(SecretString::new);
    mgr.register_and_create_vault(
        &resolved_path,
        trimmed_name,
        req.kind,
        pw.as_ref(),
        KdfParams::default_production(),
        req.remember_on_this_pc,
        req.color,
        &sealer,
    )
    .map_err(|e| e.to_string())?;
    let unlocked = mgr.unlocked_vault_count();
    let summaries = build_vault_summaries(&mgr);
    drop(mgr);
    mark_unlocked_if_ready(&app, &state, unlocked);
    state.net_notify.notify_one();
    Ok(summaries)
}

#[tauri::command]
pub fn open_existing_vault(
    app: AppHandle,
    req: OpenVaultRequest,
    state: State<'_, AppState>,
) -> Result<Vec<VaultSummaryDto>, String> {
    let mut mgr = state.lock_manager()?;
    let sealer = WindowsDpapiSealer;
    let id = mgr
        .register_existing_vault(
            &req.path,
            req.read_only,
            req.remember_on_this_pc,
            req.color,
            &sealer,
        )
        .map_err(|e| e.to_string())?;

    if let Some(raw_pw) = req.password.filter(|s| !s.is_empty())
        && mgr.status(id) == Some(&VaultStatus::Locked)
    {
        let pw = SecretString::new(raw_pw);
        if mgr
            .unlock_vault_with_password(id, &pw, req.remember_on_this_pc, &sealer)
            .is_err()
        {
            let _ = mgr.remove_vault(id);
            return Err("Mot de passe incorrect pour ce coffre.".to_string());
        }
    }

    let unlocked = mgr.unlocked_vault_count();
    let summaries = build_vault_summaries(&mgr);
    drop(mgr);
    mark_unlocked_if_ready(&app, &state, unlocked);
    state.net_notify.notify_one();
    Ok(summaries)
}

#[tauri::command]
pub fn unlock_vault(
    app: AppHandle,
    req: UnlockVaultRequest,
    state: State<'_, AppState>,
) -> Result<WorkspaceSnapshotDto, String> {
    let mut mgr = state.lock_manager()?;
    let sealer = WindowsDpapiSealer;
    let pw = SecretString::new(req.password);
    mgr.unlock_vault_with_password(req.vault_id, &pw, req.remember_on_this_pc, &sealer)
        .map_err(|e| e.to_string())?;
    if req.unlock_remembered_others {
        let _ = mgr.unlock_all_auto_unlockable(&sealer);
    }
    let unlocked = mgr.unlocked_vault_count();
    let snapshot = build_workspace_snapshot(&mgr)?;
    drop(mgr);
    if req.dismiss_app_lock {
        mark_unlocked_if_ready(&app, &state, unlocked);
    }
    let _ = app.emit("workspace:changed", ());
    state.net_notify.notify_one();
    Ok(snapshot)
}

#[tauri::command]
pub fn unlock_remembered_vaults(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<WorkspaceSnapshotDto, String> {
    let mut mgr = state.lock_manager()?;
    let sealer = WindowsDpapiSealer;
    let _ = mgr.unlock_all_auto_unlockable(&sealer);
    let unlocked = mgr.unlocked_vault_count();
    let snapshot = build_workspace_snapshot(&mgr)?;
    drop(mgr);
    mark_unlocked_if_ready(&app, &state, unlocked);
    let _ = app.emit("workspace:changed", ());
    state.net_notify.notify_one();
    Ok(snapshot)
}

#[tauri::command]
pub fn dismiss_app_lock(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<WorkspaceSnapshotDto, String> {
    let mgr = state.lock_manager()?;
    let unlocked = mgr.unlocked_vault_count();
    if unlocked == 0 {
        return Err("Déverrouillez au moins un coffre pour accéder au cockpit.".to_string());
    }
    let snapshot = build_workspace_snapshot(&mgr)?;
    drop(mgr);
    mark_unlocked_if_ready(&app, &state, unlocked);
    let _ = app.emit("workspace:changed", ());
    state.net_notify.notify_one();
    Ok(snapshot)
}

#[tauri::command]
pub fn lock_vault(
    app: AppHandle,
    vault_id: VaultId,
    state: State<'_, AppState>,
) -> Result<WorkspaceSnapshotDto, String> {
    let mut mgr = state.lock_manager()?;
    mgr.lock_vault(vault_id).map_err(|e| e.to_string())?;
    let now_locked = !mgr.registry().vaults().is_empty() && mgr.unlocked_vault_count() == 0;
    state.purge_clipboard_if_owned();
    let snapshot = build_workspace_snapshot(&mgr)?;
    drop(mgr);
    if now_locked {
        state.app_locked.store(true, Ordering::SeqCst);
        hide_all_rdp_sessions(&app);
        hide_all_web_sessions(&app);
        let _ = app.emit("vaults:locked", ());
        let _ = app.emit("app:locked", "manual");
    }
    Ok(snapshot)
}

#[tauri::command]
pub fn lock_all_vaults(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<WorkspaceSnapshotDto, String> {
    lock_application(&app, "manual");
    let mgr = state.lock_manager()?;
    build_workspace_snapshot(&mgr)
}

#[tauri::command]
pub fn remove_vault(
    app: AppHandle,
    vault_id: VaultId,
    state: State<'_, AppState>,
) -> Result<WorkspaceSnapshotDto, String> {
    let mut mgr = state.lock_manager()?;
    mgr.remove_vault(vault_id).map_err(|e| e.to_string())?;
    let is_empty = mgr.registry().vaults().is_empty();
    let snapshot = build_workspace_snapshot(&mgr)?;
    drop(mgr);
    if is_empty {
        state.app_locked.store(false, Ordering::SeqCst);
        let _ = app.emit("app:unlocked", ());
    }
    Ok(snapshot)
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
        .or_else(|| mgr.personal_vault_id())
        .or_else(|| mgr.first_writable_vault_id())
        .ok_or_else(|| "Aucun coffre disponible en écriture pour l'import.".to_string())?;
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
