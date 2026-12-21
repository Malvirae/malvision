use std::sync::Arc;

use malvision_core::validation::validate_web_url;
use malvision_core::{Protocol, ProtocolConfig};
use tauri::{
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, Position, Rect, Size, State, Url,
    WebviewBuilder, WebviewUrl,
};
use uuid::Uuid;

use crate::commands::cred_resolver::update_session_status;
use crate::sessions::SessionStatus;
use crate::state::AppState;
use crate::web_manager::{
    IntWebBounds, WebBoundsDto, WebNavEventDto, WebSessionEntry, WebSessionSnapshotDto,
    close_web_session, set_visible_web_sessions,
};

fn build_child_webview(
    app: &AppHandle,
    session_id: Uuid,
    entry: &WebSessionEntry,
    bounds: WebBoundsDto,
    visible: bool,
) -> Result<(), String> {
    if let Some(existing) = app.get_webview(&entry.webview_label) {
        let _ = existing.close();
    }
    let parsed_url = Url::parse(&entry.current_url).map_err(|e| format!("URL invalide : {e}"))?;
    let window = app
        .get_window(&entry.window_label)
        .ok_or_else(|| format!("Fenêtre '{}' introuvable", entry.window_label))?;

    let _ = std::fs::create_dir_all(&entry.data_dir);

    let mut builder = WebviewBuilder::new(&entry.webview_label, WebviewUrl::External(parsed_url))
        .data_directory(entry.data_dir.clone());
    let browser_args = if entry.ignore_cert_errors {
        format!(
            "{} --ignore-certificate-errors",
            crate::web_manager::WEBVIEW2_LEAN_BROWSER_ARGS
        )
    } else {
        crate::web_manager::WEBVIEW2_LEAN_BROWSER_ARGS.to_string()
    };
    builder = builder.additional_browser_args(&browser_args);
    if let Some(ref ua) = entry.user_agent {
        builder = builder.user_agent(ua);
    }

    let nav_app = app.clone();
    let web_arc = Arc::clone(&app.state::<AppState>().web);
    let iso = entry.isolated_session;
    let nocert = entry.ignore_cert_errors;
    builder = builder.on_navigation(move |url| {
        let url_str = url.to_string();
        if let Ok(mut w) = web_arc.lock() {
            w.update_url(session_id, url_str.clone());
        }
        let _ = nav_app.emit(
            &format!("web:nav:{session_id}"),
            WebNavEventDto {
                url: url_str,
                isolated_session: iso,
                ignore_cert_errors: nocert,
            },
        );
        true
    });

    let child = window
        .add_child(
            builder,
            LogicalPosition::new(bounds.x, bounds.y),
            LogicalSize::new(bounds.width.max(100.0), bounds.height.max(100.0)),
        )
        .map_err(|e| format!("Impossible de créer l'onglet Web : {e}"))?;

    if !visible {
        let _ = child.hide();
    }
    Ok(())
}

#[tauri::command]
pub async fn web_open(
    session_id: Uuid,
    window_label: String,
    bounds: WebBoundsDto,
    visible: bool,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<WebSessionSnapshotDto, String> {
    if let Some(mut entry) = state.lock_web()?.get(session_id) {
        if entry.window_label == window_label && app.get_webview(&entry.webview_label).is_some() {
            return Ok(entry.snapshot());
        }
        entry.window_label = window_label.clone();
        build_child_webview(&app, session_id, &entry, bounds, visible)?;
        state
            .lock_web()?
            .update_window_label(session_id, window_label);
        return Ok(entry.snapshot());
    }

    let conn = {
        let conn_id = state
            .lock_sessions()?
            .get(session_id)
            .map(|s| s.connection_id)
            .ok_or_else(|| "Session introuvable".to_string())?;
        let mgr = state.lock_manager()?;
        let vault_id = mgr
            .find_connection_vault(conn_id)
            .map_err(|e| e.to_string())?;
        mgr.store(vault_id)
            .map_err(|e| e.to_string())?
            .get_connection(conn_id)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "Connexion introuvable".to_string())?
    };

    if conn.protocol != Protocol::Web {
        return Err("Cette session n'est pas de type Web".to_string());
    }
    let ProtocolConfig::Web(web_cfg) = conn.protocol_config.clone() else {
        return Err("Configuration Web invalide".to_string());
    };

    let raw_url = if web_cfg.url.trim().is_empty() {
        format!("https://{}", conn.host)
    } else {
        web_cfg.url.clone()
    };
    let valid_url = validate_web_url(&raw_url).map_err(|e| e.to_string())?;

    let profile_name = if web_cfg.isolated_session {
        conn.id.to_string()
    } else {
        "shared".to_string()
    };
    let profile_dir_name = if web_cfg.ignore_cert_errors {
        format!("{profile_name}_nocert")
    } else {
        profile_name
    };
    let data_dir = state.data_dir.join("web_profiles").join(profile_dir_name);

    let entry = WebSessionEntry {
        webview_label: format!("web-sess-{session_id}"),
        window_label,
        current_url: valid_url.clone(),
        isolated_session: web_cfg.isolated_session,
        ignore_cert_errors: web_cfg.ignore_cert_errors,
        user_agent: web_cfg
            .custom_user_agent
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string),
        data_dir,
        last_bounds: Some((IntWebBounds::from_dto(bounds), visible)),
    };

    build_child_webview(&app, session_id, &entry, bounds, visible)?;
    state.lock_web()?.upsert(session_id, entry.clone());
    update_session_status(&app, session_id, SessionStatus::Connected, Some(valid_url));

    Ok(entry.snapshot())
}

#[tauri::command]
pub async fn web_sync_bounds(
    session_id: Uuid,
    window_label: String,
    bounds: WebBoundsDto,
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
    if visible && (bounds.width < 50.0 || bounds.height < 50.0) {
        return Ok(());
    }

    let Some(mut entry) = state.lock_web()?.get(session_id) else {
        return Ok(());
    };

    if entry.window_label != window_label {
        entry.window_label = window_label.clone();
        build_child_webview(&app, session_id, &entry, bounds, visible)?;
        state
            .lock_web()?
            .update_window_label(session_id, window_label);
        return Ok(());
    }

    if let Some(wv) = app.get_webview(&entry.webview_label) {
        let Some(rounded) = state
            .lock_web()?
            .try_update_bounds(session_id, bounds, visible)
        else {
            return Ok(());
        };
        let rect = Rect {
            position: Position::Logical(LogicalPosition::new(
                f64::from(rounded.x),
                f64::from(rounded.y),
            )),
            size: Size::Logical(LogicalSize::new(
                f64::from(rounded.width),
                f64::from(rounded.height),
            )),
        };
        let _ = wv.set_bounds(rect);
        if visible {
            let _ = wv.show();
        } else {
            let _ = wv.hide();
        }
    } else if visible {
        build_child_webview(&app, session_id, &entry, bounds, true)?;
        let _ = state
            .lock_web()?
            .try_update_bounds(session_id, bounds, true);
    }
    Ok(())
}

#[tauri::command]
pub async fn web_navigate(
    session_id: Uuid,
    url: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let normalized = if !url.trim().starts_with("http://") && !url.trim().starts_with("https://") {
        format!("https://{}", url.trim())
    } else {
        url.trim().to_string()
    };
    let valid = validate_web_url(&normalized).map_err(|e| e.to_string())?;
    let entry = state
        .lock_web()?
        .get(session_id)
        .ok_or_else(|| "Session Web introuvable".to_string())?;
    let parsed = Url::parse(&valid).map_err(|e| e.to_string())?;
    let wv = app
        .get_webview(&entry.webview_label)
        .ok_or_else(|| "WebView enfant introuvable".to_string())?;
    wv.navigate(parsed).map_err(|e| e.to_string())?;
    state.lock_web()?.update_url(session_id, valid.clone());
    Ok(valid)
}

#[tauri::command]
pub async fn web_action(
    session_id: Uuid,
    action: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let entry = state
        .lock_web()?
        .get(session_id)
        .ok_or_else(|| "Session Web introuvable".to_string())?;

    if action == "open_external" {
        let valid = validate_web_url(&entry.current_url).map_err(|e| e.to_string())?;
        #[cfg(windows)]
        {
            std::process::Command::new("explorer.exe")
                .arg(&valid)
                .spawn()
                .map_err(|e| format!("Impossible d'ouvrir le navigateur : {e}"))?;
        }
        #[cfg(not(windows))]
        {
            std::process::Command::new("xdg-open")
                .arg(&valid)
                .spawn()
                .map_err(|e| format!("Impossible d'ouvrir le navigateur : {e}"))?;
        }
        return Ok(());
    }

    let wv = app
        .get_webview(&entry.webview_label)
        .ok_or_else(|| "WebView enfant introuvable".to_string())?;
    match action.as_str() {
        "back" => wv.eval("window.history.back();").map_err(|e| e.to_string()),
        "forward" => wv
            .eval("window.history.forward();")
            .map_err(|e| e.to_string()),
        "reload" => wv
            .eval("window.location.reload();")
            .map_err(|e| e.to_string()),
        _ => Err(format!("Action Web inconnue : {action}")),
    }
}

#[tauri::command]
pub async fn web_close(session_id: Uuid, app: AppHandle) -> Result<(), String> {
    close_web_session(&app, session_id);
    Ok(())
}

#[tauri::command]
pub fn web_get_snapshot(
    session_id: Uuid,
    state: State<'_, AppState>,
) -> Result<Option<WebSessionSnapshotDto>, String> {
    Ok(state.lock_web()?.get(session_id).map(|e| e.snapshot()))
}

#[tauri::command]
pub async fn web_set_visible_sessions(
    window_label: String,
    visible_session_ids: Vec<Uuid>,
    app: AppHandle,
) -> Result<(), String> {
    set_visible_web_sessions(&app, &window_label, &visible_session_ids);
    Ok(())
}
