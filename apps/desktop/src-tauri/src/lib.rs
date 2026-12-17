#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

mod commands;
mod dto;
mod dto_requests;
mod state;
mod tray;

use std::time::Duration;

use tauri::{Emitter, Manager, WindowEvent};

use crate::state::AppState;
use crate::tray::{lock_protected_vaults, setup_tray, show_main_window};

pub fn run() {
    let app_state = match AppState::bootstrap() {
        Ok(state) => state,
        Err(err) => {
            eprintln!("Fatal startup error in Malvision 2.0: {err}");
            std::process::exit(1);
        }
    };

    let start_minimized = app_state
        .settings
        .lock()
        .map(|s| s.start_minimized)
        .unwrap_or(false);

    let builder = tauri::Builder::default()
        .manage(app_state)
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_main_window(app);
        }))
        .setup(move |app| {
            setup_tray(app.handle())?;

            if start_minimized && let Some(win) = app.get_webview_window("main") {
                let _ = win.hide();
            }

            let poll_handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let mut interval = tokio::time::interval(Duration::from_secs(5));
                loop {
                    interval.tick().await;
                    let state = poll_handle.state::<AppState>();
                    let changed_ids = {
                        if let Ok(mut mgr) = state.lock_manager() {
                            mgr.poll_shared_vaults_for_changes().unwrap_or_default()
                        } else {
                            Vec::new()
                        }
                    };
                    if !changed_ids.is_empty() {
                        let _ = poll_handle.emit("vaults:external-change", changed_ids);
                    }
                }
            });

            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let state = window.state::<AppState>();
                let (hide_to_tray, lock_on_min) = state
                    .lock_settings()
                    .map(|s| (s.close_to_tray, s.lock_on_tray_minimize))
                    .unwrap_or((false, false));
                if hide_to_tray {
                    api.prevent_close();
                    let _ = window.hide();
                    if lock_on_min {
                        lock_protected_vaults(window.app_handle());
                    }
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::vaults::get_bootstrap_state,
            commands::vaults::set_onboarding_completed,
            commands::vaults::create_vault,
            commands::vaults::open_existing_vault,
            commands::vaults::unlock_vault,
            commands::vaults::lock_vault,
            commands::vaults::lock_all_vaults,
            commands::vaults::remove_vault,
            commands::vaults::change_vault_security,
            commands::vaults::import_v1_database,
            commands::vaults::refresh_vaults,
            commands::workspace::get_workspace,
            commands::workspace::create_folder,
            commands::workspace::update_folder,
            commands::workspace::move_folder,
            commands::workspace::delete_folder,
            commands::workspace::create_connection,
            commands::workspace::update_connection,
            commands::workspace::move_connection,
            commands::workspace::duplicate_connection,
            commands::workspace::move_connection_to_vault,
            commands::workspace::duplicate_connection_to_vault,
            commands::workspace::delete_connection,
            commands::workspace::upsert_personal_override,
            commands::workspace::record_connection_launch,
            commands::secrets_and_tools::create_credential,
            commands::secrets_and_tools::update_credential,
            commands::secrets_and_tools::delete_credential,
            commands::secrets_and_tools::upsert_tag,
            commands::secrets_and_tools::delete_tag,
            commands::secrets_and_tools::create_snippet,
            commands::secrets_and_tools::update_snippet,
            commands::secrets_and_tools::delete_snippet,
            commands::secrets_and_tools::copy_secret_to_clipboard,
            commands::secrets_and_tools::send_wake_on_lan,
            commands::settings::get_ui_settings,
            commands::settings::update_ui_settings,
        ]);

    #[allow(clippy::expect_used)]
    let context = tauri::generate_context!();

    if let Err(err) = builder.run(context) {
        eprintln!("Failed to run Malvision desktop runtime: {err}");
        std::process::exit(1);
    }
}
