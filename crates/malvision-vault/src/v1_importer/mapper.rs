use malvision_core::{
    ExternalAppConfig, FileTransferConfig, Protocol, ProtocolConfig, RdpConfig, SshConfig,
    WebConfig, WolConfig,
};

use crate::error::{VaultError, VaultResult};
use crate::v1_importer::reader::V1ConnRow;

pub(crate) fn map_v1_protocol(raw: &str) -> VaultResult<Protocol> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "rdp" => Ok(Protocol::Rdp),
        "ssh" => Ok(Protocol::Ssh),
        "sftp" => Ok(Protocol::Sftp),
        "ftps" => Ok(Protocol::Ftps),
        "ftp" => Ok(Protocol::Ftp),
        "web" | "http" | "https" => Ok(Protocol::Web),
        "anydesk" | "any_desk" | "any-desk" | "any" => Ok(Protocol::AnyDesk),
        "rustdesk" | "rust_desk" | "rust-desk" | "rst" | "rdk" => Ok(Protocol::RustDesk),
        other => Err(VaultError::ImportError(format!(
            "unsupported v1 protocol '{other}'"
        ))),
    }
}

/// Strips a trailing `:<digits>` port suffix (such as accidental `:3389` on AnyDesk/RustDesk IDs).
/// Preserves IPv6 literals or strings without a numeric trailing port.
pub(crate) fn strip_port_suffix(raw: &str) -> &str {
    let trimmed = raw.trim();
    if let Some((left, right)) = trimmed.rsplit_once(':')
        && !left.is_empty()
        && !left.contains(':')
        && !right.is_empty()
        && right.bytes().all(|b| b.is_ascii_digit())
    {
        return left.trim();
    }
    trimmed
}

pub(crate) fn normalize_v1_connection_fields(
    protocol: Protocol,
    row: &V1ConnRow,
) -> (String, Option<u16>, Option<String>) {
    let raw_host = row.host.trim();
    match protocol {
        Protocol::AnyDesk | Protocol::RustDesk => {
            let cleaned_id = strip_port_suffix(raw_host).to_string();
            (cleaned_id, None, None)
        }
        _ => (
            raw_host.to_string(),
            u16::try_from(row.port).ok().filter(|&p| p > 0),
            (!row.username.is_empty()).then_some(row.username.clone()),
        ),
    }
}

pub(crate) fn build_v1_protocol_config(
    protocol: Protocol,
    row: &V1ConnRow,
    clean_host: &str,
) -> ProtocolConfig {
    let domain_opt = (!row.domain.trim().is_empty()).then(|| row.domain.trim().to_string());
    match protocol {
        Protocol::Rdp => ProtocolConfig::Rdp(RdpConfig {
            domain: domain_opt,
            dynamic_resolution: row.dynamic_resolution,
            redirect_clipboard: row.redirect_clipboard,
            ..RdpConfig::default()
        }),
        Protocol::Ssh => ProtocolConfig::Ssh(SshConfig {
            private_key_path: domain_opt,
            ..SshConfig::default()
        }),
        Protocol::Sftp | Protocol::Ftps | Protocol::Ftp => {
            ProtocolConfig::FileTransfer(FileTransferConfig {
                initial_remote_path: domain_opt,
                ..FileTransferConfig::default()
            })
        }
        Protocol::Web => {
            let url = if clean_host.starts_with("http://") || clean_host.starts_with("https://") {
                clean_host.to_string()
            } else {
                format!("https://{clean_host}")
            };
            ProtocolConfig::Web(WebConfig {
                url,
                ..WebConfig::default()
            })
        }
        Protocol::AnyDesk | Protocol::RustDesk => ProtocolConfig::ExternalApp(ExternalAppConfig {
            remote_id: strip_port_suffix(clean_host).to_string(),
            custom_args: domain_opt,
        }),
    }
}

pub(crate) fn build_v1_wol(row: &V1ConnRow) -> VaultResult<Option<WolConfig>> {
    match (&row.wol_host, &row.wol_mac) {
        (Some(host), Some(mac)) if !host.trim().is_empty() && !mac.trim().is_empty() => {
            let port = row
                .wol_port
                .and_then(|p| u16::try_from(p).ok())
                .filter(|&p| p > 0)
                .unwrap_or(malvision_core::DEFAULT_WOL_PORT);
            let cfg = WolConfig {
                host: host.trim().to_string(),
                mac: mac.trim().to_string(),
                port,
            };
            if cfg.validate().is_ok() {
                Ok(Some(cfg))
            } else {
                Ok(None)
            }
        }
        _ => Ok(None),
    }
}

pub(crate) fn fallback_name(raw: &str, default: &str) -> String {
    let t = raw.trim();
    if t.is_empty() {
        default.to_string()
    } else {
        t.to_string()
    }
}
