use serde::{Deserialize, Serialize};

use crate::error::{CoreError, CoreResult};
use crate::ids::CredentialId;
use crate::validation::{sanitize_remote_id, validate_host, validate_port, validate_web_url};

/// Protocoles pris en charge par Malvision 2.0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Protocol {
    Rdp,
    Ssh,
    Sftp,
    Ftps,
    Ftp,
    Web,
    #[serde(rename = "anydesk", alias = "any_desk")]
    AnyDesk,
    #[serde(rename = "rustdesk", alias = "rust_desk")]
    RustDesk,
}

impl Protocol {
    /// Port TCP par défaut associé au protocole (`None` pour AnyDesk / RustDesk).
    #[must_use]
    pub const fn default_port(self) -> Option<u16> {
        match self {
            Self::Rdp => Some(3389),
            Self::Ssh | Self::Sftp => Some(22),
            Self::Ftps | Self::Ftp => Some(21),
            Self::Web => Some(443),
            Self::AnyDesk | Self::RustDesk => None,
        }
    }

    /// Libellé lisible pour l'UI.
    #[must_use]
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Rdp => "RDP",
            Self::Ssh => "SSH",
            Self::Sftp => "SFTP",
            Self::Ftps => "FTPS",
            Self::Ftp => "FTP",
            Self::Web => "Web",
            Self::AnyDesk => "AnyDesk",
            Self::RustDesk => "RustDesk",
        }
    }

    /// Badge compact de protocole.
    #[must_use]
    pub const fn badge(self) -> &'static str {
        match self {
            Self::Rdp => "[RDP]",
            Self::Ssh => "[SSH]",
            Self::Sftp => "[SFTP]",
            Self::Ftps => "[FTPS]",
            Self::Ftp => "[FTP]",
            Self::Web => "[WEB]",
            Self::AnyDesk => "[ANY]",
            Self::RustDesk => "[RST]",
        }
    }

    /// Construit la configuration protocolaire par défaut associée.
    #[must_use]
    pub fn default_config(self) -> ProtocolConfig {
        match self {
            Self::Rdp => ProtocolConfig::Rdp(RdpConfig::default()),
            Self::Ssh => ProtocolConfig::Ssh(SshConfig::default()),
            Self::Sftp | Self::Ftps | Self::Ftp => {
                ProtocolConfig::FileTransfer(FileTransferConfig::default())
            }
            Self::Web => ProtocolConfig::Web(WebConfig::default()),
            Self::AnyDesk | Self::RustDesk => {
                ProtocolConfig::ExternalApp(ExternalAppConfig::default())
            }
        }
    }
}

/// Comportement de capture des raccourcis clavier Windows dans une session RDP.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyboardHookMode {
    OnLocal,
    #[default]
    OnRemote,
    InFullScreenOnly,
}

/// Paramètres avancés dédiés au protocole RDP.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RdpConfig {
    pub domain: Option<String>,
    pub dynamic_resolution: bool,
    pub custom_resolution: Option<(u32, u32)>,
    pub redirect_clipboard: bool,
    pub redirect_drives: bool,
    pub redirect_audio: bool,
    pub redirect_printers: bool,
    pub multi_monitor: bool,
    pub gateway_host: Option<String>,
    pub keyboard_hook_mode: KeyboardHookMode,
}

impl Default for RdpConfig {
    fn default() -> Self {
        Self {
            domain: None,
            dynamic_resolution: true,
            custom_resolution: None,
            redirect_clipboard: true,
            redirect_drives: false,
            redirect_audio: false,
            redirect_printers: false,
            multi_monitor: false,
            gateway_host: None,
            keyboard_hook_mode: KeyboardHookMode::OnRemote,
        }
    }
}

/// Sens d'un tunnel SSH (Local `-L`, Remote `-R`, Dynamic SOCKS `-D`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PortForwardKind {
    Local,
    Remote,
    Dynamic,
}

/// Règle de redirection de port SSH.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PortForward {
    pub kind: PortForwardKind,
    pub bind_address: String,
    pub bind_port: u16,
    pub target_host: Option<String>,
    pub target_port: Option<u16>,
}

/// Paramètres dédiés au protocole SSH.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SshConfig {
    pub private_key_credential_id: Option<CredentialId>,
    pub private_key_path: Option<String>,
    pub jump_host: Option<String>,
    pub port_forwards: Vec<PortForward>,
    pub startup_command: Option<String>,
}

/// Paramètres dédiés aux protocoles de transfert de fichiers (`SFTP`, `FTPS`, `FTP`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileTransferConfig {
    pub initial_remote_path: Option<String>,
    pub passive_mode: bool,
    pub accept_invalid_certs: bool,
    pub timeout_secs: u32,
}

impl Default for FileTransferConfig {
    fn default() -> Self {
        Self {
            initial_remote_path: None,
            passive_mode: true,
            accept_invalid_certs: false,
            timeout_secs: 30,
        }
    }
}

/// Paramètres dédiés au protocole Web intégré.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebConfig {
    pub url: String,
    pub ignore_cert_errors: bool,
    pub isolated_session: bool,
    pub custom_user_agent: Option<String>,
}

impl Default for WebConfig {
    fn default() -> Self {
        Self {
            url: String::new(),
            ignore_cert_errors: false,
            isolated_session: true,
            custom_user_agent: None,
        }
    }
}

/// Paramètres dédiés aux clients externes (`AnyDesk`, `RustDesk`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExternalAppConfig {
    pub remote_id: String,
    pub custom_args: Option<String>,
}

/// Configuration typée spécifique au protocole, sérialisée proprement en JSON.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ProtocolConfig {
    Rdp(RdpConfig),
    Ssh(SshConfig),
    FileTransfer(FileTransferConfig),
    Web(WebConfig),
    ExternalApp(ExternalAppConfig),
}

impl ProtocolConfig {
    /// Vérifie la compatibilité entre le `Protocol` déclaré et la variante de configuration.
    #[must_use]
    pub const fn matches_protocol(&self, protocol: Protocol) -> bool {
        matches!(
            (protocol, self),
            (Protocol::Rdp, Self::Rdp(_))
                | (Protocol::Ssh, Self::Ssh(_))
                | (
                    Protocol::Sftp | Protocol::Ftps | Protocol::Ftp,
                    Self::FileTransfer(_)
                )
                | (Protocol::Web, Self::Web(_))
                | (Protocol::AnyDesk | Protocol::RustDesk, Self::ExternalApp(_))
        )
    }

    /// Valide les champs de configuration spécifiques au protocole.
    pub fn validate(&self, protocol: Protocol) -> CoreResult<()> {
        if !self.matches_protocol(protocol) {
            return Err(CoreError::validation(
                "protocol_config",
                format!(
                    "configuration incompatible avec le protocole {}",
                    protocol.display_name()
                ),
            ));
        }

        match self {
            Self::Rdp(cfg) => validate_rdp_config(cfg),
            Self::Ssh(cfg) => validate_ssh_config(cfg),
            Self::FileTransfer(cfg) => validate_file_transfer_config(cfg),
            Self::Web(cfg) => {
                validate_web_url(&cfg.url)?;
                Ok(())
            }
            Self::ExternalApp(cfg) => {
                sanitize_remote_id(&cfg.remote_id)?;
                if let Some(args) = &cfg.custom_args
                    && args.chars().any(char::is_control)
                {
                    return Err(CoreError::validation(
                        "custom_args",
                        "caractères de contrôle interdits",
                    ));
                }
                Ok(())
            }
        }
    }
}

fn validate_rdp_config(cfg: &RdpConfig) -> CoreResult<()> {
    if let Some((w, h)) = cfg.custom_resolution
        && (w < 640 || h < 480 || w > 7680 || h > 4320)
    {
        return Err(CoreError::validation(
            "custom_resolution",
            "résolution RDP hors bornes (640x480 .. 7680x4320)",
        ));
    }
    if let Some(gw) = &cfg.gateway_host {
        let trimmed = gw.trim();
        if !trimmed.is_empty() {
            validate_host(trimmed)?;
        }
    }
    Ok(())
}

fn validate_ssh_config(cfg: &SshConfig) -> CoreResult<()> {
    if let Some(jump) = &cfg.jump_host {
        let trimmed = jump.trim();
        if !trimmed.is_empty() {
            let host_part = trimmed.rsplit('@').next().unwrap_or(trimmed);
            let host_only = split_optional_host_port(host_part);
            validate_host(host_only)?;
        }
    }
    for pf in &cfg.port_forwards {
        if !pf.bind_address.trim().is_empty() {
            validate_host(&pf.bind_address)?;
        }
        validate_port(pf.bind_port)?;
        if pf.kind != PortForwardKind::Dynamic {
            let target = pf.target_host.as_deref().unwrap_or("");
            validate_host(target)?;
            let target_port = pf.target_port.ok_or_else(|| {
                CoreError::validation("port_forwards.target_port", "port cible requis")
            })?;
            validate_port(target_port)?;
        }
    }
    Ok(())
}

fn validate_file_transfer_config(cfg: &FileTransferConfig) -> CoreResult<()> {
    if cfg.timeout_secs == 0 || cfg.timeout_secs > 3600 {
        return Err(CoreError::validation(
            "timeout_secs",
            "le timeout doit être compris entre 1 et 3600 secondes",
        ));
    }
    if let Some(path) = &cfg.initial_remote_path
        && path.chars().any(char::is_control)
    {
        return Err(CoreError::validation(
            "initial_remote_path",
            "contient des caractères de contrôle interdits",
        ));
    }
    Ok(())
}

fn split_optional_host_port(host_port: &str) -> &str {
    if host_port.starts_with('[')
        && let Some(end) = host_port.find(']')
    {
        return &host_port[..=end];
    }
    if host_port.matches(':').count() == 1
        && let Some((h, _)) = host_port.rsplit_once(':')
    {
        return h;
    }
    host_port
}
