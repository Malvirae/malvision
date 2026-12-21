use std::sync::{Arc, Mutex};
use std::time::Duration;

use malvision_core::{KeyboardHookMode, Protocol, ProtocolConfig};
use malvision_protocols::rdp::{
    RdpHostBounds, RdpHostEvent, RdpNativeHost, RdpSessionConfig, resolve_rdp_connection_identity,
};
use tauri::{AppHandle, Manager, State};
use tokio::sync::mpsc;
use uuid::Uuid;

use crate::commands::cred_resolver::{
    ResolvedSessionConnection, resolve_session_connection, update_session_status,
};
use crate::commands::rdp_events::{emit_rdp_status, handle_rdp_host_event};
use crate::rdp_manager::{
    RdpSessionSnapshotDto, RdpStateRegistry, RdpStatusEventDto, destroy_rdp_session,
    insert_host_on_main, resolve_parent_hwnd_raw, run_on_main_async, set_visible_rdp_sessions,
    sync_host_bounds_on_main, with_main_host_mut, with_main_hosts_mut,
};
use crate::sessions::SessionStatus;
use crate::state::AppState;

struct RdpConnectingGuard {
    rdp: Arc<Mutex<RdpStateRegistry>>,
    session_id: Uuid,
}

impl Drop for RdpConnectingGuard {
    fn drop(&mut self) {
        if let Ok(mut reg) = self.rdp.lock() {
            reg.clear_connecting(self.session_id);
        }
    }
}

fn default_hook_from_str(s: &str) -> KeyboardHookMode {
    match s {
        "local" => KeyboardHookMode::OnLocal,
        _ => KeyboardHookMode::OnRemote,
    }
}

pub(crate) fn build_rdp_config(
    session_id: Uuid,
    bounds: RdpHostBounds,
    state: &AppState,
) -> Result<RdpSessionConfig, String> {
    let (resolved, _) = resolve_session_connection(session_id, "", state)?;
    let default_hook = state
        .lock_settings()
        .map(|s| default_hook_from_str(&s.rdp_default_keyboard_hook))
        .unwrap_or(KeyboardHookMode::OnRemote);
    build_rdp_config_from_resolved(resolved, bounds, default_hook)
}

pub(crate) fn build_rdp_config_from_resolved(
    resolved: ResolvedSessionConnection,
    bounds: RdpHostBounds,
    default_hook: KeyboardHookMode,
) -> Result<RdpSessionConfig, String> {
    let conn = resolved.connection;
    if conn.protocol != Protocol::Rdp {
        return Err("Cette session n'est pas de type RDP".to_string());
    }
    let ProtocolConfig::Rdp(rdp_cfg) = conn.protocol_config.clone() else {
        return Err("Configuration RDP invalide".to_string());
    };

    let (domain, username, source) = resolve_rdp_connection_identity(
        resolved.linked_username.as_deref(),
        resolved.linked_domain.as_deref(),
        conn.username.as_deref(),
        rdp_cfg.domain.as_deref(),
        resolved.is_personal_override,
    );
    let port = conn.effective_port().unwrap_or(3389);
    tracing::info!(
        has_domain = !domain.is_empty(),
        source = ?source,
        host = %conn.host,
        port,
        "Resolved RDP identity"
    );

    let keyboard_hook_mode = if rdp_cfg.keyboard_hook_mode == KeyboardHookMode::OnLocal {
        KeyboardHookMode::OnLocal
    } else {
        default_hook
    };

    Ok(RdpSessionConfig {
        host: conn.host.clone(),
        port,
        username,
        domain,
        password: resolved.password,
        dynamic_resolution: rdp_cfg.dynamic_resolution,
        custom_resolution: rdp_cfg.custom_resolution,
        redirect_clipboard: rdp_cfg.redirect_clipboard,
        redirect_drives: rdp_cfg.redirect_drives,
        redirect_audio: rdp_cfg.redirect_audio,
        redirect_printers: rdp_cfg.redirect_printers,
        multi_monitor: rdp_cfg.multi_monitor,
        gateway_host: rdp_cfg.gateway_host,
        keyboard_hook_mode,
        width: bounds.width.max(640) as u32,
        height: bounds.height.max(480) as u32,
    })
}

#[tauri::command]
pub async fn rdp_connect(
    session_id: Uuid,
    window_label: String,
    bounds: RdpHostBounds,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<RdpSessionSnapshotDto, String> {
    let existing_opt = state.lock_rdp()?.snapshot(session_id);
    if let Some(mut existing) = existing_opt
        && existing.active
    {
        if existing.window_label != window_label {
            state
                .lock_rdp()?
                .set_window_label(session_id, window_label.clone());
            let app_clone = app.clone();
            let label_clone = window_label.clone();
            let _ = run_on_main_async(&app, move || {
                let hwnd = resolve_parent_hwnd_raw(&app_clone, &label_clone)?;
                let _ = sync_host_bounds_on_main(session_id, Some(hwnd), bounds, true);
                Ok(())
            })
            .await;
            existing.window_label = window_label;
        }
        return Ok(existing);
    }

    let config = build_rdp_config(session_id, bounds, &state)?;
    let endpoint = format!("{}:{}", config.host, config.port);

    {
        let mut reg = state.lock_rdp()?;
        reg.try_begin_connecting(session_id, window_label.clone())
            .map_err(|()| "Connexion RDP déjà en cours".to_string())?;
    }
    let _guard = RdpConnectingGuard {
        rdp: Arc::clone(&state.rdp),
        session_id,
    };

    let (ev_tx, mut ev_rx) = mpsc::unbounded_channel::<RdpHostEvent>();
    let app_clone = app.clone();
    let cfg_clone = config.clone();
    let label_clone = window_label.clone();

    let create_res = run_on_main_async(&app, move || {
        let parent_hwnd = resolve_parent_hwnd_raw(&app_clone, &label_clone)?;
        let mut host =
            RdpNativeHost::create(parent_hwnd, bounds, ev_tx).map_err(|e| e.to_string())?;
        let _ = host.set_bounds(bounds, true);
        host.connect(&cfg_clone).map_err(|e| e.to_string())?;
        insert_host_on_main(session_id, host);
        Ok(())
    })
    .await;

    if let Err(err) = create_res {
        if let Ok(mut reg) = state.lock_rdp() {
            reg.update_status(session_id, SessionStatus::Error, Some(err.clone()), None);
        }
        update_session_status(&app, session_id, SessionStatus::Error, Some(err.clone()));
        emit_rdp_status(
            &app,
            session_id,
            RdpStatusEventDto {
                status: SessionStatus::Error,
                detail: Some(err.clone()),
                disconnect_code: None,
                fullscreen: false,
            },
        );
        return Err(err);
    }

    update_session_status(
        &app,
        session_id,
        SessionStatus::Connecting,
        Some(format!("Connexion RDP vers {endpoint}…")),
    );

    let pump_app = app.clone();
    let pump_endpoint = endpoint.clone();
    tauri::async_runtime::spawn(async move {
        while let Some(ev) = ev_rx.recv().await {
            handle_rdp_host_event(&pump_app, session_id, &pump_endpoint, ev).await;
        }
    });

    Ok(state
        .lock_rdp()?
        .snapshot(session_id)
        .unwrap_or(RdpSessionSnapshotDto {
            active: true,
            status: SessionStatus::Connecting,
            last_error: None,
            disconnect_code: None,
            fullscreen: false,
            window_label,
        }))
}

#[tauri::command]
pub async fn rdp_sync_bounds(
    session_id: Uuid,
    window_label: String,
    bounds: RdpHostBounds,
    visible: bool,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let owner_label = state
        .lock_sessions()?
        .get(session_id)
        .map(|s| s.window_label.clone());
    if owner_label.as_deref() != Some(window_label.as_str()) {
        return Ok(());
    }
    if visible && (bounds.width < 50 || bounds.height < 50) {
        return Ok(());
    }

    let prev_label = state.lock_rdp()?.window_label(session_id);
    let reparent_label = if prev_label.as_deref() != Some(window_label.as_str()) {
        state
            .lock_rdp()?
            .set_window_label(session_id, window_label.clone());
        Some(window_label)
    } else {
        None
    };

    let app_clone = app.clone();
    let display_req = run_on_main_async(&app, move || {
        let new_hwnd = match reparent_label {
            Some(ref lbl) => Some(resolve_parent_hwnd_raw(&app_clone, lbl)?),
            None => None,
        };
        sync_host_bounds_on_main(session_id, new_hwnd, bounds, visible)
    })
    .await?;

    if let Some((w, h)) = display_req {
        let gen_val = state.lock_rdp()?.bump_display_gen(session_id);
        let debounce_app = app.clone();
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(Duration::from_millis(140)).await;
            let st = debounce_app.state::<AppState>();
            let ok = st
                .lock_rdp()
                .map(|r| r.is_display_gen_current(session_id, gen_val))
                .unwrap_or(false);
            if ok {
                let _ = debounce_app.run_on_main_thread(move || {
                    let _ = with_main_host_mut(session_id, |host| {
                        host.apply_display_settings(w, h);
                    });
                });
            }
        });
    }
    Ok(())
}

#[tauri::command]
pub async fn rdp_send_action(
    session_id: Uuid,
    action: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let fs_state = run_on_main_async(&app, move || {
        with_main_host_mut(session_id, |host| match action.as_str() {
            "ctrl_alt_del" => host
                .send_ctrl_alt_del()
                .map(|()| None)
                .map_err(|e| e.to_string()),
            "ctrl_alt_end" => host
                .send_ctrl_alt_end()
                .map(|()| None)
                .map_err(|e| e.to_string()),
            "fullscreen" => {
                let next_fs = !host.is_full_screen();
                host.set_fullscreen(next_fs)
                    .map(|()| Some(next_fs))
                    .map_err(|e| e.to_string())
            }
            "focus" => {
                host.focus();
                Ok(None)
            }
            _ => Err(format!("Action RDP inconnue : {action}")),
        })?
    })
    .await?;

    if let Some(fs) = fs_state
        && let Ok(mut reg) = state.lock_rdp()
    {
        reg.set_fullscreen(session_id, fs);
    }
    Ok(())
}

#[tauri::command]
pub async fn rdp_disconnect(session_id: Uuid, app: AppHandle) -> Result<(), String> {
    destroy_rdp_session(&app, session_id);
    let _ = run_on_main_async(&app, move || {
        with_main_hosts_mut(|map| {
            if let Some(mut host) = map.remove(&session_id) {
                host.disconnect_and_destroy();
            }
        });
        Ok(())
    })
    .await;
    Ok(())
}

#[tauri::command]
pub fn rdp_get_snapshot(
    session_id: Uuid,
    state: State<'_, AppState>,
) -> Result<Option<RdpSessionSnapshotDto>, String> {
    Ok(state.lock_rdp()?.snapshot(session_id))
}

#[tauri::command]
pub async fn rdp_set_visible_sessions(
    window_label: String,
    visible_session_ids: Vec<Uuid>,
    app: AppHandle,
) -> Result<(), String> {
    set_visible_rdp_sessions(&app, &window_label, visible_session_ids).await
}

#[cfg(test)]
#[path = "rdp_tests.rs"]
mod tests;
