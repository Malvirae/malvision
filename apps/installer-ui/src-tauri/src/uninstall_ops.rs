use std::fs;
use std::path::{Path, PathBuf};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
use windows::Win32::Foundation::CloseHandle;
#[cfg(windows)]
use windows::Win32::Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation};
#[cfg(windows)]
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
#[cfg(windows)]
use windows::Win32::UI::Shell::ShellExecuteW;
#[cfg(windows)]
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
#[cfg(windows)]
use windows_core::{PCWSTR, w};

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[cfg(windows)]
fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn default_user_data_dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Users\Default\AppData\Local"))
        .join("MalvisionV2")
}

#[cfg(windows)]
pub fn is_process_elevated() -> bool {
    let mut token = windows::Win32::Foundation::HANDLE::default();
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) }.is_err() {
        return false;
    }
    let mut elevation = TOKEN_ELEVATION::default();
    let mut ret_len: u32 = 0;
    let ok = unsafe {
        GetTokenInformation(
            token,
            TokenElevation,
            Some((&mut elevation as *mut TOKEN_ELEVATION).cast()),
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut ret_len,
        )
    }
    .is_ok();
    let _ = unsafe { CloseHandle(token) };
    ok && elevation.TokenIsElevated != 0
}

#[cfg(not(windows))]
pub fn is_process_elevated() -> bool {
    false
}

pub fn relaunch_from_temp_for_uninstall(target_dir: &Path, quiet: bool) -> Result<(), String> {
    let current_exe =
        std::env::current_exe().map_err(|e| format!("Chemin Uninstall.exe introuvable : {e}"))?;
    let exe_dir = current_exe
        .parent()
        .ok_or_else(|| "Dossier parent Uninstall.exe introuvable".to_string())?;

    let temp_dir = std::env::temp_dir().join(format!("MalvisionUninstall-{}", std::process::id()));
    fs::create_dir_all(&temp_dir)
        .map_err(|e| format!("Impossible de créer '{}' : {e}", temp_dir.display()))?;

    let temp_exe = temp_dir.join("Uninstall.exe");
    fs::copy(&current_exe, &temp_exe)
        .map_err(|e| format!("Impossible de copier Uninstall.exe dans TEMP : {e}"))?;

    let wv2_src = exe_dir.join("WebView2Loader.dll");
    if wv2_src.exists() {
        let _ = fs::copy(&wv2_src, temp_dir.join("WebView2Loader.dll"));
    }

    let mut params = format!(
        "--uninstall-ui --target-dir \"{}\"",
        target_dir.to_string_lossy().trim_end_matches('\\')
    );
    if quiet {
        params.push_str(" --quiet");
    }

    #[cfg(windows)]
    {
        if is_process_elevated() {
            let mut cmd = std::process::Command::new(&temp_exe);
            cmd.arg("--uninstall-ui")
                .arg("--target-dir")
                .arg(target_dir);
            if quiet {
                cmd.arg("--quiet");
            }
            cmd.spawn()
                .map_err(|e| format!("Impossible de relancer le désinstalleur : {e}"))?;
        } else {
            let exe_w = to_wide_null(&temp_exe.to_string_lossy());
            let params_w = to_wide_null(&params);
            let dir_w = to_wide_null(&temp_dir.to_string_lossy());
            let hinst = unsafe {
                ShellExecuteW(
                    None,
                    w!("runas"),
                    PCWSTR(exe_w.as_ptr()),
                    PCWSTR(params_w.as_ptr()),
                    PCWSTR(dir_w.as_ptr()),
                    SW_SHOWNORMAL,
                )
            };
            if (hinst.0 as isize) <= 32 {
                return Err(format!(
                    "Élévation administrateur annulée ou échouée (code {}).",
                    hinst.0 as isize
                ));
            }
        }
    }

    #[cfg(not(windows))]
    {
        let _ = params;
    }

    Ok(())
}

pub fn remove_installed_files(
    target_dir: &Path,
    user_data_dir: Option<&Path>,
    remove_user_data: bool,
) -> Result<(), String> {
    if target_dir.exists() {
        let mut last_err = String::new();
        let mut removed = false;
        for _ in 0..8 {
            match fs::remove_dir_all(target_dir) {
                Ok(()) => {
                    removed = true;
                    break;
                }
                Err(err) => {
                    last_err = err.to_string();
                    std::thread::sleep(std::time::Duration::from_millis(250));
                }
            }
        }
        if !removed && target_dir.exists() {
            return Err(format!(
                "Impossible de supprimer '{}' : {last_err}",
                target_dir.display()
            ));
        }
    }

    if remove_user_data
        && let Some(data_dir) = user_data_dir
        && data_dir.exists()
    {
        let _ = fs::remove_dir_all(data_dir);
    }

    Ok(())
}

#[cfg(windows)]
pub fn schedule_temp_self_cleanup(exe_dir: &Path) {
    let dir_name = exe_dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    if !dir_name.starts_with("MalvisionUninstall-") {
        return;
    }
    let script = format!(
        "ping 127.0.0.1 -n 3 >NUL & rd /S /Q \"{}\"",
        exe_dir.to_string_lossy()
    );
    let _ = std::process::Command::new("cmd.exe")
        .args(["/C", &script])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn();
}

#[cfg(not(windows))]
pub fn schedule_temp_self_cleanup(_exe_dir: &Path) {}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn uninstall_preserves_user_data_by_default_and_removes_when_requested() {
        let root = tempdir().expect("tempdir");
        let target = root.path().join("app");
        let data = root.path().join("userdata");
        fs::create_dir_all(&target).expect("mkdir target");
        fs::create_dir_all(&data).expect("mkdir data");
        fs::write(target.join("Malvision.exe"), b"MZ").expect("exe");
        fs::write(data.join("vaults.json"), b"{}").expect("vaults");

        remove_installed_files(&target, Some(&data), false).expect("uninstall keep data");
        assert!(!target.exists());
        assert!(data.exists());
        assert!(data.join("vaults.json").exists());

        fs::create_dir_all(&target).expect("recreate target");
        remove_installed_files(&target, Some(&data), true).expect("uninstall wipe data");
        assert!(!target.exists());
        assert!(!data.exists());
    }
}
