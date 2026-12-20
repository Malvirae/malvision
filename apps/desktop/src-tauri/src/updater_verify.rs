use std::path::Path;

use malvision_crypto::sha256_file;

fn is_valid_sha256_hex(raw: &str) -> bool {
    raw.len() == 64 && raw.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Extrait l'empreinte SHA-256 hexadécimale depuis le champ GitHub `asset.digest`
/// (format attendu : `"sha256:<64 hex>"` ou `<64 hex>`).
pub fn parse_github_digest(digest: Option<&str>) -> Option<String> {
    let raw = digest?.trim();
    let hex_part = raw
        .strip_prefix("sha256:")
        .or_else(|| raw.strip_prefix("SHA256:"))
        .unwrap_or(raw)
        .trim();
    if is_valid_sha256_hex(hex_part) {
        Some(hex_part.to_ascii_lowercase())
    } else {
        None
    }
}

/// Extrait l'empreinte SHA-256 d'un fichier donné depuis un fichier `SHA256SUMS.txt`
/// (formats `<64 hex>  <filename>` et `<64 hex> *<filename>`, insensible à la casse).
pub fn extract_sha256_from_sums(sums_text: &str, filename: &str) -> Option<String> {
    let target = filename.trim().to_ascii_lowercase();
    for line in sums_text.lines() {
        let trimmed = line.trim();
        let mut parts = trimmed.split_whitespace();
        let Some(hash) = parts.next() else {
            continue;
        };
        let Some(entry_name) = parts.next() else {
            continue;
        };
        let clean_name = entry_name.trim_start_matches('*').to_ascii_lowercase();
        if clean_name == target && is_valid_sha256_hex(hash) {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

/// Vérifie strictement l'empreinte SHA-256 d'un fichier téléchargé.
pub fn verify_file_sha256(file_path: &Path, expected_sha256: &str) -> Result<(), String> {
    let expected = expected_sha256.trim().to_ascii_lowercase();
    if !is_valid_sha256_hex(&expected) {
        return Err("Empreinte SHA-256 attendue absente ou invalide.".to_string());
    }

    let actual = sha256_file(file_path).map_err(|e| format!("Erreur calcul SHA-256 : {e}"))?;
    if actual != expected {
        return Err(format!(
            "Vérification SHA-256 échouée (attendu {expected}, obtenu {actual})."
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use malvision_crypto::sha256_bytes;
    use tempfile::tempdir;

    #[test]
    fn parses_github_digest_and_sha256sums_fallback() {
        let h = "ab".repeat(32);
        let digest = format!("sha256:{}", h.to_ascii_uppercase());
        assert_eq!(parse_github_digest(Some(&digest)), Some(h.clone()));
        assert_eq!(parse_github_digest(Some(&h)), Some(h.clone()));
        assert_eq!(parse_github_digest(Some("md5:1234")), None);
        assert_eq!(parse_github_digest(None), None);

        let other = "cd".repeat(32);
        let sums = format!(
            "{other}  Malvision-2.0.1-win-x64-portable.zip\n{h} *Malvision-2.0.1-Setup.exe\n"
        );
        assert_eq!(
            extract_sha256_from_sums(&sums, "malvision-2.0.1-setup.exe"),
            Some(h)
        );
        assert_eq!(
            extract_sha256_from_sums(&sums, "Malvision-2.0.1-win-x64-portable.zip"),
            Some(other)
        );
        assert_eq!(extract_sha256_from_sums(&sums, "missing.exe"), None);
    }

    #[test]
    fn verifies_file_sha256_strictly() {
        let dir = tempdir().expect("tempdir");
        let file = dir.path().join("setup.exe");
        let payload = b"MALVISION_V2_SETUP_BYTES";
        std::fs::write(&file, payload).expect("write");
        let expected = sha256_bytes(payload);

        assert!(verify_file_sha256(&file, &expected).is_ok());
        assert!(verify_file_sha256(&file, &"0".repeat(64)).is_err());
        assert!(verify_file_sha256(&file, "invalid").is_err());

        std::fs::write(&file, b"TAMPERED_BYTES").expect("tamper");
        assert!(verify_file_sha256(&file, &expected).is_err());
    }
}
