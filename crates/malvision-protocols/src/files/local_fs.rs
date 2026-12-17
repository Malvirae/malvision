use std::fs;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};

use crate::error::{ProtocolError, ProtocolResult};
use crate::files::types::{FileEntry, is_safe_filename};

#[derive(Debug, Clone)]
pub struct UploadPlanItem {
    pub local_path: PathBuf,
    pub remote_rel_path: String,
    pub is_dir: bool,
    pub size: u64,
}

/// Retourne le répertoire local initial (Documents ou Profil utilisateur).
#[must_use]
pub fn default_local_dir() -> String {
    if let Some(home) = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")) {
        let base = PathBuf::from(home);
        let docs = base.join("Documents");
        if docs.is_dir() {
            return docs.to_string_lossy().to_string();
        }
        if base.is_dir() {
            return base.to_string_lossy().to_string();
        }
    }
    std::env::current_dir()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|_| "C:\\".to_string())
}

/// Liste les lecteurs Windows montés (`A:\`..`Z:\`) ou `/` sur Unix.
pub async fn list_local_drives() -> ProtocolResult<Vec<String>> {
    tokio::task::spawn_blocking(|| {
        #[cfg(windows)]
        {
            let mut drives = Vec::new();
            for letter in b'A'..=b'Z' {
                let candidate = format!("{}:\\", char::from(letter));
                if Path::new(&candidate).exists() {
                    drives.push(candidate);
                }
            }
            if drives.is_empty() {
                drives.push("C:\\".to_string());
            }
            Ok(drives)
        }
        #[cfg(not(windows))]
        {
            Ok(vec!["/".to_string()])
        }
    })
    .await
    .map_err(|e| ProtocolError::FileTransfer(e.to_string()))?
}

/// Liste le contenu d'un dossier local (dossiers d'abord, tri alphabétique).
pub async fn list_local_dir(path: String) -> ProtocolResult<Vec<FileEntry>> {
    tokio::task::spawn_blocking(move || {
        let dir = Path::new(&path);
        let read_dir = fs::read_dir(dir)?;
        let mut entries = Vec::new();

        for item in read_dir {
            let Ok(entry) = item else {
                continue;
            };
            let name = entry.file_name().to_string_lossy().to_string();
            let entry_path = entry.path();
            let meta = fs::symlink_metadata(&entry_path).ok();
            let is_symlink = meta.as_ref().is_some_and(|m| m.file_type().is_symlink());
            let target_meta = entry.metadata().ok().or(meta);
            let is_dir = target_meta.as_ref().is_some_and(|m| m.is_dir());
            let size = if is_dir {
                0
            } else {
                target_meta.as_ref().map_or(0, |m| m.len())
            };
            let modified_at = target_meta
                .and_then(|m| m.modified().ok())
                .map(DateTime::<Utc>::from);

            entries.push(FileEntry {
                name,
                path: entry_path.to_string_lossy().to_string(),
                is_dir,
                is_symlink,
                size,
                modified_at,
                permissions: None,
            });
        }

        entries.sort_by(|a, b| {
            b.is_dir
                .cmp(&a.is_dir)
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
        Ok(entries)
    })
    .await
    .map_err(|e| ProtocolError::FileTransfer(e.to_string()))?
}

pub async fn local_mkdir(parent: String, name: String) -> ProtocolResult<String> {
    tokio::task::spawn_blocking(move || {
        if !is_safe_filename(&name) {
            return Err(ProtocolError::FileTransfer(format!(
                "nom de dossier invalide : {name}"
            )));
        }
        let target = Path::new(&parent).join(&name);
        fs::create_dir_all(&target)?;
        Ok(target.to_string_lossy().to_string())
    })
    .await
    .map_err(|e| ProtocolError::FileTransfer(e.to_string()))?
}

pub async fn local_rename(from: String, new_name: String) -> ProtocolResult<String> {
    tokio::task::spawn_blocking(move || {
        if !is_safe_filename(&new_name) {
            return Err(ProtocolError::FileTransfer(format!(
                "nom invalide : {new_name}"
            )));
        }
        let src = Path::new(&from);
        let parent = src.parent().ok_or_else(|| {
            ProtocolError::FileTransfer("impossible de déterminer le dossier parent".into())
        })?;
        let dst = parent.join(&new_name);
        fs::rename(src, &dst)?;
        Ok(dst.to_string_lossy().to_string())
    })
    .await
    .map_err(|e| ProtocolError::FileTransfer(e.to_string()))?
}

pub async fn local_delete(paths: Vec<String>) -> ProtocolResult<()> {
    tokio::task::spawn_blocking(move || {
        for raw in paths {
            let p = Path::new(&raw);
            if !p.exists() {
                continue;
            }
            if p.is_dir() {
                fs::remove_dir_all(p)?;
            } else {
                fs::remove_file(p)?;
            }
        }
        Ok(())
    })
    .await
    .map_err(|e| ProtocolError::FileTransfer(e.to_string()))?
}

/// Construit récursivement le plan d'upload (dossiers d'abord, puis fichiers).
pub async fn collect_local_upload_plan(paths: Vec<String>) -> ProtocolResult<Vec<UploadPlanItem>> {
    tokio::task::spawn_blocking(move || {
        let mut plan = Vec::new();
        for raw in paths {
            let root = PathBuf::from(&raw);
            let Some(base_name) = root.file_name().map(|n| n.to_string_lossy().to_string()) else {
                continue;
            };
            if root.is_dir() {
                plan.push(UploadPlanItem {
                    local_path: root.clone(),
                    remote_rel_path: base_name.clone(),
                    is_dir: true,
                    size: 0,
                });
                walk_dir(&root, &base_name, &mut plan)?;
            } else if root.is_file() {
                let size = fs::metadata(&root).map(|m| m.len()).unwrap_or(0);
                plan.push(UploadPlanItem {
                    local_path: root,
                    remote_rel_path: base_name,
                    is_dir: false,
                    size,
                });
            }
        }
        Ok(plan)
    })
    .await
    .map_err(|e| ProtocolError::FileTransfer(e.to_string()))?
}

fn walk_dir(dir: &Path, rel_prefix: &str, out: &mut Vec<UploadPlanItem>) -> ProtocolResult<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().to_string();
        let path = entry.path();
        let rel = format!("{rel_prefix}/{name}");
        let meta = entry.metadata()?;
        if meta.is_dir() {
            out.push(UploadPlanItem {
                local_path: path.clone(),
                remote_rel_path: rel.clone(),
                is_dir: true,
                size: 0,
            });
            walk_dir(&path, &rel, out)?;
        } else if meta.is_file() {
            out.push(UploadPlanItem {
                local_path: path,
                remote_rel_path: rel,
                is_dir: false,
                size: meta.len(),
            });
        }
    }
    Ok(())
}
