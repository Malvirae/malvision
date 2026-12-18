use malvision_protocols::rdp::{RdpHostBounds, launch_native_mstsc_multimon};
use serde::Serialize;
use tauri::{AppHandle, State};
use uuid::Uuid;

use crate::commands::cred_resolver::update_session_status;
use crate::commands::rdp::build_rdp_config;
use crate::commands::rdp_events::emit_rdp_status;
use crate::rdp_manager::{RdpStatusEventDto, destroy_rdp_session};
use crate::sessions::SessionStatus;
use crate::state::AppState;

#[derive(Debug, Clone, Serialize)]
pub struct NativeMstscLaunchDto {
    pub pid: u32,
    pub host: String,
    pub port: u16,
    pub credential_injected: bool,
}

#[tauri::command]
pub async fn rdp_launch_native_mstsc(
    session_id: Uuid,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<NativeMstscLaunchDto, String> {
    destroy_rdp_session(&app, session_id);

    let mut config = build_rdp_config(
        session_id,
        RdpHostBounds {
            x: 0,
            y: 0,
            width: 1280,
            height: 720,
        },
        &state,
    )?;
    config.multi_monitor = true;

    let host = config.host.clone();
    let port = config.port;
    let launched = tokio::task::spawn_blocking(move || launch_native_mstsc_multimon(&config))
        .await
        .map_err(|e| format!("Erreur tâche lancement mstsc.exe : {e}"))?
        .map_err(|e| e.to_string())?;

    let detail = format!("Multi-écrans natif Windows (mstsc · PID {})", launched.pid);
    update_session_status(
        &app,
        session_id,
        SessionStatus::Connected,
        Some(detail.clone()),
    );
    emit_rdp_status(
        &app,
        session_id,
        RdpStatusEventDto {
            status: SessionStatus::Connected,
            detail: Some(detail),
            disconnect_code: None,
            fullscreen: false,
        },
    );

    Ok(NativeMstscLaunchDto {
        pid: launched.pid,
        host,
        port,
        credential_injected: launched.credential_injected,
    })
}
