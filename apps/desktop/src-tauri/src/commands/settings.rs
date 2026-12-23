use tauri::window::Color;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::state::{AppState, UiSettings, UiThemeMode};

/// Native window background color aligned with `--bg-app` for each theme mode.
pub fn theme_window_bg_color(mode: UiThemeMode) -> Color {
    match mode {
        UiThemeMode::Light => Color(230, 236, 247, 255), // #E6ECF7
        UiThemeMode::Dark => Color(10, 15, 29, 255),     // #0A0F1D
    }
}

/// Synchronizes native window background across main and all detached windows.
pub fn sync_all_windows_background(app: &AppHandle, mode: UiThemeMode) {
    let color = theme_window_bg_color(mode);
    for win in app.webview_windows().values() {
        let _ = win.set_background_color(Some(color));
    }
}

#[tauri::command]
pub fn get_ui_settings(state: State<'_, AppState>) -> Result<UiSettings, String> {
    Ok(state.lock_settings()?.clone())
}

#[tauri::command]
pub fn update_ui_settings(
    settings: UiSettings,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<UiSettings, String> {
    let clamped = settings.clamped();
    state.save_settings(&clamped)?;
    let mut guard = state.lock_settings()?;
    *guard = clamped.clone();
    drop(guard);
    sync_all_windows_background(&app, clamped.theme_mode);
    state.net_notify.notify_one();
    state.settings_notify.notify_one();
    let _ = app.emit("settings:changed", &clamped);
    Ok(clamped)
}
