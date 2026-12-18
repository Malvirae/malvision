use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use chrono::Utc;
use malvision_core::{
    Connection, ConnectionId, Protocol, ProtocolConfig, normalize_and_parse_web_url, validate_host,
};
use tokio::net::TcpStream;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

use crate::error::{NetError, NetResult};
use crate::types::{HostProbeResult, PortCheckResult, ProbeState, ProbeTarget};

pub const COMMON_ADMIN_PORTS: &[(u16, &str)] = &[
    (21, "FTP"),
    (22, "SSH/SFTP"),
    (80, "HTTP"),
    (443, "HTTPS"),
    (3389, "RDP"),
    (5900, "VNC"),
    (8006, "Proxmox"),
    (8443, "HTTPS Alt"),
];

/// Extrait `(host, port)` à sonder en TCP selon le protocole de la connexion.
/// Retourne `None` pour les protocoles P2P (`AnyDesk`, `RustDesk`).
#[must_use]
pub fn extract_probe_target(connection: &Connection) -> Option<(String, u16)> {
    match connection.protocol {
        Protocol::AnyDesk | Protocol::RustDesk => None,
        Protocol::Web => {
            if let ProtocolConfig::Web(ref web) = connection.protocol_config
                && let Ok((_url, host, port)) = normalize_and_parse_web_url(&web.url)
            {
                return Some((host, port));
            }
            let host = validate_host(&connection.host).ok()?;
            let port = connection.effective_port()?;
            Some((host, port))
        }
        Protocol::Rdp | Protocol::Ssh | Protocol::Sftp | Protocol::Ftps | Protocol::Ftp => {
            let host = validate_host(&connection.host).ok()?;
            let port = connection.effective_port()?;
            Some((host, port))
        }
    }
}

/// Sonde une cible TCP unique et mesure sa latence d'établissement de connexion.
pub async fn probe_tcp(
    connection_id: ConnectionId,
    host: &str,
    port: u16,
    timeout_ms: u64,
) -> HostProbeResult {
    let checked_at = Utc::now();
    let trimmed = host.trim();
    if trimmed.is_empty() || port == 0 {
        return HostProbeResult {
            connection_id,
            state: ProbeState::Offline,
            latency_ms: None,
            checked_at,
            detail: Some("Cible hôte/port invalide".to_string()),
        };
    }

    let timeout = Duration::from_millis(timeout_ms.clamp(250, 10_000));
    let started = Instant::now();
    let target = format_host_port_for_connect(trimmed, port);

    match tokio::time::timeout(timeout, TcpStream::connect(target)).await {
        Ok(Ok(_stream)) => HostProbeResult {
            connection_id,
            state: ProbeState::Online,
            latency_ms: Some(started.elapsed().as_millis().min(u32::MAX as u128) as u32),
            checked_at,
            detail: None,
        },
        Ok(Err(err)) => HostProbeResult {
            connection_id,
            state: ProbeState::Offline,
            latency_ms: None,
            checked_at,
            detail: Some(err.to_string()),
        },
        Err(_) => HostProbeResult {
            connection_id,
            state: ProbeState::Offline,
            latency_ms: None,
            checked_at,
            detail: Some("Délai dépassé".to_string()),
        },
    }
}

/// Sonde un lot de connexions avec concurrence bornée via `Semaphore`.
pub async fn probe_batch(
    targets: Vec<ProbeTarget>,
    timeout_ms: u64,
    max_concurrency: usize,
) -> Vec<HostProbeResult> {
    if targets.is_empty() {
        return Vec::new();
    }

    let concurrency = max_concurrency.clamp(1, 64);
    let semaphore = Arc::new(Semaphore::new(concurrency));
    let mut join_set = JoinSet::new();

    for target in targets {
        let permit_sem = Arc::clone(&semaphore);
        join_set.spawn(async move {
            let Ok(_permit) = permit_sem.acquire_owned().await else {
                return HostProbeResult {
                    connection_id: target.connection_id,
                    state: ProbeState::Offline,
                    latency_ms: None,
                    checked_at: Utc::now(),
                    detail: Some("Sémaphore fermé".to_string()),
                };
            };
            probe_tcp(target.connection_id, &target.host, target.port, timeout_ms).await
        });
    }

    let mut results = Vec::new();
    while let Some(res) = join_set.join_next().await {
        if let Ok(item) = res {
            results.push(item);
        }
    }
    results
}

/// Scanne plusieurs ports TCP en parallèle sur un même hôte (résolution DNS préalable unique).
pub async fn scan_ports(
    host: &str,
    ports: &[(u16, &str)],
    timeout_ms: u64,
) -> NetResult<Vec<PortCheckResult>> {
    let valid_host = validate_host(host)?;
    let deadline = Duration::from_millis(timeout_ms.clamp(250, 10_000));

    let resolved: Vec<SocketAddr> =
        tokio::time::timeout(deadline, tokio::net::lookup_host((valid_host.as_str(), 0)))
            .await
            .map_err(|_| NetError::Timeout)?
            .map_err(|e| NetError::DnsFailed(format!("{valid_host} : {e}")))?
            .collect();

    let first_ip = resolved
        .iter()
        .find(|sa| sa.is_ipv4())
        .or_else(|| resolved.first())
        .map(SocketAddr::ip)
        .ok_or_else(|| NetError::DnsFailed(format!("aucune adresse pour '{valid_host}'")))?;

    let mut unique_ports: BTreeMap<u16, String> = BTreeMap::new();
    for (port, label) in ports {
        if *port > 0 {
            unique_ports
                .entry(*port)
                .or_insert_with(|| (*label).to_string());
        }
    }

    let semaphore = Arc::new(Semaphore::new(20));
    let mut join_set = JoinSet::new();

    for (port, label) in unique_ports {
        let sem = Arc::clone(&semaphore);
        let addr = SocketAddr::new(first_ip, port);
        join_set.spawn(async move {
            let Ok(_permit) = sem.acquire_owned().await else {
                return PortCheckResult {
                    port,
                    label,
                    open: false,
                    latency_ms: None,
                };
            };
            let started = Instant::now();
            match tokio::time::timeout(deadline, TcpStream::connect(addr)).await {
                Ok(Ok(_)) => PortCheckResult {
                    port,
                    label,
                    open: true,
                    latency_ms: Some(started.elapsed().as_millis().min(u32::MAX as u128) as u32),
                },
                _ => PortCheckResult {
                    port,
                    label,
                    open: false,
                    latency_ms: None,
                },
            }
        });
    }

    let mut results = Vec::new();
    while let Some(res) = join_set.join_next().await {
        if let Ok(item) = res {
            results.push(item);
        }
    }
    results.sort_by_key(|item| item.port);
    Ok(results)
}

fn format_host_port_for_connect(host: &str, port: u16) -> String {
    if host.contains(':') && !host.starts_with('[') {
        format!("[{host}]:{port}")
    } else {
        format!("{host}:{port}")
    }
}
