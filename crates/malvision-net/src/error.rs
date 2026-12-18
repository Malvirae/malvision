use thiserror::Error;

pub type NetResult<T> = Result<T, NetError>;

#[derive(Debug, Error)]
pub enum NetError {
    #[error("résolution DNS échouée : {0}")]
    DnsFailed(String),

    #[error("délai d'attente dépassé")]
    Timeout,

    #[error("cible réseau invalide : {0}")]
    InvalidTarget(String),

    #[error("erreur ICMP Windows : {0}")]
    IcmpError(String),

    #[error("erreur I/O réseau : {0}")]
    Io(#[from] std::io::Error),

    #[error(transparent)]
    Core(#[from] malvision_core::CoreError),

    #[error("opération annulée")]
    Cancelled,
}
