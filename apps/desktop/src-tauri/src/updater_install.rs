use std::fs::{self, File};
use std::io;
use std::path::{Component, Path};

use futures_util::StreamExt;
use tauri::{AppHandle, Emitter};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use zip::ZipArchive;

use crate::commands::sessions::shutdown_and_exit_app;
use crate::state::AppState;
use crate::updater::{
    UpdaterProgressEvent, build_http_client, configured_update_endpoint, configured_update_pubkey,
    fetch_manifest_bytes, file_url_to_path, is_http_url, is_newer_semver, parse_manifest,
    resolve_asset_url, select_asset,
};
use crate::updater_verify::verify_artifact_integrity;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn calc_percent(done: u64, total: u64) -> Option<u8> {
    done.saturating_mul(100)
        .checked_div(total)
        .map(|p| p.min(100) as u8)
}

fn emit_progress(app: &AppHandle, downloaded: u64, total: u64, stage: &str) {
    let percent = calc_percent(downloaded, total).unwrap_or(
        if stage == "verifying" || stage == "installing" || stage == "relaunching" {
            100
        } else {
            0
        },
    );
    let _ = app.emit(
        "updater:progress",
        UpdaterProgressEvent {
            downloaded_bytes: downloaded,
            total_bytes: total,
            percent,
            stage: stage.to_string(),
        },
    );
}

fn sanitize_version_tag(version: &str) -> String {
    version
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == '-')
        .collect()
}

fn asset_file_name(resolved_url: &str, is_portable: bool) -> String {
    let tail = resolved_url
        .split(['/', '\\'])
        .next_back()
        .unwrap_or("")
        .split('?')
        .next()
        .unwrap_or("")
        .trim();
    if !tail.is_empty() && (tail.ends_with(".exe") || tail.ends_with(".zip")) {
        tail.to_string()
    } else if is_portable {
        "malvision-portable-update.zip".to_string()
    } else {
        "Malvision-Setup.exe".to_string()
    }
}

async fn download_to_file(
    app: &AppHandle,
    resolved_url: &str,
    dest_path: &Path,
    hint_size: u64,
) -> Result<u64, String> {
    if is_http_url(resolved_url) {
        let client = build_http_client(300)?;
        let resp = client
            .get(resolved_url)
            .send()
            .await
            .map_err(|e| format!("Échec téléchargement de la mise à jour : {e}"))?;
        if !resp.status().is_success() {
            return Err(format!(
                "Téléchargement refusé par le serveur : HTTP {}",
                resp.status()
            ));
        }

        let total = resp.content_length().unwrap_or(hint_size);
        let mut file = tokio::fs::File::create(dest_path)
            .await
            .map_err(|e| format!("Impossible de créer '{}' : {e}", dest_path.display()))?;
        let mut stream = resp.bytes_stream();
        let mut downloaded: u64 = 0;
        let mut last_pct: u8 = 255;

        while let Some(chunk) = stream.next().await {
            let bytes = chunk.map_err(|e| format!("Téléchargement interrompu : {e}"))?;
            file.write_all(&bytes)
                .await
                .map_err(|e| format!("Erreur d'écriture disque : {e}"))?;
            downloaded = downloaded.saturating_add(bytes.len() as u64);
            let pct = calc_percent(downloaded, total).unwrap_or(0);
            if pct != last_pct {
                last_pct = pct;
                emit_progress(app, downloaded, total, "downloading");
            }
        }
        file.flush()
            .await
            .map_err(|e| format!("Erreur finalisation téléchargement : {e}"))?;
        return Ok(downloaded);
    }

    let src_path = file_url_to_path(resolved_url)?;
    let mut src = tokio::fs::File::open(&src_path)
        .await
        .map_err(|e| format!("Impossible d'ouvrir '{}' : {e}", src_path.display()))?;
    let total = src.metadata().await.map(|m| m.len()).unwrap_or(hint_size);
    let mut dst = tokio::fs::File::create(dest_path)
        .await
        .map_err(|e| format!("Impossible de créer '{}' : {e}", dest_path.display()))?;

    let mut buf = vec![0u8; 64 * 1024];
    let mut copied: u64 = 0;
    let mut last_pct: u8 = 255;
    loop {
        let n = src
            .read(&mut buf)
            .await
            .map_err(|e| format!("Erreur lecture partage réseau : {e}"))?;
        if n == 0 {
            break;
        }
        dst.write_all(&buf[..n])
            .await
            .map_err(|e| format!("Erreur écriture disque : {e}"))?;
        copied = copied.saturating_add(n as u64);
        let pct = calc_percent(copied, total).unwrap_or(0);
        if pct != last_pct {
            last_pct = pct;
            emit_progress(app, copied, total, "downloading");
        }
    }
    dst.flush()
        .await
        .map_err(|e| format!("Erreur finalisation copie : {e}"))?;
    Ok(copied)
}

#[cfg(windows)]
fn launch_setup_with_uac(setup_exe: &Path, install_dir: &Path, pid: u32) -> Result<(), String> {
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    use windows::core::{PCWSTR, w};

    let to_wide = |s: &str| -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() };
    let clean_dir = install_dir
        .to_string_lossy()
        .trim_end_matches('\\')
        .to_string();
    let params = format!("--update --install-dir \"{clean_dir}\" --wait-pid {pid}");

    let exe_w = to_wide(&setup_exe.to_string_lossy());
    let params_w = to_wide(&params);
    let dir_w = setup_exe
        .parent()
        .map(|p| to_wide(&p.to_string_lossy()))
        .unwrap_or_else(|| to_wide("."));

    let hinst = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            PCWSTR(exe_w.as_ptr()),
            PCWSTR(params_w.as_ptr()),
            PCWSTR(dir_w.as_ptr()),
            SW_SHOWNORMAL,
        )
    };
    if (hinst.0 as isize) <= 32 {
        return Err(format!(
            "Impossible de lancer l'installeur (élévation annulée ou code {}).",
            hinst.0 as isize
        ));
    }
    Ok(())
}

#[cfg(not(windows))]
fn launch_setup_with_uac(_setup_exe: &Path, _install_dir: &Path, _pid: u32) -> Result<(), String> {
    Err("Mise à jour Windows non disponible sur cet OS.".to_string())
}

fn extract_portable_binaries(zip_path: &Path, extract_dir: &Path) -> Result<Vec<String>, String> {
    fs::create_dir_all(extract_dir)
        .map_err(|e| format!("Impossible de créer '{}' : {e}", extract_dir.display()))?;
    let file = File::open(zip_path)
        .map_err(|e| format!("Impossible d'ouvrir l'archive portable : {e}"))?;
    let mut archive =
        ZipArchive::new(file).map_err(|e| format!("Archive portable invalide : {e}"))?;

    let mut extracted = Vec::new();
    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| format!("Erreur lecture entrée ZIP #{i} : {e}"))?;
        if entry.is_dir() {
            continue;
        }
        let entry_name = entry
            .name()
            .map_err(|e| format!("Nom d'entrée ZIP #{i} invalide : {e}"))?;
        let path = Path::new(entry_name.as_ref());
        if path
            .components()
            .any(|c| matches!(c, Component::ParentDir | Component::RootDir))
        {
            return Err("Archive portable refusée (chemin invalide).".to_string());
        }
        let Some(fname) = path.file_name().map(|n| n.to_string_lossy().into_owned()) else {
            continue;
        };
        let lower = fname.to_ascii_lowercase();
        let is_binary = lower == "malvision.exe" || lower.ends_with(".dll");
        if !is_binary {
            continue;
        }

        let dest = extract_dir.join(&fname);
        let mut out =
            File::create(&dest).map_err(|e| format!("Impossible d'extraire '{fname}' : {e}"))?;
        io::copy(&mut entry, &mut out).map_err(|e| format!("Erreur extraction '{fname}' : {e}"))?;
        extracted.push(fname);
    }

    if !extracted
        .iter()
        .any(|n| n.eq_ignore_ascii_case("malvision.exe"))
    {
        return Err("Archive portable invalide : Malvision.exe introuvable.".to_string());
    }
    if !extracted
        .iter()
        .any(|n| n.eq_ignore_ascii_case("webview2loader.dll"))
    {
        return Err("Archive portable invalide : WebView2Loader.dll introuvable.".to_string());
    }
    Ok(extracted)
}

#[cfg(windows)]
fn launch_portable_replacer(
    ota_root: &Path,
    extract_dir: &Path,
    target_dir: &Path,
    exe_name: &str,
    pid: u32,
) -> Result<(), String> {
    let esc = |p: &Path| p.to_string_lossy().replace('\'', "''");
    let exe_esc = exe_name.replace('\'', "''");
    let script = format!(
        "$ErrorActionPreference='SilentlyContinue'\n\
         for($i=0;$i -lt 60;$i++){{ if(-not (Get-Process -Id {pid} -ErrorAction SilentlyContinue)){{ break }}; Start-Sleep -Milliseconds 250 }}\n\
         Start-Sleep -Milliseconds 300\n\
         Get-ChildItem -LiteralPath '{ext}' -File | ForEach-Object {{\n\
           Copy-Item -LiteralPath $_.FullName -Destination (Join-Path '{tgt}' $_.Name) -Force\n\
         }}\n\
         Start-Process -FilePath (Join-Path '{tgt}' '{exe}') -WorkingDirectory '{tgt}'\n\
         Start-Sleep -Milliseconds 500\n\
         Remove-Item -LiteralPath '{root}' -Recurse -Force\n",
        ext = esc(extract_dir),
        tgt = esc(target_dir),
        exe = exe_esc,
        root = esc(ota_root),
    );
    let script_path = ota_root.join("apply-portable-update.ps1");
    fs::write(&script_path, script)
        .map_err(|e| format!("Impossible d'écrire le script de mise à jour portable : {e}"))?;

    std::process::Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
        ])
        .arg(&script_path)
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| format!("Impossible de lancer la mise à jour portable : {e}"))?;
    Ok(())
}

#[cfg(not(windows))]
fn launch_portable_replacer(
    _ota_root: &Path,
    _extract_dir: &Path,
    _target_dir: &Path,
    _exe_name: &str,
    _pid: u32,
) -> Result<(), String> {
    Err("Mise à jour portable Windows non disponible sur cet OS.".to_string())
}

pub async fn download_and_install_update(
    app: AppHandle,
    state: &AppState,
    feed_override: Option<String>,
) -> Result<(), String> {
    let settings_url = state.lock_settings()?.update_feed_url.clone();
    let feed = configured_update_endpoint(feed_override.as_deref().unwrap_or(&settings_url))
        .ok_or_else(|| "Aucune source de mise à jour configurée.".to_string())?;

    let raw = fetch_manifest_bytes(&feed).await?;
    let manifest = parse_manifest(&raw)?;
    let current = env!("CARGO_PKG_VERSION");
    if !is_newer_semver(current, &manifest.version) {
        return Err(format!("Malvision {current} est déjà à jour."));
    }

    let (asset, is_portable_asset) = select_asset(&manifest, state.is_portable)?;
    let resolved_url = resolve_asset_url(&feed, &asset.url)?;
    let ota_dir = std::env::temp_dir().join(format!(
        "malvision-ota-{}",
        sanitize_version_tag(&manifest.version)
    ));
    let _ = fs::remove_dir_all(&ota_dir);
    fs::create_dir_all(&ota_dir)
        .map_err(|e| format!("Impossible de créer le dossier temporaire OTA : {e}"))?;

    let dest_file = ota_dir.join(asset_file_name(&resolved_url, is_portable_asset));
    emit_progress(&app, 0, asset.size, "downloading");
    if let Err(err) = download_to_file(&app, &resolved_url, &dest_file, asset.size).await {
        let _ = fs::remove_dir_all(&ota_dir);
        return Err(err);
    }

    emit_progress(&app, asset.size, asset.size, "verifying");
    let expected_sha = asset.sha256.clone();
    let expected_sig = asset.signature_ed25519.clone();
    let pubkey = configured_update_pubkey();
    let verify_path = dest_file.clone();
    let verify_res = tokio::task::spawn_blocking(move || {
        verify_artifact_integrity(
            &verify_path,
            &expected_sha,
            expected_sig.as_deref(),
            pubkey.as_deref(),
        )
    })
    .await
    .map_err(|e| format!("Vérification interrompue : {e}"))?;

    if let Err(err) = verify_res {
        let _ = fs::remove_dir_all(&ota_dir);
        return Err(err);
    }

    emit_progress(&app, asset.size, asset.size, "installing");
    let current_exe =
        std::env::current_exe().map_err(|e| format!("Chemin exécutable introuvable : {e}"))?;
    let exe_dir = current_exe
        .parent()
        .ok_or_else(|| "Dossier d'application introuvable.".to_string())?;
    let pid = std::process::id();

    if is_portable_asset {
        let extract_dir = ota_dir.join("extract");
        let zip_clone = dest_file.clone();
        let ext_clone = extract_dir.clone();
        tokio::task::spawn_blocking(move || extract_portable_binaries(&zip_clone, &ext_clone))
            .await
            .map_err(|e| format!("Extraction interrompue : {e}"))??;
        let exe_name = current_exe
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Malvision.exe".to_string());
        launch_portable_replacer(&ota_dir, &extract_dir, exe_dir, &exe_name, pid)?;
    } else {
        launch_setup_with_uac(&dest_file, exe_dir, pid)?;
    }

    emit_progress(&app, asset.size, asset.size, "relaunching");
    tokio::time::sleep(std::time::Duration::from_millis(160)).await;
    shutdown_and_exit_app(&app, state);
    Ok(())
}
