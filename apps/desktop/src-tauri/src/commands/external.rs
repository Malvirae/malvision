use malvision_core::{Protocol, ProtocolConfig};
use malvision_protocols::external::{
    DetectedExternalApps, ExternalAppKind, ExternalPasswordMode, detect_anydesk_path,
    detect_external_apps as detect_bins, detect_rustdesk_path, launch_anydesk, launch_rustdesk,
    resolve_executable_path,
};
use serde::Serialize;
use tauri::{AppHandle, State};
use uuid::Uuid;

use crate::commands::cred_resolver::{resolve_session_connection, update_session_status};
use crate::commands::secrets_and_tools::copy_secret_with_clear;
use crate::sessions::SessionStatus;
use crate::state::AppState;

#[derive(Debug, Clone, Serialize)]
pub struct ExternalLaunchResultDto {
    pub kind: ExternalAppKind,
    pub pid: u32,
    pub executable_path: String,
    pub remote_id: String,
    pub password_mode: ExternalPasswordMode,
    pub clipboard_clear_secs: Option<u64>,
}

#[tauri::command]
pub fn detect_external_apps() -> DetectedExternalApps {
    detect_bins()
}

#[tauri::command]
pub async fn external_launch(
    session_id: Uuid,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<ExternalLaunchResultDto, String> {
    let (resolved, _) = resolve_session_connection(session_id, "", &state)?;
    let conn = resolved.connection;
    let kind = match conn.protocol {
        Protocol::AnyDesk => ExternalAppKind::AnyDesk,
        Protocol::RustDesk => ExternalAppKind::RustDesk,
        _ => return Err("Cette session n'est pas AnyDesk ou RustDesk".to_string()),
    };

    let ProtocolConfig::ExternalApp(ext_cfg) = conn.protocol_config.clone() else {
        return Err("Configuration d'application externe invalide".to_string());
    };
    let remote_id = if ext_cfg.remote_id.trim().is_empty() {
        conn.host.clone()
    } else {
        ext_cfg.remote_id.clone()
    };

    let (anydesk_custom, rustdesk_custom, allow_rustdesk_cli, clear_secs, gen_counter, last_copied) = {
        let s = state.lock_settings()?;
        (
            s.anydesk_path.clone(),
            s.rustdesk_path.clone(),
            s.allow_rustdesk_cli_password,
            s.clipboard_clear_secs,
            state.clipboard_gen.clone(),
            state.last_copied_secret.clone(),
        )
    };

    let secret = resolved.password;
    let outcome = match kind {
        ExternalAppKind::AnyDesk => {
            let exe = resolve_executable_path(
                anydesk_custom.as_deref(),
                detect_anydesk_path(),
                "AnyDesk.exe",
            )
            .map_err(|e| e.to_string())?;
            let id_clone = remote_id.clone();
            let secret_clone = secret.clone();
            tokio::task::spawn_blocking(move || {
                launch_anydesk(&exe, &id_clone, secret_clone.as_ref())
            })
            .await
            .map_err(|e| e.to_string())?
            .map_err(|e| e.to_string())?
        }
        ExternalAppKind::RustDesk => {
            let exe = resolve_executable_path(
                rustdesk_custom.as_deref(),
                detect_rustdesk_path(),
                "rustdesk.exe",
            )
            .map_err(|e| e.to_string())?;
            let id_clone = remote_id.clone();
            let secret_clone = secret.clone();
            tokio::task::spawn_blocking(move || {
                launch_rustdesk(&exe, &id_clone, secret_clone.as_ref(), allow_rustdesk_cli)
            })
            .await
            .map_err(|e| e.to_string())?
            .map_err(|e| e.to_string())?
        }
    };

    let mut copied_clear_secs = None;
    if outcome.password_mode == ExternalPasswordMode::ClipboardRecommended
        && let Some(sec) = secret
    {
        copy_secret_with_clear(sec, clear_secs, gen_counter, last_copied).await?;
        copied_clear_secs = Some(clear_secs);
    }

    update_session_status(
        &app,
        session_id,
        SessionStatus::Connected,
        Some(format!("Lancé (PID {}) · ID {remote_id}", outcome.pid)),
    );

    Ok(ExternalLaunchResultDto {
        kind,
        pid: outcome.pid,
        executable_path: outcome.executable_path,
        remote_id,
        password_mode: outcome.password_mode,
        clipboard_clear_secs: copied_clear_secs,
    })
}
