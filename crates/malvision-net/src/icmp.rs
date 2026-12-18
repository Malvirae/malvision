use std::net::Ipv4Addr;
use std::time::Duration;

use crate::dns::resolve_first_ipv4;
use crate::error::{NetError, NetResult};
use crate::types::{CancelToken, PingReply, TracerouteHop};

const DEFAULT_PAYLOAD: &[u8] = b"MalvisionNetProbe2026";

#[cfg(windows)]
mod win_icmp {
    use std::mem::size_of;
    use std::net::Ipv4Addr;

    use windows::Win32::Foundation::{GetLastError, HANDLE};
    use windows::Win32::NetworkManagement::IpHelper::{
        ICMP_ECHO_REPLY, IP_DEST_HOST_UNREACHABLE, IP_DEST_NET_UNREACHABLE, IP_OPTION_INFORMATION,
        IP_REQ_TIMED_OUT, IP_SUCCESS, IP_TTL_EXPIRED_TRANSIT, IcmpCloseHandle, IcmpCreateFile,
        IcmpSendEcho,
    };

    use super::DEFAULT_PAYLOAD;
    use crate::error::{NetError, NetResult};

    struct IcmpHandle(HANDLE);

    impl Drop for IcmpHandle {
        fn drop(&mut self) {
            unsafe {
                let _ = IcmpCloseHandle(self.0);
            }
        }
    }

    #[derive(Debug, Clone)]
    pub struct RawIcmpOutcome {
        pub status: u32,
        pub addr: Option<Ipv4Addr>,
        pub rtt_ms: u32,
        pub ttl: Option<u8>,
        pub error_msg: Option<String>,
    }

    pub fn send_echo_blocking(
        ipv4: Ipv4Addr,
        timeout_ms: u32,
        ttl: Option<u8>,
    ) -> NetResult<RawIcmpOutcome> {
        let handle = unsafe { IcmpCreateFile() }
            .map_err(|e| NetError::IcmpError(format!("IcmpCreateFile: {e}")))?;
        let _guard = IcmpHandle(handle);

        let dest_addr = u32::from_ne_bytes(ipv4.octets());
        let min_bytes = size_of::<ICMP_ECHO_REPLY>() + DEFAULT_PAYLOAD.len() + 64;
        let u64_len = min_bytes.div_ceil(size_of::<u64>());
        let mut reply_buf = vec![0u64; u64_len];
        let reply_size = (reply_buf.len() * size_of::<u64>()) as u32;

        let mut options = IP_OPTION_INFORMATION::default();
        let options_ptr = ttl.map(|t| {
            options.Ttl = t.max(1);
            &options as *const IP_OPTION_INFORMATION
        });

        let count = unsafe {
            IcmpSendEcho(
                handle,
                dest_addr,
                DEFAULT_PAYLOAD.as_ptr().cast(),
                DEFAULT_PAYLOAD.len() as u16,
                options_ptr,
                reply_buf.as_mut_ptr().cast(),
                reply_size,
                timeout_ms.max(100),
            )
        };

        let reply = unsafe { &*(reply_buf.as_ptr().cast::<ICMP_ECHO_REPLY>()) };

        if count == 0 {
            let win_err = unsafe { GetLastError().0 };
            let status = if reply.Status != 0 {
                reply.Status
            } else {
                win_err
            };
            return Ok(RawIcmpOutcome {
                status,
                addr: None,
                rtt_ms: reply.RoundTripTime,
                ttl: None,
                error_msg: Some(describe_ip_status(status)),
            });
        }

        let addr = (reply.Address != 0).then(|| Ipv4Addr::from(reply.Address.to_ne_bytes()));
        let ttl_val = (reply.Options.Ttl > 0).then_some(reply.Options.Ttl);
        let err = (reply.Status != IP_SUCCESS).then(|| describe_ip_status(reply.Status));

        Ok(RawIcmpOutcome {
            status: reply.Status,
            addr,
            rtt_ms: reply.RoundTripTime,
            ttl: ttl_val,
            error_msg: err,
        })
    }

    pub fn is_ttl_expired(status: u32) -> bool {
        status == IP_TTL_EXPIRED_TRANSIT
    }

    pub fn is_success(status: u32) -> bool {
        status == IP_SUCCESS
    }

    fn describe_ip_status(status: u32) -> String {
        match status {
            IP_REQ_TIMED_OUT => "Délai d'attente dépassé".to_string(),
            IP_TTL_EXPIRED_TRANSIT => "TTL expiré en transit".to_string(),
            IP_DEST_HOST_UNREACHABLE => "Hôte de destination injoignable".to_string(),
            IP_DEST_NET_UNREACHABLE => "Réseau de destination injoignable".to_string(),
            other => format!("Code ICMP {other}"),
        }
    }
}

#[cfg(not(windows))]
mod win_icmp {
    use std::net::Ipv4Addr;

    use crate::error::{NetError, NetResult};

    #[derive(Debug, Clone)]
    pub struct RawIcmpOutcome {
        pub status: u32,
        pub addr: Option<Ipv4Addr>,
        pub rtt_ms: u32,
        pub ttl: Option<u8>,
        pub error_msg: Option<String>,
    }

    pub fn send_echo_blocking(
        _ipv4: Ipv4Addr,
        _timeout_ms: u32,
        _ttl: Option<u8>,
    ) -> NetResult<RawIcmpOutcome> {
        Err(NetError::IcmpError(
            "ICMP natif Windows indisponible sur cet OS".to_string(),
        ))
    }

    pub fn is_ttl_expired(_status: u32) -> bool {
        false
    }

    pub fn is_success(_status: u32) -> bool {
        false
    }
}

/// Exécute un echo ICMP natif Windows sans fenêtre console ni droits admin.
pub async fn ping_once(
    ipv4: Ipv4Addr,
    seq: u16,
    timeout_ms: u64,
    ttl: Option<u8>,
) -> NetResult<PingReply> {
    let timeout = timeout_ms.clamp(100, 10_000) as u32;
    let outcome =
        tokio::task::spawn_blocking(move || win_icmp::send_echo_blocking(ipv4, timeout, ttl))
            .await
            .map_err(|e| NetError::IcmpError(format!("tâche ICMP échouée : {e}")))??;

    let success = win_icmp::is_success(outcome.status);
    Ok(PingReply {
        seq,
        success,
        addr: outcome.addr.map(|ip| ip.to_string()),
        rtt_ms: if success || win_icmp::is_ttl_expired(outcome.status) {
            Some(outcome.rtt_ms)
        } else {
            None
        },
        ttl: outcome.ttl,
        error: outcome.error_msg,
    })
}

/// Envoie `count` requêtes ICMP espacées d'environ 450 ms, annulable instantanément.
pub async fn run_ping<F>(
    host: &str,
    count: u16,
    timeout_ms: u64,
    cancel: CancelToken,
    mut on_reply: F,
) -> NetResult<Vec<PingReply>>
where
    F: FnMut(PingReply),
{
    let ipv4 = resolve_first_ipv4(host, timeout_ms.max(2000)).await?;
    let total = count.clamp(1, 32);
    let mut replies = Vec::with_capacity(usize::from(total));

    for seq in 1..=total {
        if cancel.is_cancelled() {
            return Err(NetError::Cancelled);
        }

        let reply = tokio::select! {
            () = cancel.cancelled() => return Err(NetError::Cancelled),
            res = ping_once(ipv4, seq, timeout_ms, None) => res?,
        };

        on_reply(reply.clone());
        replies.push(reply);

        if seq < total {
            tokio::select! {
                () = cancel.cancelled() => return Err(NetError::Cancelled),
                () = tokio::time::sleep(Duration::from_millis(450)) => {}
            }
        }
    }

    Ok(replies)
}

/// Effectue un traceroute ICMP TTL croissant (`1..=max_hops`), annulable instantanément.
pub async fn run_traceroute<F>(
    host: &str,
    max_hops: u8,
    timeout_ms: u64,
    cancel: CancelToken,
    mut on_hop: F,
) -> NetResult<Vec<TracerouteHop>>
where
    F: FnMut(TracerouteHop),
{
    let target_ip = resolve_first_ipv4(host, timeout_ms.max(2000)).await?;
    let target_str = target_ip.to_string();
    let max_ttl = max_hops.clamp(1, 40);
    let timeout = timeout_ms.clamp(200, 5_000) as u32;
    let mut hops = Vec::new();

    for ttl in 1..=max_ttl {
        if cancel.is_cancelled() {
            return Err(NetError::Cancelled);
        }

        let outcome = tokio::select! {
            () = cancel.cancelled() => return Err(NetError::Cancelled),
            res = tokio::task::spawn_blocking(move || {
                win_icmp::send_echo_blocking(target_ip, timeout, Some(ttl))
            }) => {
                res.map_err(|e| NetError::IcmpError(format!("tâche traceroute : {e}")))??
            }
        };

        let addr_str = outcome.addr.map(|ip| ip.to_string());
        let reached_target = win_icmp::is_success(outcome.status)
            || addr_str.as_deref() == Some(target_str.as_str());
        let has_reply =
            reached_target || win_icmp::is_ttl_expired(outcome.status) || addr_str.is_some();

        let hop = TracerouteHop {
            hop: ttl,
            addr: addr_str,
            rtt_ms: has_reply.then_some(outcome.rtt_ms),
            reached_target,
            timed_out: !has_reply,
        };
        on_hop(hop.clone());
        hops.push(hop);

        if reached_target {
            break;
        }
    }

    Ok(hops)
}
