use malvision_core::VaultId;
use malvision_crypto::SecretString;
use thiserror::Error;

/// Errors returned by `malvision-vault`.
#[derive(Debug, Error)]
pub enum VaultError {
    #[error("sqlite error: {0}")]
    Sqlite(#[from] rusqlite::Error),

    #[error("crypto error: {0}")]
    Crypto(#[from] malvision_crypto::CryptoError),

    #[error("core validation error: {0}")]
    Core(#[from] malvision_core::CoreError),

    #[error("i/o error: {0}")]
    Io(#[from] std::io::Error),

    #[error("json serialization error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("vault not found: {0}")]
    VaultNotFound(VaultId),

    #[error("vault is locked: {0}")]
    VaultLocked(VaultId),

    #[error("vault already exists: {0}")]
    VaultAlreadyExists(String),

    #[error("vault is read-only: {0}")]
    VaultReadOnly(VaultId),

    #[error("vault schema version {found} is newer than supported version {supported}")]
    SchemaTooNew { found: i64, supported: i64 },

    #[error("folder cycle detected")]
    FolderCycleDetected,

    #[error("entity not found: {0}")]
    EntityNotFound(String),

    #[error("invalid vault state: {0}")]
    InvalidState(String),

    #[error("v1 import error: {0}")]
    ImportError(String),
}

pub type VaultResult<T> = Result<T, VaultError>;

/// Controls how an encrypted secret field is updated on write.
#[derive(Debug)]
pub enum SecretUpdate {
    /// Leave any existing stored secret untouched.
    Keep,
    /// Remove any existing stored secret.
    Clear,
    /// Encrypt and store a replacement secret.
    Set(SecretString),
}
