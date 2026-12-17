use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager};

use crate::state::AppState;

const MENU_OPEN: &str = "tray_open";
const MENU_LOCK_ALL: &str = "tray_lock_all";
const MENU_QUIT: &str = "tray_quit";

pub fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    let open_item = MenuItem::with_id(app, MENU_OPEN, "Ouvrir Malvision", true, None::<&str>)?;
    let lock_item = MenuItem::with_id(
        app,
        MENU_LOCK_ALL,
        "Verrouiller les coffres",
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
            MENU_QUIT => app.exit(0),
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
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn lock_protected_vaults(app: &AppHandle) {
    let state = app.state::<AppState>();
    if let Ok(mut mgr) = state.lock_manager() {
        let ids: Vec<_> = mgr
            .registry()
            .vaults()
            .iter()
            .filter(|v| {
                v.protection == malvision_core::VaultProtection::MasterPassword || !v.is_read_only
            })
            .filter(|v| v.protection == malvision_core::VaultProtection::MasterPassword)
            .map(|v| v.id)
            .collect();
        for id in ids {
            let _ = mgr.lock_vault(id);
        }
        let _ = app.emit("vaults:locked", ());
    }
}
