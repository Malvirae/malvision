#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

pub mod cli;
pub mod install_ops;
pub mod process_ops;
pub mod registry;
pub mod shortcuts;
pub mod uninstall_ops;

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use chrono::Utc;
use serde::{Deserialize, Serialize};
use tauri::window::Color;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::cli::{InstallerCliArgs, LaunchMode};
use crate::install_ops::{ProgressPayload, copy_uninstaller_binary, extract_payload_zip};
use crate::process_ops::{launch_non_elevated, stop_malvision_processes};
use crate::registry::{
    UninstallRegistryEntry, delete_uninstall_entry, read_existing_install, write_uninstall_entry,
};
use crate::shortcuts::{
    create_app_shortcuts, default_program_files_install_dir, has_windows_startup,
    remove_app_shortcuts, set_windows_startup,
};
use crate::uninstall_ops::{
    default_user_data_dir, remove_installed_files, schedule_temp_self_cleanup,
};

const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

struct InstallerState {
    cli: Mutex<InstallerCliArgs>,
}

#[derive(Debug, Clone, Serialize)]
pub struct InstallerContextDto {
    pub mode: String,
    pub version: String,
    pub is_upgrade: bool,
    pub existing_version: Option<String>,
    pub default_install_dir: String,
    pub user_data_dir: String,
    pub start_with_windows: bool,
    pub auto_start_update: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct InstallOptionsDto {
    pub install_dir: String,
    pub create_desktop_shortcut: bool,
    pub create_start_menu_shortcut: bool,
    pub start_with_windows: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ActionResultDto {
    pub install_dir: String,
    pub installed_bytes: u64,
}

fn emit_progress(app: &AppHandle, percent: u8, step_label: &str, step_index: usize) {
    let _ = app.emit(
        "installer:progress",
        ProgressPayload {
            percent,
            step_label: step_label.to_string(),
            step_index,
        },
    );
}

#[tauri::command]
fn get_installer_context(state: State<'_, InstallerState>) -> Result<InstallerContextDto, String> {
    let cli = state
        .cli
        .lock()
        .map_err(|_| "État installeur verrouillé".to_string())?
        .clone();
    let existing = read_existing_install();

    let (mode, default_install_dir, is_upgrade, existing_version, auto_start_update) =
        match cli.mode {
            LaunchMode::Update => {
                let dir = cli
                    .install_dir
                    .or_else(|| existing.as_ref().map(|e| e.install_location.clone()))
                    .unwrap_or_else(default_program_files_install_dir);
                (
                    "update",
                    dir,
                    true,
                    existing.and_then(|e| e.display_version),
                    true,
                )
            }
            LaunchMode::UninstallUi | LaunchMode::UninstallBootstrap => {
                let dir = cli
                    .target_dir
                    .or_else(|| existing.as_ref().map(|e| e.install_location.clone()))
                    .unwrap_or_else(default_program_files_install_dir);
                (
                    "uninstall",
                    dir,
                    false,
                    existing.and_then(|e| e.display_version),
                    false,
                )
            }
            LaunchMode::Install => {
                let dir = cli
                    .install_dir
                    .or_else(|| existing.as_ref().map(|e| e.install_location.clone()))
                    .unwrap_or_else(default_program_files_install_dir);
                let upgrade = existing.is_some();
                (
                    "install",
                    dir,
                    upgrade,
                    existing.and_then(|e| e.display_version),
                    false,
                )
            }
        };

    Ok(InstallerContextDto {
        mode: mode.to_string(),
        version: APP_VERSION.to_string(),
        is_upgrade,
        existing_version,
        default_install_dir: default_install_dir.to_string_lossy().into_owned(),
        user_data_dir: default_user_data_dir().to_string_lossy().into_owned(),
        start_with_windows: has_windows_startup(),
        auto_start_update,
    })
}

#[tauri::command]
async fn run_install(
    options: InstallOptionsDto,
    app: AppHandle,
    state: State<'_, InstallerState>,
) -> Result<ActionResultDto, String> {
    let cli = state
        .cli
        .lock()
        .map_err(|_| "État installeur verrouillé".to_string())?
        .clone();
    let payload_zip = cli
        .payload_path
        .ok_or_else(|| "Paramètre --payload manquant.".to_string())?;
    let install_dir = PathBuf::from(options.install_dir.trim());
    if install_dir.as_os_str().is_empty() {
        return Err("Veuillez choisir un dossier d'installation valide.".to_string());
    }
    let is_ota_update = cli.mode == LaunchMode::Update;
    let wait_pid = cli.wait_pid;
    let app_clone = app.clone();

    tokio::task::spawn_blocking(move || {
        emit_progress(
            &app_clone,
            12,
            "Arrêt des instances de Malvision en cours…",
            0,
        );
        stop_malvision_processes(&install_dir, wait_pid)?;

        emit_progress(
            &app_clone,
            45,
            "Extraction des fichiers de Malvision 2.0…",
            1,
        );
        let mut total_bytes = extract_payload_zip(&payload_zip, &install_dir)?;

        emit_progress(&app_clone, 68, "Installation du désinstalleur Windows…", 2);
        let self_exe = std::env::current_exe()
            .map_err(|e| format!("Impossible de localiser le binaire installeur : {e}"))?;
        total_bytes = total_bytes.saturating_add(copy_uninstaller_binary(&self_exe, &install_dir)?);

        emit_progress(&app_clone, 84, "Configuration des raccourcis…", 3);
        if !is_ota_update {
            create_app_shortcuts(
                &install_dir,
                options.create_start_menu_shortcut,
                options.create_desktop_shortcut,
            )?;
            let exe_path = install_dir.join("Malvision.exe");
            let _ = set_windows_startup(if options.start_with_windows {
                Some(&exe_path)
            } else {
                None
            });
        }

        emit_progress(&app_clone, 94, "Enregistrement dans Windows…", 4);
        let est_kib = (total_bytes / 1024).min(u32::MAX as u64) as u32;
        let date = Utc::now().format("%Y%m%d").to_string();
        let entry = UninstallRegistryEntry::build(&install_dir, APP_VERSION, est_kib, &date);
        write_uninstall_entry(&entry)?;

        emit_progress(&app_clone, 100, "Installation terminée !", 5);
        Ok(ActionResultDto {
            install_dir: install_dir.to_string_lossy().into_owned(),
            installed_bytes: total_bytes,
        })
    })
    .await
    .map_err(|e| format!("Tâche d'installation interrompue : {e}"))?
}

pub fn execute_uninstall_steps(target_dir: &Path, remove_user_data: bool) -> Result<(), String> {
    stop_malvision_processes(target_dir, None)?;
    remove_app_shortcuts();
    let _ = set_windows_startup(None);
    delete_uninstall_entry()?;
    remove_installed_files(target_dir, Some(&default_user_data_dir()), remove_user_data)?;
    Ok(())
}

#[tauri::command]
async fn run_uninstall(
    target_dir: String,
    remove_user_data: bool,
    app: AppHandle,
) -> Result<(), String> {
    let dir = PathBuf::from(target_dir.trim());
    if dir.as_os_str().is_empty() {
        return Err("Dossier cible de désinstallation invalide.".to_string());
    }
    let app_clone = app.clone();
    tokio::task::spawn_blocking(move || {
        emit_progress(&app_clone, 18, "Fermeture de Malvision…", 0);
        stop_malvision_processes(&dir, None)?;

        emit_progress(&app_clone, 42, "Suppression des raccourcis…", 1);
        remove_app_shortcuts();
        let _ = set_windows_startup(None);

        emit_progress(&app_clone, 66, "Nettoyage du registre Windows…", 2);
        delete_uninstall_entry()?;

        emit_progress(&app_clone, 88, "Suppression des fichiers…", 3);
        remove_installed_files(&dir, Some(&default_user_data_dir()), remove_user_data)?;

        emit_progress(&app_clone, 100, "Désinstallation terminée.", 4);
        Ok(())
    })
    .await
    .map_err(|e| format!("Tâche de désinstallation interrompue : {e}"))?
}

#[tauri::command]
fn launch_malvision_and_exit(install_dir: String, app: AppHandle) -> Result<(), String> {
    let exe = PathBuf::from(install_dir.trim()).join("Malvision.exe");
    launch_non_elevated(&exe)?;
    app.exit(0);
    Ok(())
}

#[tauri::command]
fn finish_uninstall_and_exit(app: AppHandle) {
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        schedule_temp_self_cleanup(dir);
    }
    app.exit(0);
}

#[cfg(windows)]
fn apply_dark_dwm_frame(window: &tauri::WebviewWindow) {
    use std::ffi::c_void;
    use std::mem::size_of;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Dwm::{
        DWM_WINDOW_CORNER_PREFERENCE, DWMWA_BORDER_COLOR, DWMWA_CAPTION_COLOR,
        DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
        DwmSetWindowAttribute,
    };

    let Ok(raw_hwnd) = window.hwnd() else {
        return;
    };
    let hwnd = HWND(raw_hwnd.0);
    let dark_mode: i32 = 1;
    let corner_pref: DWM_WINDOW_CORNER_PREFERENCE = DWMWCP_ROUND;
    let border_color: u32 = 0x0038_241E; // #1E2438 in COLORREF BGR
    let caption_color: u32 = 0x000D_0705; // #05070D in COLORREF BGR

    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&dark_mode as *const i32).cast::<c_void>(),
            size_of::<i32>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            (&corner_pref as *const DWM_WINDOW_CORNER_PREFERENCE).cast::<c_void>(),
            size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR,
            (&border_color as *const u32).cast::<c_void>(),
            size_of::<u32>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_CAPTION_COLOR,
            (&caption_color as *const u32).cast::<c_void>(),
            size_of::<u32>() as u32,
        );
    }
}

pub fn run(cli: InstallerCliArgs) {
    let builder = tauri::Builder::default()
        .manage(InstallerState {
            cli: Mutex::new(cli),
        })
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.set_background_color(Some(Color(5, 7, 13, 255)));
                #[cfg(windows)]
                apply_dark_dwm_frame(&win);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_installer_context,
            run_install,
            run_uninstall,
            launch_malvision_and_exit,
            finish_uninstall_and_exit,
        ]);

    #[allow(clippy::expect_used)]
    let context = tauri::generate_context!();

    if let Err(err) = builder.run(context) {
        eprintln!("Fatal installer UI error: {err}");
        std::process::exit(1);
    }
}
