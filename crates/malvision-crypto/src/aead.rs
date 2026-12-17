use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use rand::RngCore;
use rand::rngs::OsRng;

use crate::error::{CryptoError, CryptoResult};
use crate::secret::{Key256, SecretBytes};

/// Version courante du format binaire AEAD (`[version(1) | nonce(24) | ciphertext+tag(>=16)]`).
pub const AEAD_FORMAT_VERSION: u8 = 0x01;
const NONCE_LEN: usize = 24;
const TAG_LEN: usize = 16;
const MIN_BLOB_LEN: usize = 1 + NONCE_LEN + TAG_LEN;

/// Chiffre `plaintext` avec **XChaCha20-Poly1305** et lie cryptographiquement `aad`.
pub fn encrypt_aead(key: &Key256, plaintext: &[u8], aad: &[u8]) -> CryptoResult<Vec<u8>> {
    let cipher = XChaCha20Poly1305::new(key.as_bytes().into());
    let mut nonce_bytes = [0u8; NONCE_LEN];
    OsRng.fill_bytes(&mut nonce_bytes);

    let nonce = XNonce::from_slice(&nonce_bytes);
    let ciphertext = cipher
        .encrypt(
            nonce,
            Payload {
                msg: plaintext,
                aad,
            },
        )
        .map_err(|_| CryptoError::EncryptionFailed)?;

    let mut out = Vec::with_capacity(1 + NONCE_LEN + ciphertext.len());
    out.push(AEAD_FORMAT_VERSION);
    out.extend_from_slice(&nonce_bytes);
    out.extend_from_slice(&ciphertext);
    Ok(out)
}

/// Déchiffre un blob versionné **XChaCha20-Poly1305** et vérifie l'intégrité du tag et de `aad`.
pub fn decrypt_aead(key: &Key256, blob: &[u8], aad: &[u8]) -> CryptoResult<SecretBytes> {
    let Some(&version) = blob.first() else {
        return Err(CryptoError::InvalidFormat);
    };
    if version != AEAD_FORMAT_VERSION {
        return Err(CryptoError::UnsupportedVersion(version));
    }
    if blob.len() < MIN_BLOB_LEN {
        return Err(CryptoError::InvalidFormat);
    }

    let nonce = XNonce::from_slice(&blob[1..1 + NONCE_LEN]);
    let ciphertext = &blob[1 + NONCE_LEN..];
    let cipher = XChaCha20Poly1305::new(key.as_bytes().into());

    let plaintext = cipher
        .decrypt(
            nonce,
            Payload {
                msg: ciphertext,
                aad,
            },
        )
        .map_err(|_| CryptoError::DecryptionFailed)?;

    Ok(SecretBytes::new(plaintext))
}
