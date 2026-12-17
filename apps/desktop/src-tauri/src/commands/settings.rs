use tauri::State;

use crate::state::{AppState, UiSettings};

#[tauri::command]
pub fn get_ui_settings(state: State<'_, AppState>) -> Result<UiSettings, String> {
    Ok(state.lock_settings()?.clone())
}

#[tauri::command]
pub fn update_ui_settings(
    settings: UiSettings,
    state: State<'_, AppState>,
) -> Result<UiSettings, String> {
    let clamped = settings.clamped();
    state.save_settings(&clamped)?;
    let mut guard = state.lock_settings()?;
    *guard = clamped.clone();
    Ok(clamped)
}
