use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::updater_verify::{extract_sha256_from_sums, parse_github_digest};

pub const DEFAULT_GITHUB_REPO: &str = "Malvirae/malvision";

pub fn github_repo() -> &'static str {
    option_env!("MALVISION_GITHUB_REPO")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(DEFAULT_GITHUB_REPO)
}

pub fn github_releases_page_url() -> String {
    format!("https://github.com/{}/releases", github_repo())
}

#[derive(Debug, Clone, Deserialize)]
pub struct GithubAsset {
    pub name: String,
    pub browser_download_url: String,
    pub size: u64,
    #[serde(default)]
    pub digest: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GithubRelease {
    pub tag_name: String,
    #[serde(default)]
    pub body: Option<String>,
    pub html_url: String,
    #[serde(default)]
    pub published_at: Option<String>,
    #[serde(default)]
    pub draft: bool,
    #[serde(default)]
    pub prerelease: bool,
    #[serde(default)]
    pub assets: Vec<GithubAsset>,
}

#[derive(Debug, Clone)]
pub struct SelectedRelease {
    pub version_str: String,
    pub semver: (u64, u64, u64),
    pub pub_date: Option<String>,
    pub notes: String,
    pub html_url: String,
    pub asset: GithubAsset,
    pub sums_asset: Option<GithubAsset>,
    pub is_portable_asset: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateCheckResultDto {
    pub status: String,
    pub current_version: String,
    pub latest_version: Option<String>,
    pub pub_date: Option<String>,
    pub message: String,
    pub release_notes: Option<String>,
    pub html_url: String,
    pub download_url: Option<String>,
    pub asset_name: Option<String>,
    pub asset_size: Option<u64>,
    pub is_portable_asset: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdaterProgressEvent {
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub percent: u8,
    pub stage: String,
}

pub fn parse_semver(raw: &str) -> Option<(u64, u64, u64)> {
    let clean = raw.trim().trim_start_matches(['v', 'V']);
    let core = clean.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next()?.parse::<u64>().ok()?;
    let patch = parts.next()?.parse::<u64>().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

pub fn is_newer_semver(current: &str, candidate: &str) -> bool {
    match (parse_semver(current), parse_semver(candidate)) {
        (Some(cur), Some(cand)) => cand > cur,
        _ => false,
    }
}

/// Sélectionne la release GitHub v2+ publiée la plus récente contenant l'asset
/// adapté au mode courant (`-Setup.exe` ou `-portable.zip`).
/// Ignore strictement les `v1.x.y`, brouillons (`draft`) et pré-versions (`prerelease`).
pub fn select_latest_v2_release(
    releases: &[GithubRelease],
    is_portable: bool,
) -> Option<SelectedRelease> {
    let suffix = if is_portable {
        "-portable.zip"
    } else {
        "-setup.exe"
    };

    let mut best: Option<SelectedRelease> = None;
    for rel in releases {
        if rel.draft || rel.prerelease {
            continue;
        }
        let Some(semver) = parse_semver(&rel.tag_name) else {
            continue;
        };
        if semver.0 < 2 {
            continue;
        }
        let Some(asset) = rel
            .assets
            .iter()
            .find(|a| a.name.to_ascii_lowercase().ends_with(suffix))
        else {
            continue;
        };
        let sums_asset = rel
            .assets
            .iter()
            .find(|a| a.name.eq_ignore_ascii_case("SHA256SUMS.txt"))
            .cloned();

        let is_better = match &best {
            None => true,
            Some(prev) => semver > prev.semver,
        };
        if is_better {
            best = Some(SelectedRelease {
                version_str: format!("{}.{}.{}", semver.0, semver.1, semver.2),
                semver,
                pub_date: rel.published_at.clone(),
                notes: rel.body.clone().unwrap_or_default(),
                html_url: rel.html_url.clone(),
                asset: asset.clone(),
                sums_asset,
                is_portable_asset: is_portable,
            });
        }
    }
    best
}

pub fn build_http_client(timeout_secs: u64) -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(timeout_secs))
        .user_agent(format!("Malvision/{}", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|e| format!("Impossible d'initialiser le client HTTP : {e}"))
}

pub async fn fetch_github_releases() -> Result<Vec<GithubRelease>, String> {
    let url = format!(
        "https://api.github.com/repos/{}/releases?per_page=30",
        github_repo()
    );
    let client = build_http_client(15)?;
    let resp = client
        .get(&url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| format!("Impossible de contacter GitHub Releases : {e}"))?;

    if !resp.status().is_success() {
        return Err(format!(
            "Réponse inattendue de GitHub Releases : HTTP {}",
            resp.status()
        ));
    }

    resp.json::<Vec<GithubRelease>>()
        .await
        .map_err(|e| format!("Réponse GitHub Releases invalide : {e}"))
}

/// Récupère l'empreinte SHA-256 attendue depuis `asset.digest` GitHub,
/// avec repli automatique sur l'asset `SHA256SUMS.txt` de la même release.
pub async fn resolve_expected_sha256(selected: &SelectedRelease) -> Result<String, String> {
    if let Some(hash) = parse_github_digest(selected.asset.digest.as_deref()) {
        return Ok(hash);
    }

    let Some(sums_asset) = &selected.sums_asset else {
        return Err(
            "Empreinte SHA-256 introuvable (ni digest GitHub ni SHA256SUMS.txt).".to_string(),
        );
    };
    if !sums_asset
        .browser_download_url
        .to_ascii_lowercase()
        .starts_with("https://")
    {
        return Err("URL SHA256SUMS.txt non sécurisée (HTTPS requis).".to_string());
    }

    let client = build_http_client(15)?;
    let resp = client
        .get(&sums_asset.browser_download_url)
        .send()
        .await
        .map_err(|e| format!("Impossible de télécharger SHA256SUMS.txt : {e}"))?;
    if !resp.status().is_success() {
        return Err(format!(
            "Téléchargement SHA256SUMS.txt refusé : HTTP {}",
            resp.status()
        ));
    }
    let text = resp
        .text()
        .await
        .map_err(|e| format!("Lecture SHA256SUMS.txt impossible : {e}"))?;

    extract_sha256_from_sums(&text, &selected.asset.name).ok_or_else(|| {
        format!(
            "Empreinte SHA-256 de '{}' absente de SHA256SUMS.txt.",
            selected.asset.name
        )
    })
}

pub async fn check_for_updates(is_portable: bool) -> Result<UpdateCheckResultDto, String> {
    let current = env!("CARGO_PKG_VERSION").to_string();
    let releases = fetch_github_releases().await?;
    let selected = select_latest_v2_release(&releases, is_portable);

    let Some(rel) = selected else {
        return Ok(UpdateCheckResultDto {
            status: "up_to_date".to_string(),
            current_version: current.clone(),
            latest_version: Some(current.clone()),
            pub_date: None,
            message: format!("Vous utilisez déjà la dernière version ({current})."),
            release_notes: None,
            html_url: github_releases_page_url(),
            download_url: None,
            asset_name: None,
            asset_size: None,
            is_portable_asset: is_portable,
        });
    };

    if !is_newer_semver(&current, &rel.version_str) {
        return Ok(UpdateCheckResultDto {
            status: "up_to_date".to_string(),
            current_version: current.clone(),
            latest_version: Some(rel.version_str),
            pub_date: rel.pub_date,
            message: format!("Vous utilisez déjà la dernière version ({current})."),
            release_notes: None,
            html_url: rel.html_url,
            download_url: None,
            asset_name: None,
            asset_size: None,
            is_portable_asset: is_portable,
        });
    }

    Ok(UpdateCheckResultDto {
        status: "update_available".to_string(),
        current_version: current,
        latest_version: Some(rel.version_str.clone()),
        pub_date: rel.pub_date,
        message: format!("Nouvelle version {} disponible.", rel.version_str),
        release_notes: Some(rel.notes),
        html_url: rel.html_url,
        download_url: Some(rel.asset.browser_download_url),
        asset_name: Some(rel.asset.name),
        asset_size: Some(rel.asset.size),
        is_portable_asset: rel.is_portable_asset,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_semver_strictly() {
        assert!(is_newer_semver("2.0.0", "2.0.1"));
        assert!(is_newer_semver("2.0.0", "v2.1.0"));
        assert!(is_newer_semver("2.2.0", "2.10.0"));
        assert!(!is_newer_semver("2.0.0", "2.0.0"));
        assert!(!is_newer_semver("2.0.1", "2.0.0"));
        assert!(!is_newer_semver("2.0.0", "1.9.9"));
        assert_eq!(parse_semver("v2.0.1"), Some((2, 0, 1)));
        assert_eq!(parse_semver("bad"), None);
    }

    #[test]
    fn selects_only_latest_published_v2_release_and_matching_asset() {
        let sha_setup = "aa".repeat(32);
        let sha_port = "bb".repeat(32);
        let json = format!(
            r#"[
              {{"tag_name":"v1.0.11","draft":false,"prerelease":false,"html_url":"https://github.com/Malvirae/malvision/releases/tag/v1.0.11","assets":[{{"name":"Malvision.exe","browser_download_url":"https://example/v1.exe","size":10}}]}},
              {{"tag_name":"v2.0.0","draft":false,"prerelease":false,"html_url":"https://github.com/Malvirae/malvision/releases/tag/v2.0.0","assets":[{{"name":"Malvision-2.0.0-Setup.exe","browser_download_url":"https://example/200.exe","size":20}}]}},
              {{"tag_name":"v2.1.0","draft":true,"prerelease":false,"html_url":"https://github.com/Malvirae/malvision/releases/tag/v2.1.0","assets":[{{"name":"Malvision-2.1.0-Setup.exe","browser_download_url":"https://example/210.exe","size":30}}]}},
              {{"tag_name":"v2.2.0","draft":false,"prerelease":true,"html_url":"https://github.com/Malvirae/malvision/releases/tag/v2.2.0","assets":[{{"name":"Malvision-2.2.0-Setup.exe","browser_download_url":"https://example/220.exe","size":35}}]}},
              {{"tag_name":"v2.0.1","published_at":"2026-12-25T10:00:00Z","body":"Notes 2.0.1","draft":false,"prerelease":false,"html_url":"https://github.com/Malvirae/malvision/releases/tag/v2.0.1","assets":[
                {{"name":"Malvision-2.0.1-Setup.exe","browser_download_url":"https://github.com/Malvirae/malvision/releases/download/v2.0.1/Malvision-2.0.1-Setup.exe","size":27000000,"digest":"sha256:{sha_setup}"}},
                {{"name":"Malvision-2.0.1-win-x64-portable.zip","browser_download_url":"https://github.com/Malvirae/malvision/releases/download/v2.0.1/Malvision-2.0.1-win-x64-portable.zip","size":17000000,"digest":"sha256:{sha_port}"}},
                {{"name":"SHA256SUMS.txt","browser_download_url":"https://github.com/Malvirae/malvision/releases/download/v2.0.1/SHA256SUMS.txt","size":300}}
              ]}}
            ]"#
        );

        let releases: Vec<GithubRelease> = serde_json::from_str(&json).expect("parse releases");

        let setup_rel = select_latest_v2_release(&releases, false).expect("setup release");
        assert_eq!(setup_rel.version_str, "2.0.1");
        assert_eq!(setup_rel.asset.name, "Malvision-2.0.1-Setup.exe");
        assert_eq!(
            parse_github_digest(setup_rel.asset.digest.as_deref()),
            Some(sha_setup)
        );
        assert!(setup_rel.sums_asset.is_some());

        let port_rel = select_latest_v2_release(&releases, true).expect("portable release");
        assert_eq!(port_rel.version_str, "2.0.1");
        assert_eq!(port_rel.asset.name, "Malvision-2.0.1-win-x64-portable.zip");
        assert_eq!(
            parse_github_digest(port_rel.asset.digest.as_deref()),
            Some(sha_port)
        );
    }
}
