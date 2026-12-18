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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RdpDisconnectInfo {
    pub is_error: bool,
    pub message: String,
}

#[must_use]
pub const fn is_normal_disconnect_code(code: i32) -> bool {
    matches!(code, 1..=3)
}

#[must_use]
pub fn classify_disconnect_reason(code: i32) -> Option<RdpDisconnectInfo> {
    let (is_error, msg) = match code {
        1 => (false, "Session RDP déconnectée."),
        2 => (false, "Vous avez fermé la session sur le poste distant."),
        3 => (false, "La session a été fermée par le serveur distant."),
        5 => (
            false,
            "Votre session a été reprise par une autre connexion.",
        ),
        260 => (true, "Nom d'hôte introuvable (erreur DNS)."),
        264 => (true, "Délai de connexion dépassé."),
        516 => (
            true,
            "Impossible d'établir la connexion au serveur distant (port fermé ou inaccessible).",
        ),
        2055 => (true, "Échec de l'authentification (identifiants refusés)."),
        2825 => (
            true,
            "Authentification au niveau réseau (NLA / CredSSP) requise par le serveur.",
        ),
        _ => return None,
    };
    Some(RdpDisconnectInfo {
        is_error,
        message: msg.to_string(),
    })
}

#[must_use]
pub fn fallback_disconnect_reason(reason: i32, _ext_reason: u32) -> String {
    if let Some(info) = classify_disconnect_reason(reason) {
        return info.message;
    }
    match reason {
        0 => "Session RDP déconnectée.".to_string(),
        520 => "Hôte introuvable ou inaccessible sur le réseau.".to_string(),
        1288 => "La résolution du nom d'hôte a échoué.".to_string(),
        2052 => "Adresse IP ou nom d'hôte incorrect.".to_string(),
        2308 => "Connexion interrompue (socket fermé par l'hôte distant).".to_string(),
        _ => "Connexion RDP interrompue.".to_string(),
    }
}
