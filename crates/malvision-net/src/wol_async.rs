use std::net::SocketAddr;
use std::time::{Duration, Instant};

use malvision_core::{MAGIC_PACKET_LEN, WolConfig, build_magic_packet};
use tokio::net::UdpSocket;

use crate::error::{NetError, NetResult};
use crate::tcp_probe::probe_tcp;
use crate::types::{CancelToken, ProbeState, WolWaitTick};

/// Envoie le Magic Packet Wake-on-LAN en asynchrone via `tokio::net::UdpSocket`.
pub async fn send_magic_packet_async(config: &WolConfig) -> NetResult<Vec<SocketAddr>> {
    let (host, mac, port) = config.validate()?;
    let packet = build_magic_packet(mac);

    let targets: Vec<SocketAddr> = tokio::net::lookup_host((host.as_str(), port))
        .await
        .map_err(|e| NetError::DnsFailed(format!("impossible de résoudre '{host}:{port}': {e}")))?
        .collect();

    if targets.is_empty() {
        return Err(NetError::DnsFailed(format!(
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

        match UdpSocket::bind(bind_addr).await {
            Ok(sock) => {
                if let Err(err) = sock.set_broadcast(true) {
                    last_err = Some(format!("échec activation broadcast UDP: {err}"));
                    continue;
                }
                match sock.send_to(&packet, target).await {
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
        return Err(NetError::Io(std::io::Error::other(
            last_err.unwrap_or_else(|| "échec d'envoi du paquet Wake-on-LAN".to_string()),
        )));
    }

    Ok(sent_to)
}

/// Envoie le Magic Packet WoL puis sonde périodiquement le port TCP jusqu'à mise en ligne.
pub async fn wake_and_wait<F>(
    wol_config: &WolConfig,
    probe_host: &str,
    probe_port: u16,
    max_wait_secs: u64,
    cancel: CancelToken,
    mut on_tick: F,
) -> NetResult<bool>
where
    F: FnMut(WolWaitTick),
{
    send_magic_packet_async(wol_config).await?;

    let wait_budget = max_wait_secs.clamp(4, 300);
    let started = Instant::now();
    let mut attempt: u32 = 0;

    loop {
        if cancel.is_cancelled() {
            return Err(NetError::Cancelled);
        }

        attempt = attempt.saturating_add(1);
        let probe = tokio::select! {
            () = cancel.cancelled() => return Err(NetError::Cancelled),
            res = probe_tcp(
                malvision_core::ConnectionId::new(),
                probe_host,
                probe_port,
                1400,
            ) => res,
        };

        let elapsed = started.elapsed().as_secs();
        let online = probe.state == ProbeState::Online;
        on_tick(WolWaitTick {
            attempt,
            elapsed_secs: elapsed,
            max_wait_secs: wait_budget,
            online,
            latency_ms: probe.latency_ms,
            detail: probe.detail.clone(),
        });

        if online {
            return Ok(true);
        }

        if elapsed >= wait_budget {
            return Ok(false);
        }

        tokio::select! {
            () = cancel.cancelled() => return Err(NetError::Cancelled),
            () = tokio::time::sleep(Duration::from_secs(2)) => {}
        }
    }
}
