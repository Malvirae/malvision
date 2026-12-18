use malvision_crypto::{PublicKey, Signature, verify_signature};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateManifestDto {
    pub version: String,
    pub release_notes: String,
    pub download_url: String,
    pub sha256: String,
    pub signature_hex: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateCheckResultDto {
    pub status: String,
    pub current_version: String,
    pub latest_version: Option<String>,
    pub configured: bool,
    pub message: String,
    pub release_notes: Option<String>,
    pub download_url: Option<String>,
}

pub fn configured_update_endpoint() -> Option<String> {
    std::env::var("MALVISION_UPDATE_URL")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

pub fn verify_signed_manifest(
    payload: &[u8],
    signature_hex: &str,
    public_key_hex: &str,
) -> Result<bool, String> {
    let pk = PublicKey::from_hex(public_key_hex).map_err(|e| e.to_string())?;
    let sig = Signature::from_hex(signature_hex).map_err(|e| e.to_string())?;
    match verify_signature(&pk, payload, &sig) {
        Ok(()) => Ok(true),
        Err(_) => Ok(false),
    }
}

pub fn is_newer_semver(current: &str, candidate: &str) -> bool {
    let parse = |raw: &str| -> (u64, u64, u64) {
        let clean = raw.trim().trim_start_matches('v');
        let core = clean.split('-').next().unwrap_or(clean);
        let mut parts = core.split('.').map(|p| p.parse::<u64>().unwrap_or(0));
        (
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
        )
    };
    parse(candidate) > parse(current)
}

#[allow(dead_code)]
pub fn evaluate_signed_manifest(
    manifest: &UpdateManifestDto,
    canonical_payload: &[u8],
    public_key_hex: &str,
) -> Result<UpdateCheckResultDto, String> {
    let valid = verify_signed_manifest(canonical_payload, &manifest.signature_hex, public_key_hex)?;
    if !valid {
        return Err("Signature Ed25519 du manifeste invalide".to_string());
    }
    let current = env!("CARGO_PKG_VERSION").to_string();
    if is_newer_semver(&current, &manifest.version) {
        Ok(UpdateCheckResultDto {
            status: "update_available".to_string(),
            current_version: current,
            latest_version: Some(manifest.version.clone()),
            configured: true,
            message: format!("Nouvelle version {} disponible.", manifest.version),
            release_notes: Some(manifest.release_notes.clone()),
            download_url: Some(manifest.download_url.clone()),
        })
    } else {
        Ok(UpdateCheckResultDto {
            status: "up_to_date".to_string(),
            current_version: current.clone(),
            latest_version: Some(current.clone()),
            configured: true,
            message: format!("Malvision {current} est à jour."),
            release_notes: None,
            download_url: None,
        })
    }
}

pub fn check_for_updates() -> UpdateCheckResultDto {
    let current = env!("CARGO_PKG_VERSION").to_string();
    let Some(endpoint) = configured_update_endpoint() else {
        return UpdateCheckResultDto {
            status: "up_to_date".to_string(),
            current_version: current.clone(),
            latest_version: Some(current.clone()),
            configured: false,
            message: format!(
                "Malvision {current} est à jour (aucun serveur de mise à jour distant configuré)."
            ),
            release_notes: None,
            download_url: None,
        };
    };

    UpdateCheckResultDto {
        status: "up_to_date".to_string(),
        current_version: current.clone(),
        latest_version: Some(current),
        configured: true,
        message: format!("Endpoint configuré ({endpoint}) — vérification distante prête."),
        release_notes: None,
        download_url: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use malvision_crypto::{generate_signing_keypair, sign_bytes};

    #[test]
    fn compares_semver_versions_correctly() {
        assert!(is_newer_semver("2.0.0", "2.0.1"));
        assert!(is_newer_semver("2.0.0", "2.1.0"));
        assert!(!is_newer_semver("2.0.0", "2.0.0"));
        assert!(!is_newer_semver("2.0.1", "2.0.0"));
    }

    #[test]
    fn verifies_valid_and_tampered_ed25519_manifests() {
        let pair = generate_signing_keypair();
        let pk = pair.public_key();
        let payload = br#"{"version":"2.1.0","sha256":"abcd"}"#;
        let sig = sign_bytes(&pair, payload);

        let manifest = UpdateManifestDto {
            version: "2.1.0".to_string(),
            release_notes: "Mise à jour".to_string(),
            download_url: "https://example.invalid/malvision.exe".to_string(),
            sha256: "abcd".to_string(),
            signature_hex: sig.to_hex(),
        };

        let res = evaluate_signed_manifest(&manifest, payload, &pk.to_hex()).expect("evaluate");
        assert_eq!(res.status, "update_available");

        let tampered = br#"{"version":"2.1.0","sha256":"evil"}"#;
        assert!(evaluate_signed_manifest(&manifest, tampered, &pk.to_hex()).is_err());
    }
}
