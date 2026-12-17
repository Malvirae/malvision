use thiserror::Error;

pub type ProtocolResult<T> = Result<T, ProtocolError>;

#[derive(Debug, Error)]
pub enum ProtocolError {
    #[error("connexion SSH échouée : {0}")]
    ConnectionFailed(String),

    #[error("authentification SSH refusée : {0}")]
    AuthFailed(String),

    #[error("phrase secrète requise pour déchiffrer la clé privée SSH")]
    PassphraseRequired,

    #[error("clé d'hôte SSH non approuvée ({0})")]
    HostKeyUntrusted(String),

    #[error("empreinte de clé d'hôte SSH divergente : attendu {expected}, reçu {actual}")]
    HostKeyMismatch { expected: String, actual: String },

    #[error("délai d'attente dépassé ({0})")]
    Timeout(String),

    #[error("canal SSH fermé : {0}")]
    ChannelClosed(String),

    #[error("clé privée SSH invalide : {0}")]
    InvalidKey(String),

    #[error("erreur tunnel SSH : {0}")]
    TunnelError(String),

    #[error("erreur transfert de fichiers : {0}")]
    FileTransfer(String),

    #[error("erreur E/S réseau : {0}")]
    Io(#[from] std::io::Error),

    #[error("session SSH annulée")]
    Cancelled,
}
