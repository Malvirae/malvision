use std::collections::HashSet;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::time::{Duration, Instant};

use malvision_core::validate_host;

use crate::error::{NetError, NetResult};
use crate::types::DnsResult;

/// Résout un nom d'hôte ou une IP vers la liste dédupliquée d'adresses IPv4/IPv6.
pub async fn resolve_host(host: &str, timeout_ms: u64) -> NetResult<DnsResult> {
    let valid_host = validate_host(host)?;
    let started = Instant::now();
    let deadline = Duration::from_millis(timeout_ms.clamp(200, 15_000));

    let addrs: Vec<SocketAddr> =
        tokio::time::timeout(deadline, tokio::net::lookup_host((valid_host.as_str(), 0)))
            .await
            .map_err(|_| NetError::Timeout)?
            .map_err(|e| NetError::DnsFailed(format!("{valid_host} : {e}")))?
            .collect();

    if addrs.is_empty() {
        return Err(NetError::DnsFailed(format!(
            "aucune adresse retournée pour '{valid_host}'"
        )));
    }

    let mut seen = HashSet::new();
    let mut ipv4s = Vec::new();
    let mut ipv6s = Vec::new();

    for sa in addrs {
        let ip = sa.ip();
        if !seen.insert(ip) {
            continue;
        }
        match ip {
            IpAddr::V4(v4) => ipv4s.push(v4.to_string()),
            IpAddr::V6(v6) => ipv6s.push(v6.to_string()),
        }
    }

    ipv4s.extend(ipv6s);

    Ok(DnsResult {
        host: valid_host,
        addresses: ipv4s,
        latency_ms: started.elapsed().as_millis().min(u32::MAX as u128) as u32,
    })
}

/// Résout l'hôte en première adresse IPv4 disponible (pour `IcmpSendEcho` IPv4).
pub async fn resolve_first_ipv4(host: &str, timeout_ms: u64) -> NetResult<Ipv4Addr> {
    let valid_host = validate_host(host)?;
    if let Ok(ip) = valid_host.parse::<Ipv4Addr>() {
        return Ok(ip);
    }

    let deadline = Duration::from_millis(timeout_ms.clamp(200, 15_000));
    let addrs = tokio::time::timeout(deadline, tokio::net::lookup_host((valid_host.as_str(), 0)))
        .await
        .map_err(|_| NetError::Timeout)?
        .map_err(|e| NetError::DnsFailed(format!("{valid_host} : {e}")))?;

    for sa in addrs {
        if let IpAddr::V4(v4) = sa.ip() {
            return Ok(v4);
        }
    }

    Err(NetError::DnsFailed(format!(
        "aucune adresse IPv4 trouvée pour '{valid_host}' (ICMP IPv4 uniquement)"
    )))
}
