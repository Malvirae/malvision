use std::fmt;

use malvision_core::KeyboardHookMode;
use malvision_crypto::SecretString;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RdpHostBounds {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

#[derive(Clone)]
pub struct RdpSessionConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub domain: String,
    pub password: Option<SecretString>,
    pub dynamic_resolution: bool,
    pub custom_resolution: Option<(u32, u32)>,
    pub redirect_clipboard: bool,
    pub redirect_drives: bool,
    pub redirect_audio: bool,
    pub redirect_printers: bool,
    pub multi_monitor: bool,
    pub gateway_host: Option<String>,
    pub keyboard_hook_mode: KeyboardHookMode,
    pub width: u32,
    pub height: u32,
}

impl fmt::Debug for RdpSessionConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RdpSessionConfig")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("username", &self.username)
            .field("domain", &self.domain)
            .field("password", &self.password.as_ref().map(|_| "[REDACTED]"))
            .field("dynamic_resolution", &self.dynamic_resolution)
            .field("custom_resolution", &self.custom_resolution)
            .field("redirect_clipboard", &self.redirect_clipboard)
            .field("redirect_drives", &self.redirect_drives)
            .field("redirect_audio", &self.redirect_audio)
            .field("redirect_printers", &self.redirect_printers)
            .field("multi_monitor", &self.multi_monitor)
            .field("gateway_host", &self.gateway_host)
            .field("keyboard_hook_mode", &self.keyboard_hook_mode)
            .field("width", &self.width)
            .field("height", &self.height)
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RdpHostEvent {
    Connecting,
    Connected,
    Disconnected { code: i32, reason: String },
    AutoReconnecting,
    FullscreenChanged(bool),
    Error(String),
}

#[must_use]
pub fn fallback_disconnect_reason(reason: i32, ext_reason: u32) -> String {
    match reason {
        0 => "Aucune information supplémentaire.".to_string(),
        1 => "Déconnexion initiée localement par l'application.".to_string(),
        2 => "Déconnexion normale par l'utilisateur ou le serveur distant.".to_string(),
        3 => "Déconnexion initiée par le serveur distant.".to_string(),
        260 => "Échec de la résolution DNS ou nom d'hôte introuvable.".to_string(),
        516 => "Impossible d'établir la connexion TCP vers le serveur RDP (hôte injoignable ou port fermé).".to_string(),
        520 => "Hôte introuvable ou inaccessible sur le réseau.".to_string(),
        1288 => "La résolution du nom d'hôte a échoué.".to_string(),
        2052 => "Adresse IP ou nom d'hôte incorrect.".to_string(),
        2055 => "Échec de l'authentification NLA / CredSSP (identifiants refusés ou politique de sécurité).".to_string(),
        2308 => "Connexion interrompue (socket fermé par l'hôte distant).".to_string(),
        2825 => "Le serveur distant exige Network Level Authentication (NLA) ou les identifiants sont invalides.".to_string(),
        _ => format!("Fin de session RDP (code={reason}, code étendu={ext_reason})."),
    }
}
