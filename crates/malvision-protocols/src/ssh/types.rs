use std::path::PathBuf;

use malvision_core::{PortForward, PortForwardKind};
use malvision_crypto::SecretString;
use serde::{Deserialize, Serialize};

use crate::error::{ProtocolError, ProtocolResult};

/// Méthode d'authentification SSH.
#[derive(Debug, Clone)]
pub enum SshAuth {
    Password(SecretString),
    PrivateKeyPem {
        pem: SecretString,
        passphrase: Option<SecretString>,
    },
    PrivateKeyFile {
        path: PathBuf,
        passphrase: Option<SecretString>,
    },
    Auto {
        password: Option<SecretString>,
        key_pem: Option<SecretString>,
        key_path: Option<PathBuf>,
        passphrase: Option<SecretString>,
    },
}

/// Configuration d'un hôte de rebond (`-J`).
#[derive(Debug, Clone)]
pub struct SshJumpConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub auth: SshAuth,
}

/// Parse une spécification `[user@]host[:port]` ou `[user@][ipv6]:port`.
pub fn parse_jump_host(
    spec: &str,
    fallback_user: &str,
    fallback_auth: SshAuth,
) -> ProtocolResult<SshJumpConfig> {
    let trimmed = spec.trim();
    if trimmed.is_empty() {
        return Err(ProtocolError::ConnectionFailed(
            "spécification JumpHost vide".into(),
        ));
    }

    let (username, host_port) = match trimmed.rsplit_once('@') {
        Some((user, rest)) => {
            let u = user.trim();
            if u.is_empty() {
                return Err(ProtocolError::ConnectionFailed(
                    "utilisateur JumpHost vide".into(),
                ));
            }
            (u.to_string(), rest.trim())
        }
        None => (fallback_user.to_string(), trimmed),
    };

    let (host, port) = if let Some(rest) = host_port.strip_prefix('[') {
        let (addr, after) = rest.split_once(']').ok_or_else(|| {
            ProtocolError::ConnectionFailed(format!("IPv6 JumpHost invalide : {spec}"))
        })?;
        let p = if let Some(port_str) = after.strip_prefix(':') {
            port_str.parse::<u16>().map_err(|_| {
                ProtocolError::ConnectionFailed(format!("port JumpHost invalide : {port_str}"))
            })?
        } else if after.is_empty() {
            22
        } else {
            return Err(ProtocolError::ConnectionFailed(format!(
                "format JumpHost invalide : {spec}"
            )));
        };
        (addr.trim().to_string(), p)
    } else if host_port.matches(':').count() == 1 {
        let (h, port_str) = host_port.split_once(':').ok_or_else(|| {
            ProtocolError::ConnectionFailed(format!("format JumpHost invalide : {spec}"))
        })?;
        let p = port_str.parse::<u16>().map_err(|_| {
            ProtocolError::ConnectionFailed(format!("port JumpHost invalide : {port_str}"))
        })?;
        (h.trim().to_string(), p)
    } else {
        (host_port.to_string(), 22)
    };

    if host.is_empty() || host.starts_with('-') {
        return Err(ProtocolError::ConnectionFailed(format!(
            "hôte JumpHost invalide : {spec}"
        )));
    }

    Ok(SshJumpConfig {
        host,
        port,
        username,
        auth: fallback_auth,
    })
}

/// Paramètres complets pour ouvrir une session SSH.
#[derive(Debug, Clone)]
pub struct SshConnectRequest {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub auth: SshAuth,
    pub jump_host: Option<SshJumpConfig>,
    pub port_forwards: Vec<PortForward>,
    pub startup_command: Option<String>,
    pub cols: u16,
    pub rows: u16,
    pub known_hosts_path: Option<PathBuf>,
    pub connect_timeout_secs: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HostKeyPromptKind {
    Unknown,
    Mismatch,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HostKeyPromptInfo {
    pub kind: HostKeyPromptKind,
    pub host: String,
    pub port: u16,
    pub algorithm: String,
    pub fingerprint_sha256: String,
    pub expected_fingerprint: Option<String>,
    pub key_base64: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TunnelStatusInfo {
    pub id: String,
    pub spec: String,
    pub kind: PortForwardKind,
    pub active: bool,
    pub error: Option<String>,
    pub bound_port: Option<u16>,
}

/// Événements émis par le moteur SSH vers la couche applicative / UI.
#[derive(Debug, Clone)]
pub enum SshEvent {
    Connected,
    Data(Vec<u8>),
    HostKeyPrompt(HostKeyPromptInfo),
    TunnelStatus(TunnelStatusInfo),
    Disconnected(String),
    Error(String),
}

/// Commandes reçues par la session SSH en cours d'exécution.
#[derive(Debug)]
pub enum SshCommand {
    Write(Vec<u8>),
    Resize { cols: u16, rows: u16 },
    HostKeyDecision { accept: bool, remember: bool },
    Disconnect,
}
