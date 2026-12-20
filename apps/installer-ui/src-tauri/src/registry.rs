use std::path::{Path, PathBuf};

#[cfg(windows)]
use windows::Win32::System::Registry::{
    HKEY, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WRITE, REG_DWORD, REG_OPTION_NON_VOLATILE, REG_SZ,
    REG_VALUE_TYPE, RegCloseKey, RegCreateKeyExW, RegDeleteTreeW, RegOpenKeyExW, RegQueryValueExW,
    RegSetValueExW,
};
#[cfg(windows)]
use windows_core::PCWSTR;

pub const UNINSTALL_SUBKEY: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Malvision";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExistingInstallInfo {
    pub install_location: PathBuf,
    pub display_version: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UninstallRegistryEntry {
    pub display_name: String,
    pub display_version: String,
    pub publisher: String,
    pub install_location: String,
    pub display_icon: String,
    pub uninstall_string: String,
    pub quiet_uninstall_string: String,
    pub estimated_size_kib: u32,
    pub install_date: String,
    pub no_modify: u32,
    pub no_repair: u32,
}

impl UninstallRegistryEntry {
    pub fn build(
        install_dir: &Path,
        version: &str,
        estimated_size_kib: u32,
        install_date_yyyymmdd: &str,
    ) -> Self {
        let dir_str = install_dir.to_string_lossy().into_owned();
        let exe_path = install_dir.join("Malvision.exe");
        let uninst_path = install_dir.join("Uninstall.exe");
        Self {
            display_name: "Malvision".to_string(),
            display_version: version.to_string(),
            publisher: "Malvirae".to_string(),
            install_location: dir_str,
            display_icon: format!("{},0", exe_path.display()),
            uninstall_string: format!("\"{}\" --uninstall", uninst_path.display()),
            quiet_uninstall_string: format!("\"{}\" --uninstall --quiet", uninst_path.display()),
            estimated_size_kib,
            install_date: install_date_yyyymmdd.to_string(),
            no_modify: 1,
            no_repair: 1,
        }
    }
}

#[cfg(windows)]
fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(windows)]
fn read_reg_string(hkey: HKEY, value_name: &str) -> Option<String> {
    let name_w = to_wide_null(value_name);
    let mut val_type = REG_VALUE_TYPE::default();
    let mut size: u32 = 0;
    let status = unsafe {
        RegQueryValueExW(
            hkey,
            PCWSTR(name_w.as_ptr()),
            None,
            Some(&mut val_type),
            None,
            Some(&mut size),
        )
    };
    if status.is_err() || size < 2 || val_type != REG_SZ {
        return None;
    }

    let mut buf = vec![0u8; size as usize];
    let status = unsafe {
        RegQueryValueExW(
            hkey,
            PCWSTR(name_w.as_ptr()),
            None,
            Some(&mut val_type),
            Some(buf.as_mut_ptr()),
            Some(&mut size),
        )
    };
    if status.is_err() {
        return None;
    }

    let units: Vec<u16> = buf[..size as usize]
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&c| u16::from_le_bytes(c))
        .take_while(|&u| u != 0)
        .collect();
    let s = String::from_utf16_lossy(&units).trim().to_string();
    if s.is_empty() { None } else { Some(s) }
}

#[cfg(windows)]
fn write_reg_sz(hkey: HKEY, name: &str, value: &str) -> Result<(), String> {
    let name_w = to_wide_null(name);
    let val_w = to_wide_null(value);
    let bytes: &[u8] =
        unsafe { std::slice::from_raw_parts(val_w.as_ptr().cast::<u8>(), val_w.len() * 2) };
    let status =
        unsafe { RegSetValueExW(hkey, PCWSTR(name_w.as_ptr()), None, REG_SZ, Some(bytes)) };
    if status.is_err() {
        return Err(format!("Impossible d'écrire la valeur registre '{name}'"));
    }
    Ok(())
}

#[cfg(windows)]
fn write_reg_dword(hkey: HKEY, name: &str, value: u32) -> Result<(), String> {
    let name_w = to_wide_null(name);
    let bytes = value.to_le_bytes();
    let status =
        unsafe { RegSetValueExW(hkey, PCWSTR(name_w.as_ptr()), None, REG_DWORD, Some(&bytes)) };
    if status.is_err() {
        return Err(format!("Impossible d'écrire la valeur DWORD '{name}'"));
    }
    Ok(())
}

#[cfg(windows)]
pub fn read_existing_install() -> Option<ExistingInstallInfo> {
    let subkey_w = to_wide_null(UNINSTALL_SUBKEY);
    let mut hkey = HKEY::default();
    let status = unsafe {
        RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            PCWSTR(subkey_w.as_ptr()),
            Some(0),
            KEY_READ,
            &mut hkey,
        )
    };
    if status.is_err() {
        return None;
    }

    let install_location = read_reg_string(hkey, "InstallLocation").map(PathBuf::from);
    let display_version = read_reg_string(hkey, "DisplayVersion");
    let _ = unsafe { RegCloseKey(hkey) };

    install_location.map(|loc| ExistingInstallInfo {
        install_location: loc,
        display_version,
    })
}

#[cfg(not(windows))]
pub fn read_existing_install() -> Option<ExistingInstallInfo> {
    None
}

#[cfg(windows)]
pub fn write_uninstall_entry(entry: &UninstallRegistryEntry) -> Result<(), String> {
    let subkey_w = to_wide_null(UNINSTALL_SUBKEY);
    let mut hkey = HKEY::default();
    let status = unsafe {
        RegCreateKeyExW(
            HKEY_LOCAL_MACHINE,
            PCWSTR(subkey_w.as_ptr()),
            None,
            None,
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            None,
            &mut hkey,
            None,
        )
    };
    if status.is_err() {
        return Err("Impossible de créer la clé registre Uninstall dans HKLM.".to_string());
    }

    let result = (|| {
        write_reg_sz(hkey, "DisplayName", &entry.display_name)?;
        write_reg_sz(hkey, "DisplayVersion", &entry.display_version)?;
        write_reg_sz(hkey, "Publisher", &entry.publisher)?;
        write_reg_sz(hkey, "InstallLocation", &entry.install_location)?;
        write_reg_sz(hkey, "DisplayIcon", &entry.display_icon)?;
        write_reg_sz(hkey, "UninstallString", &entry.uninstall_string)?;
        write_reg_sz(hkey, "QuietUninstallString", &entry.quiet_uninstall_string)?;
        write_reg_sz(hkey, "InstallDate", &entry.install_date)?;
        write_reg_dword(hkey, "EstimatedSize", entry.estimated_size_kib)?;
        write_reg_dword(hkey, "NoModify", entry.no_modify)?;
        write_reg_dword(hkey, "NoRepair", entry.no_repair)?;
        Ok(())
    })();

    let _ = unsafe { RegCloseKey(hkey) };
    result
}

#[cfg(not(windows))]
pub fn write_uninstall_entry(_entry: &UninstallRegistryEntry) -> Result<(), String> {
    Ok(())
}

#[cfg(windows)]
pub fn delete_uninstall_entry() -> Result<(), String> {
    let subkey_w = to_wide_null(UNINSTALL_SUBKEY);
    let status = unsafe { RegDeleteTreeW(HKEY_LOCAL_MACHINE, PCWSTR(subkey_w.as_ptr())) };
    // ERROR_FILE_NOT_FOUND (2) is fine during uninstall
    if status.is_err() && status.0 != 2 {
        return Err(format!(
            "Impossible de supprimer la clé registre Uninstall (code {}).",
            status.0
        ));
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn delete_uninstall_entry() -> Result<(), String> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_complete_uninstall_registry_entry() {
        let dir = Path::new(r"C:\Program Files\Malvision");
        let entry = UninstallRegistryEntry::build(dir, "2.0.1", 42_500, "20261218");
        assert_eq!(entry.display_name, "Malvision");
        assert_eq!(entry.display_version, "2.0.1");
        assert_eq!(entry.publisher, "Malvirae");
        assert_eq!(entry.install_location, r"C:\Program Files\Malvision");
        assert_eq!(
            entry.display_icon,
            r"C:\Program Files\Malvision\Malvision.exe,0"
        );
        assert_eq!(
            entry.uninstall_string,
            r#""C:\Program Files\Malvision\Uninstall.exe" --uninstall"#
        );
        assert_eq!(
            entry.quiet_uninstall_string,
            r#""C:\Program Files\Malvision\Uninstall.exe" --uninstall --quiet"#
        );
        assert_eq!(entry.estimated_size_kib, 42_500);
        assert_eq!(entry.no_modify, 1);
        assert_eq!(entry.no_repair, 1);
    }
}
