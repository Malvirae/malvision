use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use russh::client::{self, Handle};
use russh::{ChannelMsg, Disconnect};
use tokio::net::TcpStream;
use tokio::sync::{Mutex as AsyncMutex, mpsc, watch};

use crate::error::{ProtocolError, ProtocolResult};
use crate::ssh::auth::authenticate_handle;
use crate::ssh::handler::{MalvisionSshHandler, PendingHostKeySlot};
use crate::ssh::known_hosts::KnownHostsStore;
use crate::ssh::tunnels::{JumpDialContext, connect_via_jump_host, start_port_forwards};
use crate::ssh::types::{SshCommand, SshConnectRequest, SshEvent};

/// Handle de contrôle thread-safe sur une session SSH en cours.
#[derive(Debug, Clone)]
pub struct SshSessionHandle {
    cmd_tx: mpsc::UnboundedSender<SshCommand>,
    cancel_tx: watch::Sender<bool>,
}

impl SshSessionHandle {
    pub fn write_bytes(&self, data: Vec<u8>) -> ProtocolResult<()> {
        self.cmd_tx
            .send(SshCommand::Write(data))
            .map_err(|_| ProtocolError::ChannelClosed("session terminée".into()))
    }

    pub fn resize(&self, cols: u16, rows: u16) -> ProtocolResult<()> {
        self.cmd_tx
            .send(SshCommand::Resize { cols, rows })
            .map_err(|_| ProtocolError::ChannelClosed("session terminée".into()))
    }

    pub fn respond_host_key(&self, accept: bool, remember: bool) -> ProtocolResult<()> {
        self.cmd_tx
            .send(SshCommand::HostKeyDecision { accept, remember })
            .map_err(|_| ProtocolError::ChannelClosed("session terminée".into()))
    }

    pub fn disconnect(&self) {
        let _ = self.cmd_tx.send(SshCommand::Disconnect);
        let _ = self.cancel_tx.send(true);
    }
}

/// Démarre une session SSH asynchrone complète sur `tokio`.
pub fn spawn_ssh_session(
    req: SshConnectRequest,
) -> (SshSessionHandle, mpsc::UnboundedReceiver<SshEvent>) {
    let (cmd_tx, cmd_rx) = mpsc::unbounded_channel();
    let (event_tx, event_rx) = mpsc::unbounded_channel();
    let (cancel_tx, cancel_rx) = watch::channel(false);

    let handle = SshSessionHandle {
        cmd_tx,
        cancel_tx: cancel_tx.clone(),
    };

    tokio::spawn(async move {
        if let Err(err) = run_session_task(req, cmd_rx, cancel_tx, cancel_rx, &event_tx).await {
            let msg = err.to_string();
            let _ = event_tx.send(SshEvent::Error(msg.clone()));
            let _ = event_tx.send(SshEvent::Disconnected(msg));
        }
    });

    (handle, event_rx)
}

async fn run_session_task(
    req: SshConnectRequest,
    mut cmd_rx: mpsc::UnboundedReceiver<SshCommand>,
    cancel_tx: watch::Sender<bool>,
    mut cancel_rx: watch::Receiver<bool>,
    event_tx: &mpsc::UnboundedSender<SshEvent>,
) -> ProtocolResult<()> {
    let known_hosts = KnownHostsStore::new(
        req.known_hosts_path
            .clone()
            .unwrap_or_else(KnownHostsStore::default_path),
    );
    let pending_decision: PendingHostKeySlot = Arc::new(AsyncMutex::new(None));
    let remote_forwards = Arc::new(Mutex::new(HashMap::new()));

    let handler = MalvisionSshHandler {
        host: req.host.clone(),
        port: req.port,
        known_hosts: known_hosts.clone(),
        event_tx: event_tx.clone(),
        pending_decision: Arc::clone(&pending_decision),
        remote_forwards: Arc::clone(&remote_forwards),
        cancel_rx: cancel_rx.clone(),
    };

    let mut connect_fut = Box::pin(establish_authenticated_session(
        &req,
        handler,
        known_hosts,
        event_tx.clone(),
        Arc::clone(&pending_decision),
        cancel_rx.clone(),
    ));

    let (mut ssh_handle, jump_handle) = loop {
        tokio::select! {
            res = &mut connect_fut => break res?,
            maybe_cmd = cmd_rx.recv() => {
                match maybe_cmd {
                    Some(SshCommand::HostKeyDecision { accept, remember }) => {
                        if let Some(tx) = pending_decision.lock().await.take() {
                            let _ = tx.send((accept, remember));
                        }
                    }
                    Some(SshCommand::Disconnect) | None => {
                        let _ = cancel_tx.send(true);
                        return Err(ProtocolError::Cancelled);
                    }
                    _ => {}
                }
            }
        }
    };

    let shared_handle = Arc::new(ssh_handle);
    let mut channel = shared_handle
        .channel_open_session()
        .await
        .map_err(|e| ProtocolError::ChannelClosed(e.to_string()))?;

    let cols = u32::from(req.cols.max(20));
    let rows = u32::from(req.rows.max(5));
    channel
        .request_pty(true, "xterm-256color", cols, rows, 0, 0, &[])
        .await
        .map_err(|e| ProtocolError::ChannelClosed(e.to_string()))?;
    channel
        .request_shell(true)
        .await
        .map_err(|e| ProtocolError::ChannelClosed(e.to_string()))?;

    start_port_forwards(
        &shared_handle,
        &req.port_forwards,
        &remote_forwards,
        event_tx,
        &cancel_rx,
    )
    .await;

    let _ = event_tx.send(SshEvent::Connected);

    if let Some(cmd) = req.startup_command.as_deref()
        && !cmd.trim().is_empty()
    {
        let mut line = cmd.as_bytes().to_vec();
        if !line.ends_with(b"\n") && !line.ends_with(b"\r") {
            line.push(b'\r');
        }
        let _ = channel.data(&line[..]).await;
    }

    let mut out_buf = Vec::with_capacity(4096);
    let flush_sleep = tokio::time::sleep(Duration::from_millis(8));
    tokio::pin!(flush_sleep);
    let mut flush_armed = false;
    let disconnect_reason: String;

    loop {
        tokio::select! {
            _ = cancel_rx.changed() => {
                disconnect_reason = "Session fermée".into();
                break;
            }
            cmd = cmd_rx.recv() => {
                match cmd {
                    Some(SshCommand::Write(bytes)) => {
                        if !bytes.is_empty() && channel.data(&bytes[..]).await.is_err() {
                            disconnect_reason = "Canal SSH fermé".into();
                            break;
                        }
                    }
                    Some(SshCommand::Resize { cols, rows }) => {
                        let _ = channel.window_change(u32::from(cols.max(20)), u32::from(rows.max(5)), 0, 0).await;
                    }
                    Some(SshCommand::HostKeyDecision { accept, remember }) => {
                        if let Some(tx) = pending_decision.lock().await.take() {
                            let _ = tx.send((accept, remember));
                        }
                    }
                    Some(SshCommand::Disconnect) | None => {
                        disconnect_reason = "Déconnecté par l'utilisateur".into();
                        break;
                    }
                }
            }
            maybe_msg = channel.wait() => {
                match maybe_msg {
                    Some(ChannelMsg::Data { data }) | Some(ChannelMsg::ExtendedData { data, .. }) => {
                        out_buf.extend_from_slice(&data);
                        if out_buf.len() >= 16_384 {
                            flush_output(&mut out_buf, event_tx);
                            flush_armed = false;
                        } else if !flush_armed {
                            flush_sleep.as_mut().reset(tokio::time::Instant::now() + Duration::from_millis(8));
                            flush_armed = true;
                        }
                    }
                    Some(ChannelMsg::Eof) | Some(ChannelMsg::Close) | None => {
                        disconnect_reason = "Connexion fermée par l'hôte distant".into();
                        break;
                    }
                    _ => {}
                }
            }
            () = &mut flush_sleep, if flush_armed => {
                flush_output(&mut out_buf, event_tx);
                flush_armed = false;
            }
        }
    }

    flush_output(&mut out_buf, event_tx);
    let _ = channel.eof().await;
    let _ = cancel_tx.send(true);
    let _ = shared_handle
        .disconnect(Disconnect::ByApplication, "", "fr")
        .await;
    if let Some(jh) = jump_handle {
        let _ = jh.disconnect(Disconnect::ByApplication, "", "fr").await;
    }
    ssh_handle = match Arc::try_unwrap(shared_handle) {
        Ok(h) => h,
        Err(_) => return finish_disconnect(event_tx, disconnect_reason),
    };
    drop(ssh_handle);
    finish_disconnect(event_tx, disconnect_reason)
}

fn finish_disconnect(
    event_tx: &mpsc::UnboundedSender<SshEvent>,
    reason: String,
) -> ProtocolResult<()> {
    let _ = event_tx.send(SshEvent::Disconnected(reason));
    Ok(())
}

fn flush_output(buf: &mut Vec<u8>, event_tx: &mpsc::UnboundedSender<SshEvent>) {
    if !buf.is_empty() {
        let chunk = std::mem::take(buf);
        let _ = event_tx.send(SshEvent::Data(chunk));
    }
}

pub(crate) async fn establish_authenticated_session(
    req: &SshConnectRequest,
    handler: MalvisionSshHandler,
    known_hosts: KnownHostsStore,
    event_tx: mpsc::UnboundedSender<SshEvent>,
    pending_decision: PendingHostKeySlot,
    cancel_rx: watch::Receiver<bool>,
) -> ProtocolResult<(
    Handle<MalvisionSshHandler>,
    Option<Handle<MalvisionSshHandler>>,
)> {
    let config = Arc::new(client::Config {
        keepalive_interval: Some(Duration::from_secs(25)),
        keepalive_max: 3,
        nodelay: true,
        ..Default::default()
    });
    let timeout_dur = Duration::from_secs(req.connect_timeout_secs.max(3));

    let (mut ssh_handle, jump_handle) = if let Some(jump) = &req.jump_host {
        let (jh, stream) = connect_via_jump_host(
            jump,
            &req.host,
            req.port,
            JumpDialContext {
                known_hosts,
                event_tx,
                pending_decision,
                cancel_rx,
                timeout_secs: req.connect_timeout_secs,
            },
        )
        .await?;
        let handle = client::connect_stream(config, stream, handler)
            .await
            .map_err(|e| ProtocolError::ConnectionFailed(e.to_string()))?;
        (handle, Some(jh))
    } else {
        let tcp = tokio::time::timeout(
            timeout_dur,
            TcpStream::connect((req.host.as_str(), req.port)),
        )
        .await
        .map_err(|_| {
            ProtocolError::Timeout(format!(
                "délai dépassé lors de la connexion à {}:{}",
                req.host, req.port
            ))
        })?
        .map_err(|e| ProtocolError::ConnectionFailed(e.to_string()))?;
        let _ = tcp.set_nodelay(true);
        let handle = client::connect_stream(config, tcp, handler)
            .await
            .map_err(|e| ProtocolError::ConnectionFailed(e.to_string()))?;
        (handle, None)
    };

    authenticate_handle(&mut ssh_handle, &req.username, &req.auth).await?;
    Ok((ssh_handle, jump_handle))
}
