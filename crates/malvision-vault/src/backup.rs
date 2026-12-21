use std::fs::{self, File};
use std::path::{Path, PathBuf};

use chrono::Local;
use malvision_crypto::sha256_file;
use uuid::Uuid;

use crate::error::{VaultError, VaultResult};
use crate::fs_util::atomic_replace_file;
use crate::storage::VaultStore;

/// Minimum number of `_pre-import-v1_` backups retained per vault inside a backup directory.
pub const PRE_IMPORT_BACKUP_KEEP_MIN: usize = 20;

const PRE_IMPORT_TAG: &str = "_pre-import-v1_";

/// Strips Windows extended-length prefixes (`\\?\` / `\\?\UNC\`) for clean UI display and Explorer args.
#[must_use]
pub fn strip_win32_verbatim_prefix(path: &Path) -> PathBuf {
    let raw = path.to_string_lossy();
    if let Some(rest) = raw.strip_prefix(r"\\?\UNC\") {
        return PathBuf::from(format!(r"\\{rest}"));
    }
    if let Some(rest) = raw.strip_prefix(r"\\?\") {
        return PathBuf::from(rest);
    }
    path.to_path_buf()
}

fn sanitize_vault_stem(path: &Path) -> String {
    let raw = path.file_stem().and_then(|s| s.to_str()).unwrap_or("vault");
    let cleaned: String = raw
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = cleaned.trim_matches('_');
    if trimmed.is_empty() {
        "vault".to_string()
    } else {
        trimmed.to_string()
    }
}

fn build_unique_backup_name(dir: &Path, stem: &str) -> String {
    let ts = Local::now().format("%Y%m%d-%H%M%S");
    let base = format!("{stem}{PRE_IMPORT_TAG}{ts}.mvault");
    if !dir.join(&base).exists() {
        return base;
    }
    let mut seq = 1u32;
    loop {
        let candidate = format!("{stem}{PRE_IMPORT_TAG}{ts}-{seq}.mvault");
        if !dir.join(&candidate).exists() {
            return candidate;
        }
        seq = seq.saturating_add(1);
    }
}

fn write_and_verify_copy(
    source_path: &Path,
    expected_len: u64,
    expected_sha256: &str,
    target_dir: &Path,
    filename: &str,
) -> VaultResult<PathBuf> {
    fs::create_dir_all(target_dir)?;
    let dest = target_dir.join(filename);
    let tmp = target_dir.join(format!(".{filename}.tmp.{}", Uuid::now_v7()));

    let res = (|| -> VaultResult<()> {
        {
            let mut src = File::open(source_path)?;
            let mut dst = File::create(&tmp)?;
            std::io::copy(&mut src, &mut dst)?;
            dst.sync_all()?;
        }

        let tmp_len = fs::metadata(&tmp)?.len();
        if tmp_len == 0 || tmp_len != expected_len {
            return Err(VaultError::ImportError(format!(
                "Taille de sauvegarde incohérente (attendu {expected_len}, obtenu {tmp_len})"
            )));
        }
        let tmp_sha = sha256_file(&tmp)?;
        if tmp_sha != expected_sha256 {
            return Err(VaultError::ImportError(
                "Empreinte SHA-256 de sauvegarde incohérente (copie temporaire)".into(),
            ));
        }

        atomic_replace_file(&tmp, &dest)?;

        let final_len = fs::metadata(&dest)?.len();
        if final_len == 0 || final_len != expected_len {
            return Err(VaultError::ImportError(format!(
                "Taille finale de sauvegarde incohérente (attendu {expected_len}, obtenu {final_len})"
            )));
        }
        let final_sha = sha256_file(&dest)?;
        if final_sha != expected_sha256 {
            return Err(VaultError::ImportError(
                "Empreinte SHA-256 finale de sauvegarde incohérente".into(),
            ));
        }
        Ok(())
    })();

    if res.is_err() {
        let _ = fs::remove_file(&tmp);
        return Err(match res {
            Err(e) => e,
            Ok(()) => VaultError::ImportError("Erreur interne sauvegarde".into()),
        });
    }
    Ok(dest)
}

fn rotate_pre_import_backups(dir: &Path, stem: &str, keep_path: &Path, keep_min: usize) {
    let prefix = format!("{stem}{PRE_IMPORT_TAG}");
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut matches: Vec<(String, PathBuf)> = entries
        .filter_map(|e| e.ok())
        .filter_map(|entry| {
            let path = entry.path();
            let name = entry.file_name().to_str()?.to_string();
            if name.starts_with(&prefix) && name.ends_with(".mvault") && path.is_file() {
                Some((name, path))
            } else {
                None
            }
        })
        .collect();

    if matches.len() <= keep_min {
        return;
    }

    matches.sort_by(|a, b| b.0.cmp(&a.0));
    let keep_canon = fs::canonicalize(keep_path).ok();

    for (_, path) in matches.into_iter().skip(keep_min) {
        let is_current = keep_canon
            .as_ref()
            .zip(fs::canonicalize(&path).ok().as_ref())
            .is_some_and(|(a, b)| a == b)
            || path == keep_path;
        if !is_current {
            let _ = fs::remove_file(path);
        }
    }
}

/// Creates a verified, blocking pre-import-v1 backup in `<vault_dir>/backups`
/// (with automatic fallback to `<fallback_data_dir>/backups` if primary is unwritable).
pub fn create_pre_import_v1_backup(
    store: &VaultStore,
    fallback_data_dir: &Path,
) -> VaultResult<PathBuf> {
    let primary_dir = store
        .path()
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map(|p| p.join("backups"));
    let fallback_dir = fallback_data_dir.join("backups");
    create_pre_import_v1_backup_in_dirs(
        store,
        primary_dir.as_deref(),
        &fallback_dir,
        PRE_IMPORT_BACKUP_KEEP_MIN,
    )
}

/// Same as `create_pre_import_v1_backup` with explicit candidate directories (used in tests).
pub fn create_pre_import_v1_backup_in_dirs(
    store: &VaultStore,
    primary_dir: Option<&Path>,
    fallback_dir: &Path,
    keep_min: usize,
) -> VaultResult<PathBuf> {
    if let Err(err) = store.checkpoint_and_flush() {
        return Err(VaultError::ImportError(format!(
            "Sauvegarde préalable impossible : import annulé pour protéger le coffre ({err})."
        )));
    }

    let source_path = store.path();
    let source_len = fs::metadata(source_path)
        .map_err(|e| {
            VaultError::ImportError(format!(
                "Sauvegarde préalable impossible : import annulé pour protéger le coffre ({e})."
            ))
        })?
        .len();
    if source_len == 0 {
        return Err(VaultError::ImportError(
            "Sauvegarde préalable impossible : import annulé pour protéger le coffre (fichier source vide)."
                .into(),
        ));
    }
    let source_sha256 = sha256_file(source_path).map_err(|e| {
        VaultError::ImportError(format!(
            "Sauvegarde préalable impossible : import annulé pour protéger le coffre ({e})."
        ))
    })?;

    let stem = sanitize_vault_stem(source_path);
    let mut candidates: Vec<&Path> = Vec::with_capacity(2);
    if let Some(p) = primary_dir {
        candidates.push(p);
    }
    if primary_dir != Some(fallback_dir) {
        candidates.push(fallback_dir);
    }

    let mut last_err: Option<VaultError> = None;
    for dir in candidates {
        let filename = build_unique_backup_name(dir, &stem);
        match write_and_verify_copy(source_path, source_len, &source_sha256, dir, &filename) {
            Ok(dest) => {
                rotate_pre_import_backups(dir, &stem, &dest, keep_min);
                return Ok(dest);
            }
            Err(err) => {
                last_err = Some(err);
            }
        }
    }

    let detail = last_err
        .map(|e| e.to_string())
        .unwrap_or_else(|| "aucun dossier de sauvegarde accessible".to_string());
    Err(VaultError::ImportError(format!(
        "Sauvegarde préalable impossible : import annulé pour protéger le coffre ({detail})."
    )))
}

/// Validates that `backup_path` is an existing non-empty `.mvault` file inside one of the authorized `backups/` dirs.
pub fn validate_authorized_backup_path(
    backup_path: &Path,
    authorized_vault_paths: &[PathBuf],
    data_dir: &Path,
) -> VaultResult<PathBuf> {
    if !backup_path.exists() {
        return Err(VaultError::InvalidState(format!(
            "Sauvegarde introuvable : {}",
            backup_path.display()
        )));
    }
    let canon = fs::canonicalize(backup_path)?;
    let meta = fs::metadata(&canon)?;
    if !meta.is_file() || meta.len() == 0 {
        return Err(VaultError::InvalidState(
            "Le fichier de sauvegarde est vide ou invalide.".into(),
        ));
    }
    let is_mvault = canon
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("mvault"));
    if !is_mvault {
        return Err(VaultError::InvalidState(
            "Le fichier de sauvegarde doit avoir l'extension .mvault.".into(),
        ));
    }

    let Some(parent_canon) = canon.parent() else {
        return Err(VaultError::InvalidState(
            "Chemin de sauvegarde non autorisé.".into(),
        ));
    };

    let mut allowed_dirs: Vec<PathBuf> = Vec::new();
    if let Ok(d) = fs::canonicalize(data_dir.join("backups")) {
        allowed_dirs.push(d);
    }
    for vp in authorized_vault_paths {
        if let Some(vdir) = vp.parent()
            && let Ok(d) = fs::canonicalize(vdir.join("backups"))
        {
            allowed_dirs.push(d);
        }
    }

    if !allowed_dirs.iter().any(|d| d == parent_canon) {
        return Err(VaultError::InvalidState(
            "Emplacement de sauvegarde non autorisé (hors dossier backups/).".into(),
        ));
    }
    Ok(canon)
}
