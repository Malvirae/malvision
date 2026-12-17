use thiserror::Error;

/// Alias de résultat standard pour les opérations cryptographiques de Malvision 2.0.
pub type CryptoResult<T> = Result<T, CryptoError>;

/// Erreurs cryptographiques typées de `malvision-crypto`.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum CryptoError {
    #[error("Échec du chiffrement AEAD")]
    EncryptionFailed,

    #[error("Échec du déchiffrement ou vérification d'authenticité invalide")]
    DecryptionFailed,

    #[error("Mot de passe maître invalide ou clé de déchiffrement incompatible")]
    InvalidMasterPassword,

    #[error("Format cryptographique invalide ou corrompu")]
    InvalidFormat,

    #[error("Version de format cryptographique non supportée ({0})")]
    UnsupportedVersion(u8),

    #[error("Erreur de dérivation de clé (KDF): {0}")]
    KdfError(String),

    #[error("Erreur Windows DPAPI: {0}")]
    DpapiError(String),

    #[error("Signature Ed25519 invalide")]
    SignatureInvalid,

    #[error("Clé cryptographique invalide")]
    InvalidKey,

    #[error("Erreur d'entrée/sortie lors du hachage: {0}")]
    IoError(String),
}
