#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use malvision_installer_ui_lib::cli::{LaunchMode, parse_args};
use malvision_installer_ui_lib::execute_uninstall_steps;
use malvision_installer_ui_lib::registry::read_existing_install;
use malvision_installer_ui_lib::shortcuts::default_program_files_install_dir;
use malvision_installer_ui_lib::uninstall_ops::{
    relaunch_from_temp_for_uninstall, schedule_temp_self_cleanup,
};

fn main() {
    let cli = parse_args();

    match cli.mode {
        LaunchMode::UninstallBootstrap => {
            let target_dir = cli
                .target_dir
                .or_else(|| read_existing_install().map(|e| e.install_location))
                .or_else(|| {
                    std::env::current_exe()
                        .ok()
                        .and_then(|p| p.parent().map(std::path::Path::to_path_buf))
                })
                .unwrap_or_else(default_program_files_install_dir);

            if let Err(err) = relaunch_from_temp_for_uninstall(&target_dir, cli.quiet) {
                eprintln!("Uninstall bootstrap failed: {err}");
                std::process::exit(1);
            }
        }
        LaunchMode::UninstallUi if cli.quiet => {
            let target_dir = cli
                .target_dir
                .or_else(|| read_existing_install().map(|e| e.install_location))
                .unwrap_or_else(default_program_files_install_dir);
            let exit_code = i32::from(execute_uninstall_steps(&target_dir, false).is_err());
            if let Ok(exe) = std::env::current_exe()
                && let Some(dir) = exe.parent()
            {
                schedule_temp_self_cleanup(dir);
            }
            std::process::exit(exit_code);
        }
        _ => {
            malvision_installer_ui_lib::run(cli);
        }
    }
}
