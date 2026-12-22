use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

use crate::rdp_manager::destroy_all_rdp_sessions;
use crate::session_lock::{LockTrigger, shutdown_session_lock_watcher, trigger_vault_lock};
use crate::state::AppState;
use crate::web_manager::close_all_web_sessions;

const MENU_OPEN: &str = "tray_open";
const MENU_LOCK_ALL: &str = "tray_lock_all";
const MENU_QUIT: &str = "tray_quit";

pub fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    let open_item = MenuItem::with_id(app, MENU_OPEN, "Ouvrir Malvision", true, None::<&str>)?;
    let lock_item = MenuItem::with_id(
        app,
        MENU_LOCK_ALL,
        "Verrouiller Malvision",
        true,
        None::<&str>,
    )?;
    let quit_item = MenuItem::with_id(app, MENU_QUIT, "Quitter", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open_item, &lock_item, &quit_item])?;

    let mut builder = TrayIconBuilder::with_id("main-tray")
        .menu(&menu)
        .tooltip("Malvision 2.0")
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            MENU_OPEN => show_main_window(app),
            MENU_LOCK_ALL => lock_protected_vaults(app),
            MENU_QUIT => {
                let state = app.state::<AppState>();
                state.purge_clipboard_if_owned();
                state.disconnect_all_ssh_sessions();
                state.disconnect_all_file_sessions();
                state.cancel_all_net_tasks();
                shutdown_session_lock_watcher(&state);
                destroy_all_rdp_sessions(app);
                close_all_web_sessions(app);
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray.app_handle());
            }
        });

    if let Some(icon) = app.default_window_icon().cloned() {
        builder = builder.icon(icon);
    }

    builder.build(app)?;
    Ok(())
}

pub fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

#[allow(dead_code)]
pub(crate) fn lock_protected_vaults(app: &AppHandle) {
    trigger_vault_lock(app, LockTrigger::Manual);
}
