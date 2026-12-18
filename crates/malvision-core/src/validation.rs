use std::net::{Ipv4Addr, Ipv6Addr};
use std::str::FromStr;

use crate::error::{CoreError, CoreResult};

/// Valide un nom non vide (après `trim`), sans caractère de contrôle et borné en longueur.
pub fn validate_non_empty_name(field: &str, value: &str, max_len: usize) -> CoreResult<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(CoreError::validation(field, "ne peut pas être vide"));
    }
    if trimmed.chars().any(char::is_control) {
        return Err(CoreError::validation(
            field,
            "contient des caractères de contrôle interdits",
        ));
    }
    if trimmed.chars().count() > max_len {
        return Err(CoreError::validation(
            field,
            format!("ne doit pas dépasser {max_len} caractères"),
        ));
    }
    Ok(trimmed.to_string())
}

/// Valide qu'un port TCP/UDP est strictement compris entre 1 et 65535.
pub fn validate_port(port: u16) -> CoreResult<u16> {
    if port == 0 {
        return Err(CoreError::InvalidPort { port });
    }
    Ok(port)
}

/// Valide une adresse d'hôte (IPv4, IPv6 ou FQDN/hostname) et rejette toute injection d'option CLI.
pub fn validate_host(raw: &str) -> CoreResult<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(CoreError::InvalidHost {
            host: raw.to_string(),
            reason: "l'hôte ne peut pas être vide".to_string(),
        });
    }
    if trimmed.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(CoreError::InvalidHost {
            host: raw.to_string(),
            reason: "espaces ou caractères de contrôle interdits".to_string(),
        });
    }
    if trimmed.starts_with('-') {
        return Err(CoreError::InvalidHost {
            host: raw.to_string(),
            reason: "un hôte ne peut pas commencer par '-' (protection anti-injection CLI)"
                .to_string(),
        });
    }

    // IPv6 éventuellement entourée de crochets `[::1]`
    if let Some(inner) = trimmed.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
        return Ipv6Addr::from_str(inner)
            .map(|addr| addr.to_string())
            .map_err(|_| CoreError::InvalidHost {
                host: raw.to_string(),
                reason: "adresse IPv6 entre crochets invalide".to_string(),
            });
    }
    if trimmed.contains('[') || trimmed.contains(']') {
        return Err(CoreError::InvalidHost {
            host: raw.to_string(),
            reason: "crochets IPv6 malformés".to_string(),
        });
    }

    if let Ok(v4) = Ipv4Addr::from_str(trimmed) {
        return Ok(v4.to_string());
    }
    if let Ok(v6) = Ipv6Addr::from_str(trimmed) {
        return Ok(v6.to_string());
    }

    validate_fqdn(raw, trimmed)?;
    Ok(trimmed.to_string())
}

fn validate_fqdn(raw: &str, trimmed: &str) -> CoreResult<()> {
    let fqdn = trimmed.strip_suffix('.').unwrap_or(trimmed);
    if fqdn.is_empty() || fqdn.len() > 253 {
        return Err(CoreError::InvalidHost {
            host: raw.to_string(),
            reason: "longueur FQDN invalide (1..=253 octets)".to_string(),
        });
    }

    for label in fqdn.split('.') {
        if label.is_empty() || label.len() > 63 {
            return Err(CoreError::InvalidHost {
                host: raw.to_string(),
                reason: "label DNS vide ou supérieur à 63 octets".to_string(),
            });
        }
        let bytes = label.as_bytes();
        let valid_edges = bytes.first().is_some_and(u8::is_ascii_alphanumeric)
            && bytes.last().is_some_and(u8::is_ascii_alphanumeric);
        let valid_chars = label
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if !valid_edges || !valid_chars {
            return Err(CoreError::InvalidHost {
                host: raw.to_string(),
                reason: format!("label DNS invalide '{label}'"),
            });
        }
    }

    Ok(())
}

/// Nettoie et valide strictement un identifiant distant AnyDesk ou RustDesk.
pub fn sanitize_remote_id(raw: &str) -> CoreResult<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(CoreError::InvalidRemoteId {
            input: raw.to_string(),
            reason: "l'identifiant distant ne peut pas être vide".to_string(),
        });
    }
    if trimmed.len() > 128 {
        return Err(CoreError::InvalidRemoteId {
            input: raw.to_string(),
            reason: "dépasse 128 caractères".to_string(),
        });
    }
    if trimmed.starts_with('-') {
        return Err(CoreError::InvalidRemoteId {
            input: raw.to_string(),
            reason: "ne peut pas commencer par '-' (protection anti-injection CLI)".to_string(),
        });
    }

    const FORBIDDEN: &[char] = &[
        '"', '\'', '`', ';', '&', '|', '<', '>', '\n', '\r', '\t', '\\', '/', '^', '%', '$',
    ];
    if trimmed
        .chars()
        .any(|c| FORBIDDEN.contains(&c) || c.is_control())
    {
        return Err(CoreError::InvalidRemoteId {
            input: raw.to_string(),
            reason: "contient des caractères interdits".to_string(),
        });
    }
    if !trimmed
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '@' | ' '))
    {
        return Err(CoreError::InvalidRemoteId {
            input: raw.to_string(),
            reason: "format non autorisé".to_string(),
        });
    }

    Ok(trimmed.to_string())
}

/// Valide une URL Web (`http://` ou `https://`) et vérifie la conformité de son hôte/port.
pub fn validate_web_url(raw: &str) -> CoreResult<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(CoreError::InvalidUrl {
            url: raw.to_string(),
            reason: "l'URL ne peut pas être vide".to_string(),
        });
    }
    if trimmed.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(CoreError::InvalidUrl {
            url: raw.to_string(),
            reason: "espaces ou caractères de contrôle interdits".to_string(),
        });
    }

    let rest = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"))
        .ok_or_else(|| CoreError::InvalidUrl {
            url: raw.to_string(),
            reason: "seuls les schémas http:// et https:// sont autorisés".to_string(),
        })?;

    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host_port = authority.rsplit('@').next().unwrap_or("");
    if host_port.is_empty() {
        return Err(CoreError::InvalidUrl {
            url: raw.to_string(),
            reason: "hôte manquant dans l'URL".to_string(),
        });
    }

    let (host, port_opt) = split_url_authority(raw, host_port)?;
    validate_host(host).map_err(|err| CoreError::InvalidUrl {
        url: raw.to_string(),
        reason: err.to_string(),
    })?;
    if let Some(p) = port_opt {
        validate_port(p)?;
    }

    Ok(trimmed.to_string())
}

/// Normalise une URL cible (`https://` ajouté par défaut si absent) et extrait `(url, host, port)`.
pub fn normalize_and_parse_web_url(raw: &str) -> CoreResult<(String, String, u16)> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(CoreError::InvalidUrl {
            url: raw.to_string(),
            reason: "l'URL ne peut pas être vide".to_string(),
        });
    }

    let has_non_port_scheme = trimmed.split_once(':').is_some_and(|(prefix, suffix)| {
        !prefix.is_empty()
            && prefix.bytes().all(|b| b.is_ascii_alphabetic())
            && !suffix.chars().next().is_some_and(|c| c.is_ascii_digit())
    });

    let candidate = if trimmed.starts_with("https://")
        || trimmed.starts_with("http://")
        || trimmed.contains("://")
        || has_non_port_scheme
    {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    };

    let valid_url = validate_web_url(&candidate)?;
    let rest = valid_url
        .strip_prefix("https://")
        .or_else(|| valid_url.strip_prefix("http://"))
        .unwrap_or(&valid_url);
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host_port = authority.rsplit('@').next().unwrap_or("");
    let (host_raw, port_opt) = split_url_authority(&valid_url, host_port)?;
    let host = validate_host(host_raw)?;
    let port = port_opt.unwrap_or(if valid_url.starts_with("http://") {
        80
    } else {
        443
    });
    Ok((valid_url, host, port))
}

fn split_url_authority<'a>(
    raw_url: &str,
    authority: &'a str,
) -> CoreResult<(&'a str, Option<u16>)> {
    if let Some(rest) = authority.strip_prefix('[') {
        let Some((ipv6, after)) = rest.split_once(']') else {
            return Err(CoreError::InvalidUrl {
                url: raw_url.to_string(),
                reason: "crochet IPv6 fermant manquant".to_string(),
            });
        };
        let host_slice = &authority[..ipv6.len() + 2];
        if after.is_empty() {
            return Ok((host_slice, None));
        }
        let port_str = after
            .strip_prefix(':')
            .ok_or_else(|| CoreError::InvalidUrl {
                url: raw_url.to_string(),
                reason: "séparateur de port invalide après IPv6".to_string(),
            })?;
        let port = port_str.parse::<u16>().map_err(|_| CoreError::InvalidUrl {
            url: raw_url.to_string(),
            reason: format!("port invalide '{port_str}'"),
        })?;
        return Ok((host_slice, Some(port)));
    }

    if let Some((h, port_str)) = authority.rsplit_once(':') {
        let port = port_str.parse::<u16>().map_err(|_| CoreError::InvalidUrl {
            url: raw_url.to_string(),
            reason: format!("port invalide '{port_str}'"),
        })?;
        return Ok((h, Some(port)));
    }

    Ok((authority, None))
}

/// Parse et valide une adresse MAC (`AA:BB:CC:DD:EE:FF`, `AA-BB-CC-DD-EE-FF`, `AABB.CCDD.EEFF` ou `AABBCCDDEEFF`).
pub fn parse_mac_address(raw: &str) -> CoreResult<[u8; 6]> {
    let trimmed = raw.trim();
    let hex_chars: String = if trimmed.len() == 17 && trimmed.as_bytes()[2] == b':' {
        parse_delimited_groups(trimmed, ':', 2, 6)
    } else if trimmed.len() == 17 && trimmed.as_bytes()[2] == b'-' {
        parse_delimited_groups(trimmed, '-', 2, 6)
    } else if trimmed.len() == 14 && trimmed.as_bytes()[4] == b'.' {
        parse_delimited_groups(trimmed, '.', 4, 3)
    } else if trimmed.len() == 12 {
        Some(trimmed.to_string())
    } else {
        None
    }
    .ok_or_else(|| CoreError::InvalidMacAddress {
        input: raw.to_string(),
        reason:
            "format attendu : AA:BB:CC:DD:EE:FF, AA-BB-CC-DD-EE-FF, AABB.CCDD.EEFF ou AABBCCDDEEFF"
                .to_string(),
    })?;

    if !hex_chars.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(CoreError::InvalidMacAddress {
            input: raw.to_string(),
            reason: "caractères hexadécimaux invalides".to_string(),
        });
    }

    let mut mac = [0u8; 6];
    for (idx, slot) in mac.iter_mut().enumerate() {
        let pair = &hex_chars[idx * 2..idx * 2 + 2];
        *slot = u8::from_str_radix(pair, 16).map_err(|_| CoreError::InvalidMacAddress {
            input: raw.to_string(),
            reason: "octet hexadécimal invalide".to_string(),
        })?;
    }
    Ok(mac)
}

fn parse_delimited_groups(s: &str, sep: char, group_len: usize, count: usize) -> Option<String> {
    let mut parts = s.split(sep);
    let mut out = String::with_capacity(12);
    let mut seen = 0usize;
    for part in &mut parts {
        if part.len() != group_len {
            return None;
        }
        out.push_str(part);
        seen += 1;
    }
    if seen == count { Some(out) } else { None }
}

/// Formate une adresse MAC normalisée en majuscules avec deux-points (`AA:BB:CC:DD:EE:FF`).
#[must_use]
pub fn format_mac_address(mac: [u8; 6]) -> String {
    format!(
        "{:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}",
        mac[0], mac[1], mac[2], mac[3], mac[4], mac[5]
    )
}
