use std::fs;
use std::path::{Path, PathBuf};

#[cfg(windows)]
use windows::Win32::Foundation::RPC_E_CHANGED_MODE;
#[cfg(windows)]
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    CoTaskMemFree, CoUninitialize, IPersistFile,
};
#[cfg(windows)]
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_SZ, RegCloseKey, RegDeleteValueW,
    RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
};
#[cfg(windows)]
use windows::Win32::UI::Shell::{
    FOLDERID_CommonPrograms, FOLDERID_Desktop, FOLDERID_ProgramFiles, IShellLinkW, KF_FLAG_DEFAULT,
    SHGetKnownFolderPath, ShellLink,
};
#[cfg(windows)]
use windows_core::{Interface, PCWSTR};

const RUN_SUBKEY: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run";
const RUN_VALUE_NAME: &str = "Malvision";

#[cfg(windows)]
fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(windows)]
fn known_folder(folder_id: &windows_core::GUID) -> Option<PathBuf> {
    let raw = unsafe { SHGetKnownFolderPath(folder_id, KF_FLAG_DEFAULT, None) }.ok()?;
    let path_str = unsafe { raw.to_string() }.ok();
    unsafe { CoTaskMemFree(Some(raw.0.cast())) };
    path_str.map(PathBuf::from)
}

pub fn default_program_files_install_dir() -> PathBuf {
    #[cfg(windows)]
    {
        if let Some(pf) = known_folder(&FOLDERID_ProgramFiles) {
            return pf.join("Malvision");
        }
    }
    std::env::var_os("ProgramFiles")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Program Files"))
        .join("Malvision")
}

pub fn start_menu_shortcut_path() -> Result<PathBuf, String> {
    #[cfg(windows)]
    {
        if let Some(dir) = known_folder(&FOLDERID_CommonPrograms) {
            return Ok(dir.join("Malvision").join("Malvision.lnk"));
        }
    }
    let pd = std::env::var_os("PROGRAMDATA")
        .map(PathBuf::from)
        .ok_or_else(|| "Variable PROGRAMDATA introuvable".to_string())?;
    Ok(pd
        .join(r"Microsoft\Windows\Start Menu\Programs\Malvision")
        .join("Malvision.lnk"))
}

pub fn desktop_shortcut_path() -> Result<PathBuf, String> {
    #[cfg(windows)]
    {
        if let Some(dir) = known_folder(&FOLDERID_Desktop) {
            return Ok(dir.join("Malvision.lnk"));
        }
    }
    let profile = std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .ok_or_else(|| "Variable USERPROFILE introuvable".to_string())?;
    Ok(profile.join("Desktop").join("Malvision.lnk"))
}

#[cfg(windows)]
pub fn create_shortcut(
    lnk_path: &Path,
    target_exe: &Path,
    working_dir: &Path,
    description: &str,
    icon_path: &Path,
) -> Result<(), String> {
    if let Some(parent) = lnk_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Impossible de créer le dossier du raccourci : {e}"))?;
    }

    let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    let need_uninit = hr.is_ok();
    if hr.is_err() && hr != RPC_E_CHANGED_MODE {
        return Err(format!("CoInitializeEx échoué (0x{:08X})", hr.0 as u32));
    }

    let res = (|| {
        let shell_link: IShellLinkW =
            unsafe { CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER) }
                .map_err(|e| format!("CoCreateInstance(ShellLink) échoué : {e}"))?;

        let target_w = to_wide_null(&target_exe.to_string_lossy());
        let work_w = to_wide_null(&working_dir.to_string_lossy());
        let desc_w = to_wide_null(description);
        let icon_w = to_wide_null(&icon_path.to_string_lossy());
        let lnk_w = to_wide_null(&lnk_path.to_string_lossy());

        unsafe {
            shell_link
                .SetPath(PCWSTR(target_w.as_ptr()))
                .map_err(|e| format!("SetPath échoué : {e}"))?;
            shell_link
                .SetWorkingDirectory(PCWSTR(work_w.as_ptr()))
                .map_err(|e| format!("SetWorkingDirectory échoué : {e}"))?;
            shell_link
                .SetDescription(PCWSTR(desc_w.as_ptr()))
                .map_err(|e| format!("SetDescription échoué : {e}"))?;
            shell_link
                .SetIconLocation(PCWSTR(icon_w.as_ptr()), 0)
                .map_err(|e| format!("SetIconLocation échoué : {e}"))?;

            let persist: IPersistFile = shell_link
                .cast()
                .map_err(|e| format!("Cast IPersistFile échoué : {e}"))?;
            persist
                .Save(PCWSTR(lnk_w.as_ptr()), true)
                .map_err(|e| format!("IPersistFile::Save échoué : {e}"))?;
        }
        Ok(())
    })();

    if need_uninit {
        unsafe { CoUninitialize() };
    }
    res
}

#[cfg(not(windows))]
pub fn create_shortcut(
    _lnk_path: &Path,
    _target_exe: &Path,
    _working_dir: &Path,
    _description: &str,
    _icon_path: &Path,
) -> Result<(), String> {
    Ok(())
}

pub fn create_app_shortcuts(
    install_dir: &Path,
    create_start_menu: bool,
    create_desktop: bool,
) -> Result<(), String> {
    let exe_path = install_dir.join("Malvision.exe");
    let desc = "Malvision — Gestionnaire de connexions Zero-Trust";

    if create_start_menu {
        let lnk = start_menu_shortcut_path()?;
        create_shortcut(&lnk, &exe_path, install_dir, desc, &exe_path)?;
    }

    if create_desktop {
        let lnk = desktop_shortcut_path()?;
        create_shortcut(&lnk, &exe_path, install_dir, desc, &exe_path)?;
    }

    Ok(())
}

pub fn remove_app_shortcuts() {
    if let Ok(sm_lnk) = start_menu_shortcut_path() {
        let _ = fs::remove_file(&sm_lnk);
        if let Some(parent) = sm_lnk.parent() {
            let _ = fs::remove_dir(parent);
        }
    }
    if let Ok(desk_lnk) = desktop_shortcut_path() {
        let _ = fs::remove_file(&desk_lnk);
    }
}

#[cfg(windows)]
pub fn set_windows_startup(exe_path: Option<&Path>) -> Result<(), String> {
    let subkey_w = to_wide_null(RUN_SUBKEY);
    let val_name_w = to_wide_null(RUN_VALUE_NAME);
    let mut hkey = HKEY::default();
    let status = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey_w.as_ptr()),
            Some(0),
            KEY_WRITE,
            &mut hkey,
        )
    };
    if status.is_err() {
        return Err("Impossible d'ouvrir la clé de démarrage HKCU\\...\\Run".to_string());
    }

    let res = match exe_path {
        Some(path) => {
            let cmd = format!("\"{}\"", path.display());
            let cmd_w = to_wide_null(&cmd);
            let bytes: &[u8] =
                unsafe { std::slice::from_raw_parts(cmd_w.as_ptr().cast::<u8>(), cmd_w.len() * 2) };
            let st = unsafe {
                RegSetValueExW(hkey, PCWSTR(val_name_w.as_ptr()), None, REG_SZ, Some(bytes))
            };
            if st.is_err() {
                Err("Impossible d'enregistrer le démarrage automatique Windows".to_string())
            } else {
                Ok(())
            }
        }
        None => {
            let st = unsafe { RegDeleteValueW(hkey, PCWSTR(val_name_w.as_ptr())) };
            if st.is_err() && st.0 != 2 {
                Err("Impossible de retirer le démarrage automatique Windows".to_string())
            } else {
                Ok(())
            }
        }
    };

    let _ = unsafe { RegCloseKey(hkey) };
    res
}

#[cfg(not(windows))]
pub fn set_windows_startup(_exe_path: Option<&Path>) -> Result<(), String> {
    Ok(())
}

#[cfg(windows)]
pub fn has_windows_startup() -> bool {
    let subkey_w = to_wide_null(RUN_SUBKEY);
    let val_name_w = to_wide_null(RUN_VALUE_NAME);
    let mut hkey = HKEY::default();
    if unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey_w.as_ptr()),
            Some(0),
            KEY_READ,
            &mut hkey,
        )
    }
    .is_err()
    {
        return false;
    }
    let mut size: u32 = 0;
    let exists = unsafe {
        RegQueryValueExW(
            hkey,
            PCWSTR(val_name_w.as_ptr()),
            None,
            None,
            None,
            Some(&mut size),
        )
    }
    .is_ok();
    let _ = unsafe { RegCloseKey(hkey) };
    exists && size > 2
}

#[cfg(not(windows))]
pub fn has_windows_startup() -> bool {
    false
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn creates_valid_shell_link_file() {
        let dir = tempdir().expect("tempdir");
        let fake_exe = dir.path().join("Malvision.exe");
        fs::write(&fake_exe, b"MZ").expect("fake exe");
        let lnk_path = dir.path().join("sub").join("Malvision.lnk");

        create_shortcut(&lnk_path, &fake_exe, dir.path(), "Test shortcut", &fake_exe)
            .expect("create shortcut");

        let bytes = fs::read(&lnk_path).expect("read lnk");
        assert!(bytes.len() > 100);
        assert_eq!(&bytes[0..4], &[0x4C, 0x00, 0x00, 0x00]);
    }
}
