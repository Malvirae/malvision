use tauri::{AppHandle, Emitter, State};

use crate::state::{AppState, UiSettings};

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
    state.net_notify.notify_one();
    state.settings_notify.notify_one();
    let _ = app.emit("settings:changed", &clamped);
    Ok(clamped)
}
