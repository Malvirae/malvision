use std::sync::Arc;
use std::time::Duration;

use malvision_core::{PortForward, PortForwardKind};
use russh::ChannelStream;
use russh::client::{self, Handle, Msg};
use tokio::io::copy_bidirectional;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{mpsc, watch};

use crate::error::{ProtocolError, ProtocolResult};
use crate::ssh::auth::authenticate_handle;
use crate::ssh::handler::{MalvisionSshHandler, PendingHostKeySlot, RemoteForwardMap};
use crate::ssh::known_hosts::KnownHostsStore;
use crate::ssh::types::{SshEvent, SshJumpConfig, TunnelStatusInfo};

/// Ouvre les tunnels configurés (`-L` / `-R`) liés à la session SSH active.
pub async fn start_port_forwards(
    handle: &Arc<Handle<MalvisionSshHandler>>,
    forwards: &[PortForward],
    remote_forwards: &RemoteForwardMap,
    event_tx: &mpsc::UnboundedSender<SshEvent>,
    cancel_rx: &watch::Receiver<bool>,
) {
    for (idx, pf) in forwards.iter().enumerate() {
        let id = format!("pf-{idx}");
        let spec = format_port_forward_spec(pf);

        match pf.kind {
            PortForwardKind::Local => {
                start_local_forward(
                    id,
                    spec,
                    pf,
                    Arc::clone(handle),
                    event_tx,
                    cancel_rx.clone(),
                )
                .await;
            }
            PortForwardKind::Remote => {
                start_remote_forward(id, spec, pf, handle, remote_forwards, event_tx).await;
            }
            PortForwardKind::Dynamic => {
                let _ = event_tx.send(SshEvent::TunnelStatus(TunnelStatusInfo {
                    id,
                    spec,
                    kind: PortForwardKind::Dynamic,
                    active: false,
                    error: Some("Redirection SOCKS5 dynamique non encore activée".into()),
                    bound_port: None,
                }));
            }
        }
    }
}

async fn start_local_forward(
    id: String,
    spec: String,
    pf: &PortForward,
    handle: Arc<Handle<MalvisionSshHandler>>,
    event_tx: &mpsc::UnboundedSender<SshEvent>,
    mut cancel_rx: watch::Receiver<bool>,
) {
    let target_host = pf.target_host.clone().unwrap_or_else(|| "127.0.0.1".into());
    let Some(target_port) = pf.target_port else {
        let _ = event_tx.send(SshEvent::TunnelStatus(TunnelStatusInfo {
            id,
            spec,
            kind: PortForwardKind::Local,
            active: false,
            error: Some("port cible manquant pour tunnel -L".into()),
            bound_port: None,
        }));
        return;
    };

    let listener = match TcpListener::bind((pf.bind_address.as_str(), pf.bind_port)).await {
        Ok(l) => l,
        Err(err) => {
            let _ = event_tx.send(SshEvent::TunnelStatus(TunnelStatusInfo {
                id,
                spec,
                kind: PortForwardKind::Local,
                active: false,
                error: Some(err.to_string()),
                bound_port: None,
            }));
            return;
        }
    };

    let actual_port = listener.local_addr().ok().map(|a| a.port());
    let _ = event_tx.send(SshEvent::TunnelStatus(TunnelStatusInfo {
        id: id.clone(),
        spec: spec.clone(),
        kind: PortForwardKind::Local,
        active: true,
        error: None,
        bound_port: actual_port,
    }));

    let ev_tx = event_tx.clone();
    tokio::spawn(async move {
        loop {
            tokio::select! {
                _ = cancel_rx.changed() => break,
                accepted = listener.accept() => {
                    let Ok((mut tcp, peer)) = accepted else {
                        break;
                    };
                    let handle_ref = Arc::clone(&handle);
                    let t_host = target_host.clone();
                    let mut conn_cancel = cancel_rx.clone();
                    let ev_err = ev_tx.clone();
                    let tun_id = id.clone();
                    let tun_spec = spec.clone();
                    tokio::spawn(async move {
                        match handle_ref
                            .channel_open_direct_tcpip(
                                t_host,
                                u32::from(target_port),
                                peer.ip().to_string(),
                                u32::from(peer.port()),
                            )
                            .await
                        {
                            Ok(channel) => {
                                let mut ssh_stream = channel.into_stream();
                                tokio::select! {
                                    _ = copy_bidirectional(&mut ssh_stream, &mut tcp) => {}
                                    _ = conn_cancel.changed() => {}
                                }
                            }
                            Err(err) => {
                                let _ = ev_err.send(SshEvent::TunnelStatus(TunnelStatusInfo {
                                    id: tun_id,
                                    spec: tun_spec,
                                    kind: PortForwardKind::Local,
                                    active: true,
                                    error: Some(err.to_string()),
                                    bound_port: actual_port,
                                }));
                            }
                        }
                    });
                }
            }
        }
    });
}

async fn start_remote_forward(
    id: String,
    spec: String,
    pf: &PortForward,
    handle: &Arc<Handle<MalvisionSshHandler>>,
    remote_forwards: &RemoteForwardMap,
    event_tx: &mpsc::UnboundedSender<SshEvent>,
) {
    let target_host = pf.target_host.clone().unwrap_or_else(|| "127.0.0.1".into());
    let Some(target_port) = pf.target_port else {
        let _ = event_tx.send(SshEvent::TunnelStatus(TunnelStatusInfo {
            id,
            spec,
            kind: PortForwardKind::Remote,
            active: false,
            error: Some("port cible manquant pour tunnel -R".into()),
            bound_port: None,
        }));
        return;
    };

    if let Ok(mut guard) = remote_forwards.lock() {
        guard.insert(
            (pf.bind_address.clone(), pf.bind_port),
            (target_host, target_port),
        );
    }

    match handle
        .tcpip_forward(&pf.bind_address, u32::from(pf.bind_port))
        .await
    {
        Ok(bound) => {
            let bound_u16 = u16::try_from(bound).ok().or(Some(pf.bind_port));
            if let Some(p) = bound_u16
                && p != pf.bind_port
                && let Ok(mut guard) = remote_forwards.lock()
                && let Some(target) = guard.get(&(pf.bind_address.clone(), pf.bind_port)).cloned()
            {
                guard.insert((pf.bind_address.clone(), p), target);
            }
            let _ = event_tx.send(SshEvent::TunnelStatus(TunnelStatusInfo {
                id,
                spec,
                kind: PortForwardKind::Remote,
                active: true,
                error: None,
                bound_port: bound_u16,
            }));
        }
        Err(err) => {
            let _ = event_tx.send(SshEvent::TunnelStatus(TunnelStatusInfo {
                id,
                spec,
                kind: PortForwardKind::Remote,
                active: false,
                error: Some(err.to_string()),
                bound_port: None,
            }));
        }
    }
}

/// Contexte partagé pour ouvrir un rebond SSH (`-J`).
pub struct JumpDialContext {
    pub known_hosts: KnownHostsStore,
    pub event_tx: mpsc::UnboundedSender<SshEvent>,
    pub pending_decision: PendingHostKeySlot,
    pub cancel_rx: watch::Receiver<bool>,
    pub timeout_secs: u64,
}

/// Établit un canal `direct-tcpip` à travers un hôte de rebond SSH (`-J`).
pub async fn connect_via_jump_host(
    jump: &SshJumpConfig,
    target_host: &str,
    target_port: u16,
    ctx: JumpDialContext,
) -> ProtocolResult<(Handle<MalvisionSshHandler>, ChannelStream<Msg>)> {
    let tcp = tokio::time::timeout(
        Duration::from_secs(ctx.timeout_secs.max(3)),
        TcpStream::connect((jump.host.as_str(), jump.port)),
    )
    .await
    .map_err(|_| {
        ProtocolError::Timeout(format!("JumpHost {}:{} injoignable", jump.host, jump.port))
    })?
    .map_err(|e| ProtocolError::ConnectionFailed(format!("JumpHost {} : {e}", jump.host)))?;

    let _ = tcp.set_nodelay(true);
    let config = Arc::new(client::Config {
        keepalive_interval: Some(Duration::from_secs(25)),
        keepalive_max: 3,
        nodelay: true,
        ..Default::default()
    });
    let handler = MalvisionSshHandler {
        host: jump.host.clone(),
        port: jump.port,
        known_hosts: ctx.known_hosts,
        event_tx: ctx.event_tx,
        pending_decision: ctx.pending_decision,
        remote_forwards: Arc::new(Default::default()),
        cancel_rx: ctx.cancel_rx,
    };

    let mut jump_handle = client::connect_stream(config, tcp, handler)
        .await
        .map_err(|e| ProtocolError::ConnectionFailed(format!("handshake JumpHost : {e}")))?;

    authenticate_handle(&mut jump_handle, &jump.username, &jump.auth).await?;

    let channel = jump_handle
        .channel_open_direct_tcpip(target_host, u32::from(target_port), "127.0.0.1", 0)
        .await
        .map_err(|e| {
            ProtocolError::TunnelError(format!(
                "direct-tcpip vers {target_host}:{target_port} refusé : {e}"
            ))
        })?;

    Ok((jump_handle, channel.into_stream()))
}

fn format_port_forward_spec(pf: &PortForward) -> String {
    let target = match (&pf.target_host, pf.target_port) {
        (Some(h), Some(p)) => format!("{h}:{p}"),
        (Some(h), None) => h.clone(),
        _ => "—".into(),
    };
    match pf.kind {
        PortForwardKind::Local => format!("-L {}:{} → {target}", pf.bind_address, pf.bind_port),
        PortForwardKind::Remote => format!("-R {}:{} ← {target}", pf.bind_address, pf.bind_port),
        PortForwardKind::Dynamic => format!("-D {}:{}", pf.bind_address, pf.bind_port),
    }
}
