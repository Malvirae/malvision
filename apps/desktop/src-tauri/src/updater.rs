use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use url::Url;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReleaseAsset {
    pub url: String,
    pub sha256: String,
    pub size: u64,
    #[serde(default)]
    pub signature_ed25519: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReleaseManifest {
    pub version: String,
    #[serde(default)]
    pub pub_date: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub setup: Option<ReleaseAsset>,
    #[serde(default)]
    pub portable: Option<ReleaseAsset>,
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateCheckResultDto {
    pub status: String,
    pub current_version: String,
    pub latest_version: Option<String>,
    pub pub_date: Option<String>,
    pub configured: bool,
    pub message: String,
    pub release_notes: Option<String>,
    pub download_url: Option<String>,
    pub asset_sha256: Option<String>,
    pub asset_size: Option<u64>,
    pub asset_signature_ed25519: Option<String>,
    pub is_portable_asset: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdaterProgressEvent {
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub percent: u8,
    pub stage: String,
}

pub fn configured_update_endpoint(settings_url: &str) -> Option<String> {
    let trimmed = settings_url.trim();
    if !trimmed.is_empty() {
        return Some(trimmed.to_string());
    }
    std::env::var("MALVISION_UPDATE_URL")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

pub fn configured_update_pubkey() -> Option<String> {
    option_env!("MALVISION_UPDATE_PUBKEY")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .or_else(|| {
            std::env::var("MALVISION_UPDATE_PUBKEY")
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        })
}

pub fn is_newer_semver(current: &str, candidate: &str) -> bool {
    let parse = |raw: &str| -> (u64, u64, u64) {
        let clean = raw.trim().trim_start_matches('v').trim_start_matches('V');
        let core = clean.split(['-', '+']).next().unwrap_or(clean);
        let mut parts = core.split('.').map(|p| p.parse::<u64>().unwrap_or(0));
        (
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
        )
    };
    parse(candidate) > parse(current)
}

pub fn is_http_url(source: &str) -> bool {
    let lower = source.trim().to_ascii_lowercase();
    lower.starts_with("https://") || lower.starts_with("http://")
}

pub fn file_url_to_path(source: &str) -> Result<PathBuf, String> {
    let trimmed = source.trim();
    if trimmed.to_ascii_lowercase().starts_with("file://") {
        let parsed = Url::parse(trimmed).map_err(|e| format!("URL file:// invalide : {e}"))?;
        parsed
            .to_file_path()
            .map_err(|()| format!("Chemin local impossible à extraire depuis : {trimmed}"))
    } else {
        Ok(PathBuf::from(trimmed))
    }
}

pub fn resolve_asset_url(feed_source: &str, asset_url: &str) -> Result<String, String> {
    let feed = feed_source.trim();
    let asset = asset_url.trim();
    if asset.is_empty() {
        return Err("URL d'artefact vide dans le manifeste.".to_string());
    }

    let asset_lower = asset.to_ascii_lowercase();
    if asset_lower.starts_with("https://")
        || asset_lower.starts_with("http://")
        || asset_lower.starts_with("file://")
        || asset.starts_with(r"\\")
        || Path::new(asset).is_absolute()
    {
        return Ok(asset.to_string());
    }

    if is_http_url(feed) {
        let base = Url::parse(feed).map_err(|e| format!("URL du flux invalide : {e}"))?;
        let joined = base
            .join(asset)
            .map_err(|e| format!("Impossible de résoudre l'URL relative '{asset}' : {e}"))?;
        return Ok(joined.to_string());
    }

    let feed_path = file_url_to_path(feed)?;
    let parent = feed_path
        .parent()
        .ok_or_else(|| format!("Dossier parent introuvable pour '{feed}'"))?;
    let sep = if parent.to_string_lossy().contains('\\') || cfg!(windows) {
        '\\'
    } else {
        '/'
    };
    let clean_asset = asset.replace('/', &sep.to_string());
    let base_str = parent.to_string_lossy();
    let base_trimmed = base_str.trim_end_matches(['\\', '/']);
    let rel_trimmed = clean_asset.trim_start_matches(['\\', '/']);
    Ok(format!("{base_trimmed}{sep}{rel_trimmed}"))
}

pub fn parse_manifest(bytes: &[u8]) -> Result<ReleaseManifest, String> {
    let clean = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    let manifest: ReleaseManifest = serde_json::from_slice(clean)
        .map_err(|e| format!("Manifeste latest.json invalide : {e}"))?;
    if manifest.version.trim().is_empty() {
        return Err("Champ 'version' manquant dans latest.json.".to_string());
    }
    Ok(manifest)
}

pub fn select_asset(
    manifest: &ReleaseManifest,
    is_portable: bool,
) -> Result<(&ReleaseAsset, bool), String> {
    if is_portable {
        manifest
            .portable
            .as_ref()
            .map(|a| (a, true))
            .ok_or_else(|| "Aucun artefact portable défini dans latest.json.".to_string())
    } else {
        manifest
            .setup
            .as_ref()
            .map(|a| (a, false))
            .ok_or_else(|| "Aucun installeur Setup défini dans latest.json.".to_string())
    }
}

pub fn build_http_client(timeout_secs: u64) -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(timeout_secs))
        .user_agent(format!("Malvision/{}", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|e| format!("Impossible d'initialiser le client HTTP : {e}"))
}

pub async fn fetch_manifest_bytes(feed_source: &str) -> Result<Vec<u8>, String> {
    if is_http_url(feed_source) {
        let client = build_http_client(15)?;
        let resp = client
            .get(feed_source.trim())
            .send()
            .await
            .map_err(|e| format!("Impossible de joindre la source de mise à jour : {e}"))?;
        if !resp.status().is_success() {
            return Err(format!(
                "Réponse HTTP inattendue du serveur de mise à jour : {}",
                resp.status()
            ));
        }
        resp.bytes()
            .await
            .map(|b| b.to_vec())
            .map_err(|e| format!("Impossible de lire latest.json : {e}"))
    } else {
        let path = file_url_to_path(feed_source)?;
        tokio::fs::read(&path)
            .await
            .map_err(|e| format!("Impossible de lire '{}' : {e}", path.display()))
    }
}

pub async fn check_for_updates(
    feed_source: Option<&str>,
    is_portable: bool,
) -> Result<UpdateCheckResultDto, String> {
    let current = env!("CARGO_PKG_VERSION").to_string();
    let Some(endpoint) = feed_source
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
    else {
        return Ok(UpdateCheckResultDto {
            status: "not_configured".to_string(),
            current_version: current.clone(),
            latest_version: Some(current),
            pub_date: None,
            configured: false,
            message:
                "Aucune source de mise à jour configurée (URL HTTPS ou partage réseau latest.json)."
                    .to_string(),
            release_notes: None,
            download_url: None,
            asset_sha256: None,
            asset_size: None,
            asset_signature_ed25519: None,
            is_portable_asset: is_portable,
        });
    };

    let raw = fetch_manifest_bytes(&endpoint).await?;
    let manifest = parse_manifest(&raw)?;
    if !is_newer_semver(&current, &manifest.version) {
        return Ok(UpdateCheckResultDto {
            status: "up_to_date".to_string(),
            current_version: current.clone(),
            latest_version: Some(manifest.version),
            pub_date: if manifest.pub_date.is_empty() {
                None
            } else {
                Some(manifest.pub_date)
            },
            configured: true,
            message: format!("Vous utilisez déjà la dernière version ({current})."),
            release_notes: None,
            download_url: None,
            asset_sha256: None,
            asset_size: None,
            asset_signature_ed25519: None,
            is_portable_asset: is_portable,
        });
    }

    let (asset, used_portable) = select_asset(&manifest, is_portable)?;
    let resolved_url = resolve_asset_url(&endpoint, &asset.url)?;
    let asset_sha256 = asset.sha256.clone();
    let asset_size = asset.size;
    let asset_signature_ed25519 = asset.signature_ed25519.clone();
    Ok(UpdateCheckResultDto {
        status: "update_available".to_string(),
        current_version: current,
        latest_version: Some(manifest.version.clone()),
        pub_date: if manifest.pub_date.is_empty() {
            None
        } else {
            Some(manifest.pub_date)
        },
        configured: true,
        message: format!("Nouvelle version {} disponible.", manifest.version),
        release_notes: Some(manifest.notes),
        download_url: Some(resolved_url),
        asset_sha256: Some(asset_sha256),
        asset_size: Some(asset_size),
        asset_signature_ed25519,
        is_portable_asset: used_portable,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_semver_versions_strictly() {
        assert!(is_newer_semver("2.0.0", "2.0.1"));
        assert!(is_newer_semver("2.0.0", "v2.1.0"));
        assert!(is_newer_semver("2.2.0", "2.10.0"));
        assert!(!is_newer_semver("2.0.0", "2.0.0"));
        assert!(!is_newer_semver("2.0.1", "2.0.0"));
        assert!(!is_newer_semver("2.0.0", "1.9.9"));
    }

    #[test]
    fn resolves_relative_urls_for_https_unc_and_local_paths() {
        let https = resolve_asset_url(
            "https://cdn.example.invalid/releases/latest.json",
            "Malvision-2.1.0-Setup.exe",
        )
        .expect("https");
        assert_eq!(
            https,
            "https://cdn.example.invalid/releases/Malvision-2.1.0-Setup.exe"
        );

        let unc = resolve_asset_url(
            r"\\nas01\it\malvision\latest.json",
            "Malvision-2.1.0-Setup.exe",
        )
        .expect("unc");
        assert_eq!(unc, r"\\nas01\it\malvision\Malvision-2.1.0-Setup.exe");

        let local = resolve_asset_url(
            r"C:\Updates\Malvision\latest.json",
            "Malvision-2.1.0-win-x64-portable.zip",
        )
        .expect("local");
        assert_eq!(
            local,
            r"C:\Updates\Malvision\Malvision-2.1.0-win-x64-portable.zip"
        );

        let abs = resolve_asset_url(
            "https://cdn.example.invalid/latest.json",
            "https://mirror.example.invalid/setup.exe",
        )
        .expect("abs");
        assert_eq!(abs, "https://mirror.example.invalid/setup.exe");
    }

    #[test]
    fn parses_latest_json_manifest() {
        let json = br#"{
          "version": "2.1.0",
          "pub_date": "2026-12-20T12:00:00Z",
          "notes": "Correctifs OTA",
          "setup": { "url": "Malvision-2.1.0-Setup.exe", "sha256": "00", "size": 100, "signature_ed25519": null },
          "portable": { "url": "Malvision-2.1.0-win-x64-portable.zip", "sha256": "11", "size": 90, "signature_ed25519": null }
        }"#;
        let parsed = parse_manifest(json).expect("manifest");
        assert_eq!(parsed.version, "2.1.0");
        assert!(select_asset(&parsed, false).is_ok());
        assert!(select_asset(&parsed, true).is_ok());
    }
}
