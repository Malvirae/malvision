use std::fs::{self, File};
use std::io::Write;
use std::path::{Component, Path, PathBuf, Prefix};

use uuid::Uuid;

use crate::error::{VaultError, VaultResult};

/// Returns the default isolated Malvision 2.0 local data directory (`%LOCALAPPDATA%\MalvisionV2`).
pub fn default_v2_data_dir() -> VaultResult<PathBuf> {
    if let Some(local_app_data) = std::env::var_os("LOCALAPPDATA")
        && !local_app_data.is_empty()
    {
        return Ok(PathBuf::from(local_app_data).join("MalvisionV2"));
    }

    if let Some(home) = std::env::var_os("HOME")
        && !home.is_empty()
    {
        return Ok(PathBuf::from(home).join(".local/share/MalvisionV2"));
    }

    Err(VaultError::InvalidState(
        "unable to determine local application data directory".into(),
    ))
}

/// Detects UNC / network share paths (`\\server\share` or `//server/share`).
pub fn is_unc_path(path: &Path) -> bool {
    let raw = path.to_string_lossy();
    if raw.starts_with(r"\\") || raw.starts_with("//") {
        return true;
    }

    matches!(
        path.components().next(),
        Some(Component::Prefix(prefix))
            if matches!(prefix.kind(), Prefix::UNC(_, _) | Prefix::DeviceNS(_))
    )
}

/// Writes `bytes` to a sibling temp file, flushes to disk, and atomically replaces `dest`.
pub fn atomic_write_file(dest: &Path, bytes: &[u8]) -> VaultResult<()> {
    let parent = dest.parent().ok_or_else(|| {
        VaultError::InvalidState(format!(
            "cannot atomically write path without parent: {}",
            dest.display()
        ))
    })?;
    fs::create_dir_all(parent)?;

    let file_name = dest
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("vault_file");
    let tmp_path = parent.join(format!(".{file_name}.tmp.{}", Uuid::now_v7()));

    let write_res = (|| -> VaultResult<()> {
        let mut file = File::create(&tmp_path)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        atomic_replace_file(&tmp_path, dest)?;
        Ok(())
    })();

    if write_res.is_err() {
        let _ = fs::remove_file(&tmp_path);
    }

    write_res
}

/// Atomically replaces `dst` with `src`.
pub fn atomic_replace_file(src: &Path, dst: &Path) -> VaultResult<()> {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        use windows::Win32::Storage::FileSystem::{
            MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH, MoveFileExW,
        };
        use windows::core::PCWSTR;

        let src_wide: Vec<u16> = src
            .as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let dst_wide: Vec<u16> = dst
            .as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();

        // SAFETY: Both pointers reference null-terminated UTF-16 buffers that outlive the call.
        unsafe {
            MoveFileExW(
                PCWSTR(src_wide.as_ptr()),
                PCWSTR(dst_wide.as_ptr()),
                MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
            )
            .map_err(|e| VaultError::Io(std::io::Error::other(e.to_string())))?;
        }
        Ok(())
    }

    #[cfg(not(windows))]
    {
        fs::rename(src, dst)?;
        Ok(())
    }
}

/// Returns expected sibling SQLite auxiliary file paths (`-wal`, `-shm`, `-journal`).
pub fn sqlite_auxiliary_paths(db_path: &Path) -> Vec<PathBuf> {
    let base = db_path.as_os_str().to_string_lossy();
    vec![
        PathBuf::from(format!("{base}-wal")),
        PathBuf::from(format!("{base}-shm")),
        PathBuf::from(format!("{base}-journal")),
    ]
}
