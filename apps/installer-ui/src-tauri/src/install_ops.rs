use std::fs::{self, File};
use std::io;
use std::path::{Component, Path, PathBuf};
use std::time::Duration;

use serde::Serialize;
use zip::ZipArchive;

#[derive(Debug, Clone, Serialize)]
pub struct ProgressPayload {
    pub percent: u8,
    pub step_label: String,
    pub step_index: usize,
}

fn sanitize_zip_entry_path(raw: &str) -> Result<PathBuf, String> {
    let normalized = raw.replace('\\', "/");
    let path = Path::new(&normalized);
    if path.is_absolute() {
        return Err(format!("Chemin absolu interdit dans payload.zip : {raw}"));
    }
    let mut clean = PathBuf::new();
    for comp in path.components() {
        match comp {
            Component::Normal(part) => clean.push(part),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(format!("Chemin dangereux détecté dans payload.zip : {raw}"));
            }
        }
    }
    if clean.as_os_str().is_empty() {
        return Err("Entrée ZIP vide".to_string());
    }
    Ok(clean)
}

fn replace_file_with_retry(tmp_path: &Path, dest_path: &Path) -> Result<(), String> {
    let mut last_err = String::new();
    for _ in 0..12 {
        if dest_path.exists() {
            let _ = fs::remove_file(dest_path);
        }
        match fs::rename(tmp_path, dest_path) {
            Ok(()) => return Ok(()),
            Err(err) => {
                last_err = err.to_string();
                std::thread::sleep(Duration::from_millis(200));
            }
        }
    }
    let _ = fs::remove_file(tmp_path);
    Err(format!(
        "Impossible de remplacer '{}' : {last_err}",
        dest_path.display()
    ))
}

pub fn extract_payload_zip(payload_zip: &Path, target_dir: &Path) -> Result<u64, String> {
    fs::create_dir_all(target_dir)
        .map_err(|e| format!("Impossible de créer '{}' : {e}", target_dir.display()))?;

    let file = File::open(payload_zip).map_err(|e| {
        format!(
            "Impossible d'ouvrir le package '{}' : {e}",
            payload_zip.display()
        )
    })?;
    let mut archive =
        ZipArchive::new(file).map_err(|e| format!("Archive payload.zip invalide : {e}"))?;

    let mut total_bytes: u64 = 0;
    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| format!("Erreur lecture entrée ZIP #{i} : {e}"))?;
        let entry_name = entry
            .name()
            .map_err(|e| format!("Nom d'entrée ZIP #{i} invalide : {e}"))?;
        let rel = sanitize_zip_entry_path(&entry_name)?;
        let dest_path = target_dir.join(rel);

        if entry.is_dir() {
            fs::create_dir_all(&dest_path)
                .map_err(|e| format!("Impossible de créer '{}' : {e}", dest_path.display()))?;
            continue;
        }

        if let Some(parent) = dest_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Impossible de créer '{}' : {e}", parent.display()))?;
        }

        let tmp_name = format!(
            "{}.mvtmp",
            dest_path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| "file".to_string())
        );
        let tmp_path = dest_path.with_file_name(tmp_name);
        let mut out = File::create(&tmp_path)
            .map_err(|e| format!("Impossible d'écrire '{}' : {e}", tmp_path.display()))?;
        let written = io::copy(&mut entry, &mut out)
            .map_err(|e| format!("Erreur extraction '{}' : {e}", dest_path.display()))?;
        drop(out);
        replace_file_with_retry(&tmp_path, &dest_path)?;
        total_bytes = total_bytes.saturating_add(written);
    }

    Ok(total_bytes)
}

pub fn copy_uninstaller_binary(source_exe: &Path, target_dir: &Path) -> Result<u64, String> {
    fs::create_dir_all(target_dir)
        .map_err(|e| format!("Impossible de créer '{}' : {e}", target_dir.display()))?;
    let dest = target_dir.join("Uninstall.exe");
    let tmp = target_dir.join("Uninstall.exe.mvtmp");
    let bytes = fs::copy(source_exe, &tmp)
        .map_err(|e| format!("Impossible de copier Uninstall.exe : {e}"))?;
    replace_file_with_retry(&tmp, &dest)?;
    Ok(bytes)
}

pub fn install_files_to_dir(
    payload_zip: &Path,
    target_dir: &Path,
    uninstaller_source: Option<&Path>,
) -> Result<u64, String> {
    let mut total = extract_payload_zip(payload_zip, target_dir)?;
    if let Some(src) = uninstaller_source {
        total = total.saturating_add(copy_uninstaller_binary(src, target_dir)?);
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::tempdir;
    use zip::write::SimpleFileOptions;

    fn make_zip(path: &Path, entries: &[(&str, &[u8])]) {
        let f = File::create(path).expect("zip create");
        let mut w = zip::ZipWriter::new(f);
        let opts = SimpleFileOptions::default();
        for (name, data) in entries {
            w.start_file(*name, opts).expect("start_file");
            w.write_all(data).expect("write");
        }
        w.finish().expect("finish");
    }

    #[test]
    fn extracts_payload_replaces_existing_and_copies_uninstaller() {
        let tmp = tempdir().expect("tempdir");
        let payload = tmp.path().join("payload.zip");
        let fake_self = tmp.path().join("setup-ui.exe");
        let install_dir = tmp.path().join("install");
        fs::create_dir_all(&install_dir).expect("mkdir");
        fs::write(install_dir.join("Malvision.exe"), b"OLD_BIN").expect("old bin");
        fs::write(&fake_self, b"UNINST_BIN").expect("fake self");

        make_zip(
            &payload,
            &[
                ("Malvision.exe", b"NEW_BIN_200"),
                ("WebView2Loader.dll", b"WV2_DLL"),
            ],
        );

        let total =
            install_files_to_dir(&payload, &install_dir, Some(&fake_self)).expect("install files");
        assert_eq!(total, (11 + 7 + 10) as u64);
        assert_eq!(
            fs::read(install_dir.join("Malvision.exe")).expect("read"),
            b"NEW_BIN_200"
        );
        assert_eq!(
            fs::read(install_dir.join("WebView2Loader.dll")).expect("read"),
            b"WV2_DLL"
        );
        assert_eq!(
            fs::read(install_dir.join("Uninstall.exe")).expect("read"),
            b"UNINST_BIN"
        );
    }

    #[test]
    fn rejects_zip_slip_payload() {
        let tmp = tempdir().expect("tempdir");
        let payload = tmp.path().join("evil.zip");
        let install_dir = tmp.path().join("install");
        make_zip(&payload, &[("../evil.txt", b"boom")]);

        let err = extract_payload_zip(&payload, &install_dir).expect_err("should reject");
        assert!(err.contains("dangereux") || err.contains("interdit"));
    }
}
