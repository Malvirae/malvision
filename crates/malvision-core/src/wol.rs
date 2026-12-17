use std::net::{SocketAddr, ToSocketAddrs, UdpSocket};

use serde::{Deserialize, Serialize};

use crate::error::{CoreError, CoreResult};
use crate::validation::{parse_mac_address, validate_host, validate_port};

/// Port UDP standard pour le Magic Packet Wake-on-LAN.
pub const DEFAULT_WOL_PORT: u16 = 9;

/// Taille exacte d'un Magic Packet Wake-on-LAN (`6 x 0xFF` + `16 x MAC`).
pub const MAGIC_PACKET_LEN: usize = 102;

const fn default_wol_port() -> u16 {
    DEFAULT_WOL_PORT
}

/// Configuration Wake-on-LAN attachée à une connexion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WolConfig {
    pub host: String,
    pub mac: String,
    #[serde(default = "default_wol_port")]
    pub port: u16,
}

impl Default for WolConfig {
    fn default() -> Self {
        Self {
            host: String::new(),
            mac: String::new(),
            port: DEFAULT_WOL_PORT,
        }
    }
}

impl WolConfig {
    /// Valide l'hôte cible, l'adresse MAC et le port UDP.
    pub fn validate(&self) -> CoreResult<(String, [u8; 6], u16)> {
        let host = validate_host(&self.host)?;
        let mac = parse_mac_address(&self.mac)?;
        let port = validate_port(self.port)?;
        Ok((host, mac, port))
    }
}

/// Construit un Magic Packet Wake-on-LAN de 102 octets (`6 x 0xFF` + `16 x MAC`).
#[must_use]
pub fn build_magic_packet(mac: [u8; 6]) -> [u8; MAGIC_PACKET_LEN] {
    let mut packet = [0xFFu8; MAGIC_PACKET_LEN];
    for i in 0..16 {
        let offset = 6 + i * 6;
        packet[offset..offset + 6].copy_from_slice(&mac);
    }
    packet
}

/// Valide la configuration WoL, construit le Magic Packet et l'envoie en UDP.
/// Retourne la liste des adresses IP:port effectivement ciblées.
pub fn send_magic_packet(config: &WolConfig) -> CoreResult<Vec<SocketAddr>> {
    let (host, mac, port) = config.validate()?;
    let packet = build_magic_packet(mac);

    let targets: Vec<SocketAddr> = (host.as_str(), port)
        .to_socket_addrs()
        .map_err(|err| {
            CoreError::WolError(format!("impossible de résoudre '{host}:{port}': {err}"))
        })?
        .collect();

    if targets.is_empty() {
        return Err(CoreError::WolError(format!(
            "aucune adresse résolue pour '{host}:{port}'"
        )));
    }

    let mut sent_to = Vec::new();
    let mut last_err: Option<String> = None;

    for target in targets {
        let bind_addr = if target.is_ipv4() {
            "0.0.0.0:0"
        } else {
            "[::]:0"
        };

        match UdpSocket::bind(bind_addr) {
            Ok(sock) => {
                if let Err(err) = sock.set_broadcast(true) {
                    last_err = Some(format!("échec activation broadcast UDP: {err}"));
                    continue;
                }
                match sock.send_to(&packet, target) {
                    Ok(written) if written == MAGIC_PACKET_LEN => sent_to.push(target),
                    Ok(written) => {
                        last_err = Some(format!(
                            "envoi UDP incomplet vers {target} ({written}/{MAGIC_PACKET_LEN} octets)"
                        ));
                    }
                    Err(err) => {
                        last_err = Some(format!("échec envoi UDP vers {target}: {err}"));
                    }
                }
            }
            Err(err) => {
                last_err = Some(format!(
                    "impossible d'ouvrir le socket UDP ({bind_addr}): {err}"
                ));
            }
        }
    }

    if sent_to.is_empty() {
        return Err(CoreError::WolError(last_err.unwrap_or_else(|| {
            "échec d'envoi du paquet Wake-on-LAN".to_string()
        })));
    }

    Ok(sent_to)
}
