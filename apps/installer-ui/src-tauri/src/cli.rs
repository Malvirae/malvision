use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaunchMode {
    Install,
    Update,
    UninstallBootstrap,
    UninstallUi,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallerCliArgs {
    pub mode: LaunchMode,
    pub payload_path: Option<PathBuf>,
    pub install_dir: Option<PathBuf>,
    pub target_dir: Option<PathBuf>,
    pub wait_pid: Option<u32>,
    pub quiet: bool,
}

pub fn parse_args_from<I, S>(args: I, exe_name: Option<&str>) -> InstallerCliArgs
where
    I: IntoIterator<Item = S>,
    S: Into<String>,
{
    let items: Vec<String> = args.into_iter().map(Into::into).collect();
    let mut payload_path = None;
    let mut install_dir = None;
    let mut target_dir = None;
    let mut wait_pid = None;
    let mut flag_update = false;
    let mut flag_uninstall = false;
    let mut flag_uninstall_ui = false;
    let mut quiet = false;

    let mut i = 0;
    while i < items.len() {
        match items[i].as_str() {
            "--payload" => {
                if let Some(val) = items.get(i + 1) {
                    payload_path = Some(PathBuf::from(val));
                    i += 1;
                }
            }
            "--install-dir" => {
                if let Some(val) = items.get(i + 1) {
                    install_dir = Some(PathBuf::from(val));
                    i += 1;
                }
            }
            "--target-dir" => {
                if let Some(val) = items.get(i + 1) {
                    target_dir = Some(PathBuf::from(val));
                    i += 1;
                }
            }
            "--wait-pid" => {
                if let Some(val) = items.get(i + 1) {
                    wait_pid = val.parse::<u32>().ok();
                    i += 1;
                }
            }
            "--update" => flag_update = true,
            "--uninstall" => flag_uninstall = true,
            "--uninstall-ui" => flag_uninstall_ui = true,
            "--quiet" | "/S" | "/quiet" => quiet = true,
            _ => {}
        }
        i += 1;
    }

    let is_uninstall_exe = exe_name
        .map(|n| n.eq_ignore_ascii_case("uninstall.exe"))
        .unwrap_or(false);

    let mode = if flag_uninstall_ui {
        LaunchMode::UninstallUi
    } else if flag_uninstall || (payload_path.is_none() && is_uninstall_exe) {
        LaunchMode::UninstallBootstrap
    } else if flag_update {
        LaunchMode::Update
    } else {
        LaunchMode::Install
    };

    InstallerCliArgs {
        mode,
        payload_path,
        install_dir,
        target_dir,
        wait_pid,
        quiet,
    }
}

pub fn parse_args() -> InstallerCliArgs {
    let exe_name = std::env::current_exe()
        .ok()
        .and_then(|p| p.file_name().map(|f| f.to_string_lossy().into_owned()));
    parse_args_from(std::env::args().skip(1), exe_name.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_install_update_and_uninstall_modes() {
        let install = parse_args_from(
            ["--payload", "C:\\temp\\payload.zip"],
            Some("malvision-installer-ui.exe"),
        );
        assert_eq!(install.mode, LaunchMode::Install);
        assert_eq!(
            install.payload_path,
            Some(PathBuf::from("C:\\temp\\payload.zip"))
        );

        let update = parse_args_from(
            [
                "--payload",
                "payload.zip",
                "--update",
                "--install-dir",
                "C:\\Program Files\\Malvision",
                "--wait-pid",
                "4242",
            ],
            Some("malvision-installer-ui.exe"),
        );
        assert_eq!(update.mode, LaunchMode::Update);
        assert_eq!(
            update.install_dir,
            Some(PathBuf::from("C:\\Program Files\\Malvision"))
        );
        assert_eq!(update.wait_pid, Some(4242));

        let uninst_auto = parse_args_from(Vec::<String>::new(), Some("Uninstall.exe"));
        assert_eq!(uninst_auto.mode, LaunchMode::UninstallBootstrap);

        let uninst_ui = parse_args_from(
            [
                "--uninstall-ui",
                "--target-dir",
                "C:\\Program Files\\Malvision",
                "--quiet",
            ],
            Some("Uninstall.exe"),
        );
        assert_eq!(uninst_ui.mode, LaunchMode::UninstallUi);
        assert!(uninst_ui.quiet);
    }
}
