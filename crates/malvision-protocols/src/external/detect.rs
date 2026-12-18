use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::error::{ProtocolError, ProtocolResult};

#[derive(Debug, Clone, Serialize)]
pub struct DetectedExternalApps {
    pub anydesk_path: Option<String>,
    pub rustdesk_path: Option<String>,
}

#[must_use]
pub fn detect_external_apps() -> DetectedExternalApps {
    DetectedExternalApps {
        anydesk_path: detect_anydesk_path().map(|p| p.to_string_lossy().to_string()),
        rustdesk_path: detect_rustdesk_path().map(|p| p.to_string_lossy().to_string()),
    }
}

#[must_use]
pub fn detect_anydesk_path() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        use windows::Win32::System::Registry::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
        use windows_core::w;

        for hkey in [HKEY_LOCAL_MACHINE, HKEY_CURRENT_USER] {
            if let Some(p) = query_app_path_registry(
                hkey,
                w!("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\App Paths\\AnyDesk.exe"),
            ) && p.is_file()
            {
                return Some(p);
            }
        }
    }

    let mut candidates = Vec::new();
    for env_key in [
        "ProgramFiles(x86)",
        "ProgramFiles",
        "APPDATA",
        "LOCALAPPDATA",
    ] {
        if let Ok(base) = std::env::var(env_key) {
            candidates.push(PathBuf::from(base).join("AnyDesk").join("AnyDesk.exe"));
        }
    }
    candidates.push(PathBuf::from(r"C:\Program Files (x86)\AnyDesk\AnyDesk.exe"));
    candidates.push(PathBuf::from(r"C:\Program Files\AnyDesk\AnyDesk.exe"));
    candidates.into_iter().find(|p| p.is_file())
}

#[must_use]
pub fn detect_rustdesk_path() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        use windows::Win32::System::Registry::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
        use windows_core::w;

        for hkey in [HKEY_LOCAL_MACHINE, HKEY_CURRENT_USER] {
            for subkey in [
                w!("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\App Paths\\rustdesk.exe"),
                w!("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\App Paths\\RustDesk.exe"),
            ] {
                if let Some(p) = query_app_path_registry(hkey, subkey)
                    && p.is_file()
                {
                    return Some(p);
                }
            }
        }
    }

    let mut candidates = Vec::new();
    for env_key in [
        "ProgramFiles",
        "ProgramFiles(x86)",
        "APPDATA",
        "LOCALAPPDATA",
    ] {
        if let Ok(base) = std::env::var(env_key) {
            candidates.push(PathBuf::from(&base).join("RustDesk").join("rustdesk.exe"));
            candidates.push(PathBuf::from(base).join("RustDesk").join("RustDesk.exe"));
        }
    }
    candidates.push(PathBuf::from(r"C:\Program Files\RustDesk\rustdesk.exe"));
    candidates.push(PathBuf::from(r"C:\Program Files\RustDesk\RustDesk.exe"));
    candidates.into_iter().find(|p| p.is_file())
}

#[cfg(windows)]
fn query_app_path_registry(
    hkey: windows::Win32::System::Registry::HKEY,
    subkey: windows_core::PCWSTR,
) -> Option<PathBuf> {
    use windows::Win32::Foundation::MAX_PATH;
    use windows::Win32::System::Registry::{RRF_RT_REG_SZ, RegGetValueW};

    unsafe {
        let mut buf = [0u16; MAX_PATH as usize];
        let mut cb_data = (buf.len() * std::mem::size_of::<u16>()) as u32;
        let res = RegGetValueW(
            hkey,
            subkey,
            None,
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr().cast()),
            Some(&mut cb_data),
        );
        if res.is_ok() {
            let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            if len > 0 {
                let raw = String::from_utf16_lossy(&buf[..len]);
                return Some(PathBuf::from(raw.trim().trim_matches('"')));
            }
        }
        None
    }
}

pub fn validate_executable_path(path: &Path) -> ProtocolResult<PathBuf> {
    if !path.exists() {
        return Err(ProtocolError::ExternalApp(format!(
            "Exécutable introuvable : '{}'",
            path.display()
        )));
    }
    if !path.is_file() {
        return Err(ProtocolError::ExternalApp(format!(
            "'{}' est un répertoire, pas un exécutable",
            path.display()
        )));
    }
    #[cfg(windows)]
    {
        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if ext != "exe" {
            return Err(ProtocolError::ExternalApp(format!(
                "'{}' doit pointer vers un fichier .exe",
                path.display()
            )));
        }
    }
    Ok(path.to_path_buf())
}

pub fn resolve_executable_path(
    custom_path: Option<&str>,
    auto_detected: Option<PathBuf>,
    label: &str,
) -> ProtocolResult<PathBuf> {
    if let Some(custom) = custom_path.map(str::trim).filter(|s| !s.is_empty()) {
        return validate_executable_path(Path::new(custom));
    }
    if let Some(found) = auto_detected {
        return validate_executable_path(&found);
    }
    Err(ProtocolError::ExternalApp(format!(
        "{label} non détecté automatiquement. Renseignez son chemin dans Paramètres → Protocoles."
    )))
}
