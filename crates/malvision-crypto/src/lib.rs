//! `malvision-crypto` — Couche cryptographique pure de Malvision 2.0 :
//! - Secrets mémoire zeroizés (`SecretBytes`, `SecretString`, `Key256`)
//! - Chiffrement authentifié XChaCha20-Poly1305 avec AAD (`aead`)
//! - Dérivation Argon2id (`kdf`)
//! - Enveloppe multi-coffres à mot de passe optionnel (`envelope`)
//! - Scellement local Windows DPAPI (`dpapi`)
//! - Signatures Ed25519 et empreintes SHA-256 (`signing`)

#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

pub mod aead;
pub mod dpapi;
pub mod envelope;
pub mod error;
pub mod kdf;
pub mod secret;
pub mod signing;

pub use aead::{AEAD_FORMAT_VERSION, decrypt_aead, encrypt_aead};
#[cfg(windows)]
pub use dpapi::WindowsDpapiSealer;
pub use dpapi::{LocalKeySealer, seal_vault_kek, unseal_vault_kek};
pub use envelope::{
    MIN_VAULT_PASSWORD_LEN, UnlockedVault, VAULT_HEADER_VERSION, VaultKey, VaultKeyHeader,
};
pub use error::{CryptoError, CryptoResult};
pub use kdf::{
    KdfParams, SALT_LEN, derive_kek, generate_salt, hash_password_argon2id,
    verify_password_argon2id,
};
pub use secret::{Key256, SecretBytes, SecretString};
pub use signing::{
    PublicKey, Signature, SigningKeyPair, generate_signing_keypair, sha256_bytes, sha256_file,
    sign_bytes, verify_signature,
};
