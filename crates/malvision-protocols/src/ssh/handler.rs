use std::collections::HashMap;
use std::future::Future;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use russh::Channel;
use russh::client::{ChannelOpenHandle, Handler, Msg, Session};
use russh::keys::PublicKeyOrCertificate;
use tokio::io::copy_bidirectional;
use tokio::net::TcpStream;
use tokio::sync::{Mutex as AsyncMutex, mpsc, oneshot, watch};

use crate::ssh::known_hosts::{HostKeyCheck, KnownHostsStore};
use crate::ssh::types::{HostKeyPromptInfo, HostKeyPromptKind, SshEvent};

pub type RemoteForwardMap = Arc<Mutex<HashMap<(String, u16), (String, u16)>>>;
pub type PendingHostKeySlot = Arc<AsyncMutex<Option<oneshot::Sender<(bool, bool)>>>>;

pub struct MalvisionSshHandler {
    pub host: String,
    pub port: u16,
    pub known_hosts: KnownHostsStore,
    pub event_tx: mpsc::UnboundedSender<SshEvent>,
    pub pending_decision: PendingHostKeySlot,
    pub remote_forwards: RemoteForwardMap,
    pub cancel_rx: watch::Receiver<bool>,
}

impl MalvisionSshHandler {
    fn resolve_remote_target(&self, address: &str, port: u16) -> Option<(String, u16)> {
        let map = self.remote_forwards.lock().ok()?;
        if let Some(target) = map.get(&(address.to_string(), port)) {
            return Some(target.clone());
        }
        for wildcard in ["", "0.0.0.0", "127.0.0.1", "localhost", "::"] {
            if let Some(target) = map.get(&(wildcard.to_string(), port)) {
                return Some(target.clone());
            }
        }
        map.iter()
            .find(|((_, p), _)| *p == port)
            .map(|(_, target)| target.clone())
    }
}

impl Handler for MalvisionSshHandler {
    type Error = russh::Error;

    fn check_server_key(
        &mut self,
        server_public_key: &PublicKeyOrCertificate,
    ) -> impl Future<Output = Result<bool, Self::Error>> + Send {
        let pk = server_public_key.public_key();
        let host = self.host.clone();
        let port = self.port;
        let known_hosts = self.known_hosts.clone();
        let event_tx = self.event_tx.clone();
        let pending_decision = self.pending_decision.clone();
        let mut cancel_rx = self.cancel_rx.clone();

        async move {
            let prompt = match known_hosts.check_host_key(&host, port, &pk) {
                HostKeyCheck::Trusted => return Ok(true),
                HostKeyCheck::Unknown {
                    algorithm,
                    fingerprint_sha256,
                    key_base64,
                } => HostKeyPromptInfo {
                    kind: HostKeyPromptKind::Unknown,
                    host: host.clone(),
                    port,
                    algorithm,
                    fingerprint_sha256,
                    expected_fingerprint: None,
                    key_base64,
                },
                HostKeyCheck::Mismatch {
                    expected_fingerprint,
                    actual_fingerprint,
                    algorithm,
                    key_base64,
                } => HostKeyPromptInfo {
                    kind: HostKeyPromptKind::Mismatch,
                    host: host.clone(),
                    port,
                    algorithm,
                    fingerprint_sha256: actual_fingerprint,
                    expected_fingerprint: Some(expected_fingerprint),
                    key_base64,
                },
            };

            let (tx, rx) = oneshot::channel::<(bool, bool)>();
            {
                let mut slot = pending_decision.lock().await;
                *slot = Some(tx);
            }

            let _ = event_tx.send(SshEvent::HostKeyPrompt(prompt.clone()));

            let decision = tokio::select! {
                res = rx => res.unwrap_or((false, false)),
                _ = tokio::time::sleep(Duration::from_secs(120)) => (false, false),
                _ = cancel_rx.changed() => (false, false),
            };

            {
                let mut slot = pending_decision.lock().await;
                *slot = None;
            }

            let (accept, remember) = decision;
            if accept && remember {
                let _ = known_hosts.trust_host_key(
                    &host,
                    port,
                    prompt.algorithm,
                    prompt.fingerprint_sha256,
                    prompt.key_base64,
                );
            }
            Ok(accept)
        }
    }

    fn server_channel_open_forwarded_tcpip(
        &mut self,
        channel: Channel<Msg>,
        connected_address: &str,
        connected_port: u32,
        _originator_address: &str,
        _originator_port: u32,
        reply: ChannelOpenHandle,
        _session: &mut Session,
    ) -> impl Future<Output = Result<(), Self::Error>> + Send {
        let target = u16::try_from(connected_port)
            .ok()
            .and_then(|p| self.resolve_remote_target(connected_address, p));
        let mut cancel_rx = self.cancel_rx.clone();

        async move {
            let Some((target_host, target_port)) = target else {
                drop(reply);
                return Ok(());
            };
            reply.accept().await;
            tokio::spawn(async move {
                let Ok(mut tcp) = TcpStream::connect((target_host.as_str(), target_port)).await
                else {
                    return;
                };
                let mut ssh_stream = channel.into_stream();
                tokio::select! {
                    _ = copy_bidirectional(&mut ssh_stream, &mut tcp) => {}
                    _ = cancel_rx.changed() => {}
                }
            });
            Ok(())
        }
    }
}
