#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

mod commands;
mod dto;
mod dto_requests;
mod file_manager;
mod focus;
mod net_monitor;
mod paths;
mod rdp_manager;
mod session_lock;
mod sessions;
mod ssh_manager;
mod state;
mod tray;
mod updater;
mod updater_install;
mod updater_verify;
mod web_manager;

use std::sync::atomic::Ordering;
use std::time::Duration;

use tauri::{Emitter, Manager, WindowEvent};

use crate::rdp_manager::{destroy_all_rdp_sessions, destroy_rdp_session};
use crate::state::AppState;
use crate::tray::{setup_tray, show_main_window};
use crate::web_manager::{close_all_web_sessions, close_web_session};

pub fn run() {
    let app_state = match AppState::bootstrap() {
        Ok(state) => state,
        Err(err) => {
            eprintln!("Fatal startup error in Malvision 2.0: {err}");
            std::process::exit(1);
        }
    };

    let (start_minimized, initial_theme_mode) = app_state
        .settings
        .lock()
        .map(|s| (s.start_minimized, s.theme_mode))
        .unwrap_or((false, crate::state::UiThemeMode::Dark));

    let builder = tauri::Builder::default()
        // Désactive `RegisterRawInputDevices` de `tao` qui déclenche `WM_INPUT` +
        // `RDW_INTERNALPAINT` sur le thread UI à chaque paquet souris (500-1000 Hz)
        // et entre en conflit avec `MsTscAx`.
        .device_event_filter(tauri::DeviceEventFilter::Always)
        .manage(app_state)
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_main_window(app);
        }))
        .setup(move |app| {
            setup_tray(app.handle())?;
            commands::settings::sync_all_windows_background(app.handle(), initial_theme_mode);

            #[cfg(windows)]
            if let Some(win) = app.get_window("main")
                && let Ok(raw_hwnd) = win.hwnd()
            {
                malvision_protocols::rdp::install_parent_cursor_guard_raw(raw_hwnd.0 as isize);
            }

            if start_minimized && let Some(win) = app.get_window("main") {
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

            net_monitor::spawn_net_monitor_loop(app.handle().clone());
            session_lock::spawn_session_security_watchers(app.handle().clone());

            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let label = window.label().to_string();
                let app = window.app_handle();
                let state = window.state::<AppState>();

                if label.starts_with("detached-") {
                    let removed_and_list = state.lock_sessions().ok().map(|mut reg| {
                        let removed = reg.close_by_window_label(&label);
                        let list = reg.list_sessions();
                        (removed, list)
                    });
                    if let Some((removed, all_sessions)) = removed_and_list {
                        for s in &removed {
                            state.disconnect_ssh_session(s.session_id);
                            state.disconnect_file_session(s.session_id);
                            destroy_rdp_session(app, s.session_id);
                            close_web_session(app, s.session_id);
                        }
                        if !removed.is_empty() {
                            let _ = app.emit("sessions:changed", all_sessions);
                        }
                    }
                    return;
                }

                let (hide_to_tray, lock_on_min, confirm_exit) = state
                    .lock_settings()
                    .map(|s| {
                        (
                            s.close_to_tray,
                            s.lock_on_tray_minimize,
                            s.confirm_exit_active_sessions,
                        )
                    })
                    .unwrap_or((false, false, true));

                if hide_to_tray {
                    api.prevent_close();
                    let _ = window.hide();
                    if lock_on_min {
                        session_lock::trigger_vault_lock(
                            app,
                            session_lock::LockTrigger::TrayMinimize,
                        );
                    }
                    return;
                }

                if confirm_exit && !state.quitting_confirmed.load(Ordering::SeqCst) {
                    let active_count = state
                        .lock_sessions()
                        .map(|reg| reg.active_session_count())
                        .unwrap_or(0);
                    if active_count > 0 {
                        api.prevent_close();
                        let _ = app.emit_to("main", "app:confirm-exit", active_count);
                        return;
                    }
                }

                state.purge_clipboard_if_owned();
                state.disconnect_all_ssh_sessions();
                state.disconnect_all_file_sessions();
                state.cancel_all_net_tasks();
                session_lock::shutdown_session_lock_watcher(&state);
                destroy_all_rdp_sessions(app);
                close_all_web_sessions(app);
                app.exit(0);
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::vaults::get_bootstrap_state,
            commands::vaults::set_onboarding_completed,
            commands::vaults::create_vault,
            commands::vaults::open_existing_vault,
            commands::vaults::unlock_vault,
            commands::vaults::unlock_unprotected_vaults,
            commands::vaults::dismiss_app_lock,
            commands::vaults::lock_vault,
            commands::vaults::lock_all_vaults,
            commands::vaults::remove_vault,
            commands::vault_security::change_vault_security,
            commands::vault_security::set_vault_remember_on_pc,
            commands::vault_security::set_vault_lock_on_pc_lock,
            commands::vault_security::set_vault_admin_guard,
            commands::vaults::import_v1_database,
            commands::vault_backup::restore_vault_backup,
            commands::vault_backup::open_backup_folder,
            commands::vaults::refresh_vaults,
            commands::workspace::get_workspace,
            commands::workspace::create_folder,
            commands::workspace::update_folder,
            commands::workspace::move_folder,
            commands::workspace::delete_folder,
            commands::folder_sort::sort_folder_recursive,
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
            commands::settings::get_ui_settings,
            commands::settings::update_ui_settings,
            commands::sessions::open_session,
            commands::sessions::list_sessions,
            commands::sessions::close_session,
            commands::sessions::duplicate_session,
            commands::sessions::reconnect_session,
            commands::sessions::detach_session_to_window,
            commands::sessions::reattach_session_to_main,
            commands::sessions::confirm_quit_app,
            commands::ssh::ssh_connect,
            commands::ssh::ssh_send_input,
            commands::ssh::ssh_resize,
            commands::ssh::ssh_respond_host_key,
            commands::ssh::ssh_disconnect,
            commands::ssh::ssh_get_tunnels,
            commands::files::files_connect,
            commands::files::files_get_snapshot,
            commands::files::files_respond_host_key,
            commands::files::files_disconnect,
            commands::files::files_get_logs,
            commands::files::files_list_local_drives,
            commands::files::files_list_local,
            commands::files::files_local_mkdir,
            commands::files::files_local_rename,
            commands::files::files_local_delete,
            commands::files::files_list_remote,
            commands::files::files_remote_mkdir,
            commands::files::files_remote_rename,
            commands::files::files_remote_delete,
            commands::files_transfer::files_upload,
            commands::files_transfer::files_download,
            commands::files_transfer::files_cancel_transfer,
            commands::files_edit::files_read_remote_text,
            commands::files_edit::files_write_remote_text,
            commands::files_edit::files_open_external_editor,
            commands::rdp::rdp_connect,
            commands::rdp::rdp_sync_bounds,
            commands::rdp::rdp_send_action,
            commands::rdp::rdp_disconnect,
            commands::rdp::rdp_get_snapshot,
            commands::rdp::rdp_set_visible_sessions,
            commands::rdp_native::rdp_launch_native_mstsc,
            focus::focus_main_webview,
            commands::web::web_open,
            commands::web::web_sync_bounds,
            commands::web::web_navigate,
            commands::web::web_action,
            commands::web::web_close,
            commands::web::web_get_snapshot,
            commands::web::web_set_visible_sessions,
            commands::external::detect_external_apps,
            commands::external::external_launch_connection,
            commands::net::net_get_probe_statuses,
            commands::net::net_probe_all_now,
            commands::net::net_probe_connection,
            commands::net::net_diag_dns,
            commands::net::net_diag_ports,
            commands::net::net_diag_ping_start,
            commands::net::net_diag_traceroute_start,
            commands::net::net_diag_cancel,
            commands::net::net_wol_wake_and_wait,
            commands::net::net_wol_cancel_wait,
            commands::app_info::app_get_info,
            commands::app_info::app_open_data_dir,
            commands::app_info::app_open_external_url,
            commands::app_info::app_check_updates,
            commands::app_info::app_download_and_install_update,
            commands::app_info::app_export_diagnostics,
            commands::data_transfer::export_vault_backup,
            commands::data_transfer::export_connections_json,
            commands::data_transfer::import_connections_json,
        ]);

    #[allow(clippy::expect_used)]
    let context = tauri::generate_context!();

    if let Err(err) = builder.run(context) {
        eprintln!("Failed to run Malvision desktop runtime: {err}");
        std::process::exit(1);
    }
}
