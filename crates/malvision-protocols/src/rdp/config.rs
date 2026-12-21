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

/// Source effective de l'identité (domaine / utilisateur) transmise au moteur RDP.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RdpIdentitySource {
    PersonalOverride,
    LinkedCredential,
    Inline,
}

/// Normalise `(username, domain)` en `(effective_domain, effective_username)` pour RDP (`MsTscAx` / `mstsc`).
#[must_use]
pub fn resolve_rdp_identity(username: Option<&str>, domain: Option<&str>) -> (String, String) {
    let raw_user = username.map(str::trim).unwrap_or("");
    let raw_dom = domain.map(str::trim).unwrap_or("");
    if let Some((prefix_dom, bare_user)) = raw_user.split_once('\\') {
        let prefix_dom = prefix_dom.trim();
        let bare_user = bare_user.trim();
        let effective_domain = if !raw_dom.is_empty() {
            raw_dom.to_string()
        } else {
            prefix_dom.to_string()
        };
        (effective_domain, bare_user.to_string())
    } else {
        (raw_dom.to_string(), raw_user.to_string())
    }
}

/// Résout l'identité RDP selon la priorité stricte :
/// 1. Domaine explicite non vide de l'identifiant lié (surcharge perso ou clé coffre),
/// 2. Sinon domaine extrait du préfixe `DOMAINE\utilisateur` dans le `username` de l'identifiant lié,
/// 3. Sinon domaine explicite de la fiche connexion ou extrait de son `username` inline.
#[must_use]
pub fn resolve_rdp_connection_identity(
    linked_username: Option<&str>,
    linked_domain: Option<&str>,
    inline_username: Option<&str>,
    inline_domain: Option<&str>,
    is_personal_override: bool,
) -> (String, String, RdpIdentitySource) {
    let l_user = linked_username.map(str::trim).filter(|s| !s.is_empty());
    let l_dom = linked_domain.map(str::trim).filter(|s| !s.is_empty());
    let i_user = inline_username.map(str::trim).filter(|s| !s.is_empty());
    let i_dom = inline_domain.map(str::trim).filter(|s| !s.is_empty());

    let l_user_dom = l_user
        .and_then(|u| u.split_once('\\'))
        .map(|(d, _)| d.trim())
        .filter(|d| !d.is_empty());

    let (chosen_raw_user, user_from_linked) = if is_personal_override && let Some(u) = l_user {
        (u, true)
    } else if let Some(u) = i_user {
        (u, false)
    } else if let Some(u) = l_user {
        (u, true)
    } else {
        ("", false)
    };

    let (domain_hint, domain_from_linked) = if let Some(d) = l_dom {
        (Some(d), true)
    } else if let Some(d) = l_user_dom {
        (Some(d), true)
    } else {
        (i_dom, false)
    };

    let (effective_domain, effective_username) =
        resolve_rdp_identity(Some(chosen_raw_user), domain_hint);

    let source = if user_from_linked || domain_from_linked {
        if is_personal_override {
            RdpIdentitySource::PersonalOverride
        } else {
            RdpIdentitySource::LinkedCredential
        }
    } else {
        RdpIdentitySource::Inline
    };

    (effective_domain, effective_username, source)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_rdp_identity_handles_all_formats() {
        assert_eq!(
            resolve_rdp_identity(Some(r"ALOACLI\Aloadm!n"), None),
            ("ALOACLI".to_string(), "Aloadm!n".to_string())
        );
        assert_eq!(
            resolve_rdp_identity(Some("Aloadm!n"), Some("ALOACLI")),
            ("ALOACLI".to_string(), "Aloadm!n".to_string())
        );
        assert_eq!(
            resolve_rdp_identity(Some(r"ALOACLI\Aloadm!n"), Some("ALOACLI")),
            ("ALOACLI".to_string(), "Aloadm!n".to_string())
        );
        assert_eq!(
            resolve_rdp_identity(Some(r".\Administrateur"), None),
            (".".to_string(), "Administrateur".to_string())
        );
        assert_eq!(
            resolve_rdp_identity(Some("admin@client.local"), None),
            (String::new(), "admin@client.local".to_string())
        );
        assert_eq!(
            resolve_rdp_identity(Some(r"AzureAD\axel@aloa.fr"), None),
            ("AzureAD".to_string(), "axel@aloa.fr".to_string())
        );
    }

    #[test]
    fn resolve_rdp_connection_identity_enforces_domain_priority() {
        // 1. Linked explicit domain wins over empty inline domain
        let (dom, usr, src) =
            resolve_rdp_connection_identity(Some("Aloadm!n"), Some("ALOACLI"), None, None, false);
        assert_eq!((dom.as_str(), usr.as_str()), ("ALOACLI", "Aloadm!n"));
        assert_eq!(src, RdpIdentitySource::LinkedCredential);

        // 2. Linked DOMAIN\user wins over inline domain
        let (dom, usr, src) = resolve_rdp_connection_identity(
            Some(r"ALOACLI\Aloadm!n"),
            None,
            None,
            Some("FALLBACK"),
            false,
        );
        assert_eq!((dom.as_str(), usr.as_str()), ("ALOACLI", "Aloadm!n"));
        assert_eq!(src, RdpIdentitySource::LinkedCredential);

        // 3. Inline domain used when linked credential has no domain
        let (dom, usr, _) = resolve_rdp_connection_identity(
            Some("Aloadm!n"),
            None,
            None,
            Some("INLINE_DOM"),
            false,
        );
        assert_eq!((dom.as_str(), usr.as_str()), ("INLINE_DOM", "Aloadm!n"));

        // 4. Inline DOMAIN\user extracted when no explicit domain anywhere
        let (dom, usr, src) =
            resolve_rdp_connection_identity(None, None, Some(r"CORP\jsmith"), None, false);
        assert_eq!((dom.as_str(), usr.as_str()), ("CORP", "jsmith"));
        assert_eq!(src, RdpIdentitySource::Inline);

        // 5. Personal override replaces inline username
        let (dom, usr, src) = resolve_rdp_connection_identity(
            Some(r"OVERRIDE\admin"),
            None,
            Some(r"INLINE\other"),
            Some("INL"),
            true,
        );
        assert_eq!((dom.as_str(), usr.as_str()), ("OVERRIDE", "admin"));
        assert_eq!(src, RdpIdentitySource::PersonalOverride);
    }
}
