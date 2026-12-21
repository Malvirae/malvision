use std::sync::atomic::Ordering;

use chrono::Utc;
use malvision_core::{ConnectionId, Protocol};
use serde::Serialize;
use tauri::window::Color;
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder};
use uuid::Uuid;

use crate::dto::{WorkspaceSnapshotDto, build_workspace_snapshot};
use crate::rdp_manager::{
    destroy_all_rdp_sessions, destroy_rdp_session, destroy_rdp_session_async, reparent_rdp_session,
};
use crate::sessions::{SessionStatus, SessionTabDto};
use crate::state::{AppState, UiThemeMode};
use crate::tray::show_main_window;
use crate::web_manager::{close_all_web_sessions, close_web_session};

#[derive(Debug, Clone, Serialize)]
pub struct OpenSessionResultDto {
    pub session: SessionTabDto,
    pub snapshot: WorkspaceSnapshotDto,
}

fn emit_sessions_changed(app: &AppHandle, sessions: &[SessionTabDto]) {
    let _ = app.emit("sessions:changed", sessions);
}

fn emit_workspace_changed(app: &AppHandle) {
    let _ = app.emit("workspace:changed", ());
}

#[tauri::command]
pub fn open_session(
    connection_id: ConnectionId,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<OpenSessionResultDto, String> {
    let (connection, snapshot) = {
        let mut mgr = state.lock_manager()?;
        let vault_id = mgr
            .find_connection_vault(connection_id)
            .map_err(|e| e.to_string())?;
        let conn = mgr
            .store(vault_id)
            .map_err(|e| e.to_string())?
            .get_connection(connection_id)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "Connexion introuvable".to_string())?;
        if matches!(conn.protocol, Protocol::AnyDesk | Protocol::RustDesk) {
            return Err(
                "Les connexions AnyDesk et RustDesk se lancent directement sans onglet."
                    .to_string(),
            );
        }
        mgr.record_connection_used(connection_id, Utc::now())
            .map_err(|e| e.to_string())?;
        let snapshot = build_workspace_snapshot(&mgr)?;
        (conn, snapshot)
    };

    let (session, all_sessions) = {
        let mut reg = state.lock_sessions()?;
        let session = reg.open_session(&connection, "main");
        let list = reg.list_sessions();
        (session, list)
    };

    emit_sessions_changed(&app, &all_sessions);
    Ok(OpenSessionResultDto { session, snapshot })
}

#[tauri::command]
pub fn list_sessions(state: State<'_, AppState>) -> Result<Vec<SessionTabDto>, String> {
    let reg = state.lock_sessions()?;
    Ok(reg.list_sessions())
}

#[tauri::command]
pub async fn close_session(
    session_id: Uuid,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Vec<SessionTabDto>, String> {
    state.disconnect_ssh_session(session_id);
    state.disconnect_file_session(session_id);
    if let Ok(mut reg) = state.lock_rdp() {
        reg.remove_session(session_id);
    }
    destroy_rdp_session_async(&app, session_id).await;
    close_web_session(&app, session_id);

    let (removed, all_sessions) = {
        let mut reg = state.lock_sessions()?;
        let removed = reg.close_session(session_id);
        let list = reg.list_sessions();
        (removed, list)
    };

    if let Some(session) = removed
        && session.window_label.starts_with("detached-")
        && let Some(win) = app.get_window(&session.window_label)
    {
        let _ = win.destroy();
    }

    emit_sessions_changed(&app, &all_sessions);
    Ok(all_sessions)
}

#[tauri::command]
pub fn duplicate_session(
    session_id: Uuid,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<OpenSessionResultDto, String> {
    let connection_id = {
        let reg = state.lock_sessions()?;
        reg.get(session_id)
            .map(|s| s.connection_id)
            .ok_or_else(|| "Session introuvable".to_string())?
    };
    open_session(connection_id, app, state)
}

#[tauri::command]
pub fn reconnect_session(
    session_id: Uuid,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<SessionTabDto, String> {
    let (existing, initial_status) = {
        let reg = state.lock_sessions()?;
        let existing = reg
            .get(session_id)
            .cloned()
            .ok_or_else(|| "Session introuvable".to_string())?;
        let st = if matches!(
            existing.protocol,
            Protocol::Ssh
                | Protocol::Sftp
                | Protocol::Ftps
                | Protocol::Ftp
                | Protocol::Rdp
                | Protocol::Web
        ) {
            SessionStatus::Connecting
        } else {
            SessionStatus::Connected
        };
        (existing, st)
    };
    if existing.protocol == Protocol::Ssh {
        state.disconnect_ssh_session(session_id);
    } else if matches!(
        existing.protocol,
        Protocol::Sftp | Protocol::Ftps | Protocol::Ftp
    ) {
        state.disconnect_file_session(session_id);
    } else if existing.protocol == Protocol::Rdp {
        destroy_rdp_session(&app, session_id);
    } else if existing.protocol == Protocol::Web {
        close_web_session(&app, session_id);
    }

    let (updated, all_sessions) = {
        let mut reg = state.lock_sessions()?;
        let endpoint = match existing.port {
            Some(p) => format!("{}:{p}", existing.host),
            None => existing.host.clone(),
        };
        let detail = format!(
            "Session prête ({} · {})",
            existing.protocol.display_name(),
            endpoint
        );
        let updated = reg
            .update_status(session_id, initial_status, Some(detail))
            .ok_or_else(|| "Session introuvable".to_string())?;
        let list = reg.list_sessions();
        (updated, list)
    };

    emit_sessions_changed(&app, &all_sessions);
    Ok(updated)
}

#[tauri::command]
pub async fn detach_session_to_window(
    session_id: Uuid,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<SessionTabDto, String> {
    let existing = {
        let reg = state.lock_sessions()?;
        reg.get(session_id)
            .cloned()
            .ok_or_else(|| "Session introuvable".to_string())?
    };

    if existing.window_label.starts_with("detached-") {
        if let Some(win) = app.get_window(&existing.window_label) {
            let _ = win.show();
            let _ = win.set_focus();
        }
        return Ok(existing);
    }

    let theme_mode = state
        .lock_settings()
        .map(|s| s.theme_mode)
        .unwrap_or(UiThemeMode::Dark);
    let (bg_color, initial_theme) = match theme_mode {
        UiThemeMode::Light => (Color(243, 245, 250, 255), "light"),
        UiThemeMode::Dark => (Color(7, 8, 12, 255), "dark"),
    };

    let label = format!("detached-{session_id}");
    let url = WebviewUrl::App("index.html".into());
    let init_script = format!(
        "window.__MALVISION_DETACHED_SESSION_ID__ = {:?}; window.__MALVISION_INITIAL_THEME__ = {:?};",
        session_id.to_string(),
        initial_theme
    );

    WebviewWindowBuilder::new(&app, &label, url)
        .title(format!("Malvision — {}", existing.title))
        .inner_size(1180.0, 760.0)
        .min_inner_size(720.0, 480.0)
        .decorations(false)
        .resizable(true)
        .center()
        .transparent(false)
        .background_color(bg_color)
        .additional_browser_args(crate::web_manager::WEBVIEW2_LEAN_BROWSER_ARGS)
        .initialization_script(&init_script)
        .build()
        .map_err(|e| format!("Impossible d'ouvrir la fenêtre détachée : {e}"))?;

    let (updated, all_sessions) = {
        let mut reg = state.lock_sessions()?;
        let updated = reg
            .set_window_label(session_id, &label)
            .ok_or_else(|| "Session introuvable".to_string())?;
        let list = reg.list_sessions();
        (updated, list)
    };

    if existing.protocol == Protocol::Rdp {
        let _ = reparent_rdp_session(&app, session_id, &label, false).await;
    }

    emit_sessions_changed(&app, &all_sessions);
    Ok(updated)
}

#[tauri::command]
pub async fn reattach_session_to_main(
    session_id: Uuid,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<SessionTabDto, String> {
    let (old_label, protocol, updated, all_sessions) = {
        let mut reg = state.lock_sessions()?;
        let (old_label, protocol) = reg
            .get(session_id)
            .map(|s| (s.window_label.clone(), s.protocol))
            .ok_or_else(|| "Session introuvable".to_string())?;
        let updated = reg
            .set_window_label(session_id, "main")
            .ok_or_else(|| "Session introuvable".to_string())?;
        let list = reg.list_sessions();
        (old_label, protocol, updated, list)
    };

    if protocol == Protocol::Rdp {
        let _ = reparent_rdp_session(&app, session_id, "main", false).await;
    }

    show_main_window(&app);
    emit_sessions_changed(&app, &all_sessions);
    let _ = app.emit_to("main", "session:focus", session_id);
    emit_workspace_changed(&app);

    if old_label.starts_with("detached-")
        && let Some(win) = app.get_window(&old_label)
    {
        let _ = win.destroy();
    }

    Ok(updated)
}

pub fn shutdown_and_exit_app(app: &AppHandle, state: &AppState) {
    state.purge_clipboard_if_owned();
    state.disconnect_all_ssh_sessions();
    state.disconnect_all_file_sessions();
    state.cancel_all_net_tasks();
    crate::session_lock::shutdown_session_lock_watcher(state);
    destroy_all_rdp_sessions(app);
    close_all_web_sessions(app);
    state.quitting_confirmed.store(true, Ordering::SeqCst);
    app.exit(0);
}

#[tauri::command]
pub fn confirm_quit_app(app: AppHandle, state: State<'_, AppState>) {
    shutdown_and_exit_app(&app, &state);
}
