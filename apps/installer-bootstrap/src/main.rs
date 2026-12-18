#![cfg_attr(not(test), windows_subsystem = "windows")]
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

mod webview2;

use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use flate2::read::GzDecoder;

const EMBEDDED_UI_GZ: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/ui_exe.gz"));
const EMBEDDED_WV2_GZ: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/wv2_dll.gz"));
const EMBEDDED_PAYLOAD_ZIP: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/payload.zip"));

fn extract_gzip_to(gz_bytes: &[u8], dest: &Path) -> Result<(), String> {
    let mut decoder = GzDecoder::new(gz_bytes);
    let mut out = File::create(dest)
        .map_err(|e| format!("Impossible de créer '{}' : {e}", dest.display()))?;
    io::copy(&mut decoder, &mut out)
        .map_err(|e| format!("Impossible de décompresser '{}' : {e}", dest.display()))?;
    Ok(())
}

pub fn build_forwarded_args<I, S>(payload_zip: &Path, incoming: I) -> Vec<String>
where
    I: IntoIterator<Item = S>,
    S: Into<String>,
{
    let mut result = vec![
        "--payload".to_string(),
        payload_zip.to_string_lossy().into_owned(),
    ];

    let args: Vec<String> = incoming.into_iter().map(Into::into).collect();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--payload" {
            i += 2;
            continue;
        }
        result.push(args[i].clone());
        i += 1;
    }
    result
}

fn cleanup_temp_dir(dir: &Path) {
    for _ in 0..10 {
        if !dir.exists() {
            return;
        }
        if fs::remove_dir_all(dir).is_ok() {
            return;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
}

fn run_bootstrap() -> Result<i32, String> {
    if !cfg!(malvision_real_payload) {
        return Err(
            "Ce binaire bootstrapper a été compilé sans payload embarqué (utilisez scripts/build-release.ps1)."
                .to_string(),
        );
    }

    if !webview2::is_webview2_installed() {
        return Err(
            "Le runtime Microsoft Edge WebView2 est requis pour installer Malvision.\n\n\
             Installez-le depuis :\n\
             https://go.microsoft.com/fwlink/p/?LinkId=2124703"
                .to_string(),
        );
    }

    let temp_dir: PathBuf =
        std::env::temp_dir().join(format!("MalvisionSetup-{}", std::process::id()));
    fs::create_dir_all(&temp_dir)
        .map_err(|e| format!("Impossible de préparer le dossier temporaire : {e}"))?;

    let ui_exe = temp_dir.join("malvision-installer-ui.exe");
    let wv2_dll = temp_dir.join("WebView2Loader.dll");
    let payload_zip = temp_dir.join("payload.zip");

    let run_result = (|| {
        extract_gzip_to(EMBEDDED_UI_GZ, &ui_exe)?;
        extract_gzip_to(EMBEDDED_WV2_GZ, &wv2_dll)?;
        fs::write(&payload_zip, EMBEDDED_PAYLOAD_ZIP)
            .map_err(|e| format!("Impossible d'extraire payload.zip : {e}"))?;

        let forwarded = build_forwarded_args(&payload_zip, std::env::args().skip(1));
        let status = Command::new(&ui_exe)
            .current_dir(&temp_dir)
            .args(&forwarded)
            .status()
            .map_err(|e| format!("Impossible de lancer l'interface d'installation : {e}"))?;

        Ok(status.code().unwrap_or(1))
    })();

    cleanup_temp_dir(&temp_dir);
    run_result
}

fn main() {
    match run_bootstrap() {
        Ok(code) => std::process::exit(code),
        Err(msg) => {
            webview2::show_error_dialog("Malvision Setup", &msg);
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forwards_cli_args_and_deduplicates_payload() {
        let payload = Path::new(r"C:\Temp\MalvisionSetup-1\payload.zip");
        let forwarded = build_forwarded_args(
            payload,
            [
                "--payload",
                "ignored.zip",
                "--update",
                "--install-dir",
                r"C:\Program Files\Malvision",
                "--wait-pid",
                "1234",
            ],
        );
        assert_eq!(
            forwarded,
            vec![
                "--payload",
                r"C:\Temp\MalvisionSetup-1\payload.zip",
                "--update",
                "--install-dir",
                r"C:\Program Files\Malvision",
                "--wait-pid",
                "1234",
            ]
        );
    }

    #[test]
    fn gzip_roundtrip_works() {
        let dir = std::env::temp_dir().join(format!("mv-boot-test-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let out = dir.join("decoded.bin");
        extract_gzip_to(EMBEDDED_UI_GZ, &out).expect("extract gzip");
        assert!(!fs::read(&out).expect("read").is_empty());
        let _ = fs::remove_dir_all(&dir);
    }
}
