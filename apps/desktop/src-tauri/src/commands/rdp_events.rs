use malvision_protocols::rdp::RdpHostEvent;
use tauri::{AppHandle, Emitter, Manager};
use uuid::Uuid;

use crate::commands::cred_resolver::update_session_status;
use crate::rdp_manager::{
    RdpStatusEventDto, destroy_rdp_session_async, run_on_main_async, with_main_host_mut,
    with_main_hosts_mut,
};
use crate::sessions::SessionStatus;
use crate::state::AppState;

pub(crate) fn emit_rdp_status(app: &AppHandle, session_id: Uuid, dto: RdpStatusEventDto) {
    let _ = app.emit(&format!("rdp:status:{session_id}"), dto);
}

pub(crate) async fn handle_rdp_host_event(
    app: &AppHandle,
    session_id: Uuid,
    endpoint: &str,
    ev: RdpHostEvent,
) {
    let state = app.state::<AppState>();
    match ev {
        RdpHostEvent::Connecting => {
            if let Ok(mut reg) = state.lock_rdp() {
                reg.update_status(session_id, SessionStatus::Connecting, None, None);
            }
            update_session_status(
                app,
                session_id,
                SessionStatus::Connecting,
                Some(format!("Négociation RDP {endpoint}…")),
            );
        }
        RdpHostEvent::Connected => {
            let (monitors, is_fs) = run_on_main_async(app, move || {
                Ok(with_main_host_mut(session_id, |h| {
                    h.restore_embedded_view();
                    let count = h.remote_monitor_count().unwrap_or(1);
                    let fs = h.is_full_screen();
                    (count, fs)
                })
                .unwrap_or((1, false)))
            })
            .await
            .unwrap_or((1, false));

            if let Ok(mut reg) = state.lock_rdp() {
                reg.update_status(session_id, SessionStatus::Connected, None, None);
                reg.set_fullscreen(session_id, is_fs);
            }
            let detail = Some(if monitors > 1 {
                format!("Connecté · Multi-écrans ({monitors} moniteurs) · {endpoint}")
            } else {
                format!("Connecté · 1 écran actif · {endpoint}")
            });
            update_session_status(app, session_id, SessionStatus::Connected, detail.clone());
            emit_rdp_status(
                app,
                session_id,
                RdpStatusEventDto {
                    status: SessionStatus::Connected,
                    detail,
                    disconnect_code: None,
                    fullscreen: is_fs,
                },
            );
        }
        RdpHostEvent::AutoReconnecting => {
            let detail = Some("Reconnexion RDP automatique…".to_string());
            update_session_status(app, session_id, SessionStatus::Connecting, detail.clone());
            emit_rdp_status(
                app,
                session_id,
                RdpStatusEventDto {
                    status: SessionStatus::Connecting,
                    detail,
                    disconnect_code: None,
                    fullscreen: false,
                },
            );
        }
        RdpHostEvent::FullscreenChanged(fs) => {
            if let Ok(mut reg) = state.lock_rdp() {
                reg.set_fullscreen(session_id, fs);
            }
            if !fs {
                let _ = app.run_on_main_thread(move || {
                    let _ = with_main_host_mut(session_id, |h| h.restore_embedded_view());
                });
            }
            let detail = state
                .lock_rdp()
                .ok()
                .and_then(|r| r.snapshot(session_id))
                .and_then(|s| s.last_error);
            emit_rdp_status(
                app,
                session_id,
                RdpStatusEventDto {
                    status: SessionStatus::Connected,
                    detail,
                    disconnect_code: None,
                    fullscreen: fs,
                },
            );
        }
        RdpHostEvent::Disconnected { code, reason } => {
            let exact_reason_opt = run_on_main_async(app, move || {
                let mut resolved = Some(reason);
                with_main_hosts_mut(|map| {
                    if let Some(host) = map.get(&session_id)
                        && host.connection_state() == 2
                    {
                        tracing::debug!(
                            session_id = %session_id,
                            code,
                            "RDP OnDisconnected ignored while auto-reconnect is active (state=2)"
                        );
                        resolved = None;
                        return;
                    }
                    if let Some(mut host) = map.remove(&session_id) {
                        resolved = Some(host.describe_disconnect(code));
                        host.disconnect_and_destroy();
                        if map.is_empty() {
                            malvision_protocols::rdp::trim_after_all_rdp_closed();
                        }
                    }
                });
                Ok(resolved)
            })
            .await
            .unwrap_or_else(|_| Some("Session RDP terminée".to_string()));

            let Some(exact_reason) = exact_reason_opt else {
                return;
            };

            let next_status = if malvision_protocols::rdp::is_normal_disconnect_code(code) {
                SessionStatus::Disconnected
            } else {
                SessionStatus::Error
            };
            if let Ok(mut reg) = state.lock_rdp() {
                reg.update_status(
                    session_id,
                    next_status,
                    Some(exact_reason.clone()),
                    Some(code),
                );
            }
            update_session_status(app, session_id, next_status, Some(exact_reason.clone()));
            emit_rdp_status(
                app,
                session_id,
                RdpStatusEventDto {
                    status: next_status,
                    detail: Some(exact_reason),
                    disconnect_code: Some(code),
                    fullscreen: false,
                },
            );
        }
        RdpHostEvent::LogonNotice { code, message } => {
            tracing::info!(
                session_id = %session_id,
                code,
                %message,
                "RDP logon notice (non-fatal)"
            );
        }
        RdpHostEvent::FatalError(msg) => {
            destroy_rdp_session_async(app, session_id).await;
            if let Ok(mut reg) = state.lock_rdp() {
                reg.update_status(session_id, SessionStatus::Error, Some(msg.clone()), None);
            }
            update_session_status(app, session_id, SessionStatus::Error, Some(msg.clone()));
            emit_rdp_status(
                app,
                session_id,
                RdpStatusEventDto {
                    status: SessionStatus::Error,
                    detail: Some(msg),
                    disconnect_code: None,
                    fullscreen: false,
                },
            );
        }
    }
}
