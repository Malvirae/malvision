use thiserror::Error;

/// Alias de résultat standard retourné par les opérations de `malvision-core`.
pub type CoreResult<T> = Result<T, CoreError>;

/// Erreurs métier et de validation typées du noyau Malvision 2.0.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum CoreError {
    #[error("Erreur de validation sur '{field}': {message}")]
    ValidationError { field: String, message: String },

    #[error("Hôte invalide '{host}': {reason}")]
    InvalidHost { host: String, reason: String },

    #[error("Port invalide ({port}): doit être compris entre 1 et 65535")]
    InvalidPort { port: u16 },

    #[error("Adresse MAC invalide '{input}': {reason}")]
    InvalidMacAddress { input: String, reason: String },

    #[error("Identifiant distant invalide '{input}': {reason}")]
    InvalidRemoteId { input: String, reason: String },

    #[error("URL invalide '{url}': {reason}")]
    InvalidUrl { url: String, reason: String },

    #[error("UUID invalide '{input}': {reason}")]
    InvalidUuid { input: String, reason: String },

    #[error("Erreur Wake-on-LAN: {0}")]
    WolError(String),
}

impl CoreError {
    /// Construit une erreur `ValidationError` pour un champ donné.
    pub fn validation(field: impl Into<String>, message: impl Into<String>) -> Self {
        Self::ValidationError {
            field: field.into(),
            message: message.into(),
        }
    }
}
