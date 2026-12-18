use std::fs;
use std::path::{Path, PathBuf};

use malvision_vault::fs_util::default_v2_data_dir;

pub const PORTABLE_FLAG_FILE: &str = "portable.flag";
pub const PORTABLE_DATA_DIR: &str = "data";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppPaths {
    pub data_dir: PathBuf,
    pub is_portable: bool,
}

pub fn resolve_app_paths_for_exe(exe_dir: &Path, fallback_standard_dir: PathBuf) -> AppPaths {
    let flag_path = exe_dir.join(PORTABLE_FLAG_FILE);
    let data_path = exe_dir.join(PORTABLE_DATA_DIR);
    if flag_path.exists() || data_path.is_dir() {
        AppPaths {
            data_dir: data_path,
            is_portable: true,
        }
    } else {
        AppPaths {
            data_dir: fallback_standard_dir,
            is_portable: false,
        }
    }
}

pub fn resolve_app_paths() -> Result<AppPaths, String> {
    let standard = default_v2_data_dir().map_err(|e| e.to_string())?;
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf));

    let paths = match exe_dir {
        Some(dir) => resolve_app_paths_for_exe(&dir, standard),
        None => AppPaths {
            data_dir: standard,
            is_portable: false,
        },
    };

    if paths.is_portable {
        fs::create_dir_all(&paths.data_dir)
            .map_err(|e| format!("Impossible de créer le dossier portable : {e}"))?;
    }

    Ok(paths)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn detects_portable_when_flag_file_exists() {
        let dir = tempdir().expect("tempdir");
        fs::write(dir.path().join(PORTABLE_FLAG_FILE), b"").expect("flag");
        let fallback = dir.path().join("standard_appdata");

        let resolved = resolve_app_paths_for_exe(dir.path(), fallback);
        assert!(resolved.is_portable);
        assert_eq!(resolved.data_dir, dir.path().join(PORTABLE_DATA_DIR));
    }

    #[test]
    fn detects_portable_when_data_dir_exists() {
        let dir = tempdir().expect("tempdir");
        fs::create_dir_all(dir.path().join(PORTABLE_DATA_DIR)).expect("data dir");
        let fallback = dir.path().join("standard_appdata");

        let resolved = resolve_app_paths_for_exe(dir.path(), fallback);
        assert!(resolved.is_portable);
        assert_eq!(resolved.data_dir, dir.path().join(PORTABLE_DATA_DIR));
    }

    #[test]
    fn uses_standard_dir_when_neither_marker_exists() {
        let dir = tempdir().expect("tempdir");
        let fallback = dir.path().join("standard_appdata");

        let resolved = resolve_app_paths_for_exe(dir.path(), fallback.clone());
        assert!(!resolved.is_portable);
        assert_eq!(resolved.data_dir, fallback);
    }
}
