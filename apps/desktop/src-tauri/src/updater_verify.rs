use std::fs::File;
use std::io::Read;
use std::path::Path;

use malvision_crypto::{PublicKey, Signature, sha256_file, verify_signature};

fn parse_ed25519_signature(raw: &str) -> Result<Signature, String> {
    let trimmed = raw.trim();
    if trimmed.len() == 128 && trimmed.bytes().all(|b| b.is_ascii_hexdigit()) {
        Signature::from_hex(trimmed).map_err(|e| format!("Signature Ed25519 hex invalide : {e}"))
    } else {
        Signature::from_base64(trimmed)
            .map_err(|e| format!("Signature Ed25519 base64 invalide : {e}"))
    }
}

fn parse_ed25519_pubkey(raw: &str) -> Result<PublicKey, String> {
    let trimmed = raw.trim();
    if trimmed.len() == 64 && trimmed.bytes().all(|b| b.is_ascii_hexdigit()) {
        PublicKey::from_hex(trimmed).map_err(|e| format!("Clé publique Ed25519 hex invalide : {e}"))
    } else {
        PublicKey::from_base64(trimmed)
            .map_err(|e| format!("Clé publique Ed25519 base64 invalide : {e}"))
    }
}

pub fn verify_artifact_integrity(
    file_path: &Path,
    expected_sha256: &str,
    signature_ed25519: Option<&str>,
    pubkey_opt: Option<&str>,
) -> Result<(), String> {
    let expected = expected_sha256.trim().to_ascii_lowercase();
    if expected.len() != 64 || !expected.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Empreinte SHA-256 attendue absente ou invalide dans latest.json.".to_string());
    }

    let actual = sha256_file(file_path).map_err(|e| format!("Erreur calcul SHA-256 : {e}"))?;
    if actual != expected {
        return Err(format!(
            "Vérification SHA-256 échouée (attendu {expected}, obtenu {actual})."
        ));
    }

    let sig_clean = signature_ed25519.map(str::trim).filter(|s| !s.is_empty());

    if let Some(pubkey_raw) = pubkey_opt.map(str::trim).filter(|s| !s.is_empty()) {
        let sig_raw = sig_clean.ok_or_else(|| {
            "Signature Ed25519 obligatoire manquante pour cette mise à jour.".to_string()
        })?;
        let pk = parse_ed25519_pubkey(pubkey_raw)?;
        let sig = parse_ed25519_signature(sig_raw)?;
        let mut bytes = Vec::new();
        File::open(file_path)
            .map_err(|e| format!("Impossible de relire l'artefact pour Ed25519 : {e}"))?
            .read_to_end(&mut bytes)
            .map_err(|e| format!("Erreur lecture artefact pour Ed25519 : {e}"))?;
        verify_signature(&pk, &bytes, &sig)
            .map_err(|_| "Signature Ed25519 invalide — mise à jour refusée.".to_string())?;
    } else if let Some(sig_raw) = sig_clean {
        let _ = parse_ed25519_signature(sig_raw)?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use malvision_crypto::{generate_signing_keypair, sha256_bytes, sign_bytes};
    use tempfile::tempdir;

    #[test]
    fn verifies_sha256_and_ed25519_integrity() {
        let dir = tempdir().expect("tempdir");
        let file = dir.path().join("pkg.bin");
        let payload = b"MALVISION_UPDATE_BINARY_CONTENT";
        std::fs::write(&file, payload).expect("write");
        let good_sha = sha256_bytes(payload);
        let pair = generate_signing_keypair();
        let sig_hex = sign_bytes(&pair, payload).to_hex();
        let pk_hex = pair.public_key().to_hex();

        assert!(verify_artifact_integrity(&file, &good_sha, Some(&sig_hex), Some(&pk_hex)).is_ok());
        assert!(
            verify_artifact_integrity(&file, &"a".repeat(64), Some(&sig_hex), Some(&pk_hex))
                .is_err()
        );
        assert!(verify_artifact_integrity(&file, &good_sha, None, Some(&pk_hex)).is_err());

        std::fs::write(&file, b"TAMPERED_BINARY").expect("tamper");
        assert!(
            verify_artifact_integrity(&file, &good_sha, Some(&sig_hex), Some(&pk_hex)).is_err()
        );
    }
}
