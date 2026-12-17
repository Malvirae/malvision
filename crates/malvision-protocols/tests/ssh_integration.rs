use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use malvision_core::{PortForward, PortForwardKind};
use malvision_crypto::SecretString;
use malvision_protocols::ssh::{
    HostKeyPromptKind, SshAuth, SshConnectRequest, SshEvent, spawn_ssh_session,
};
use russh::keys::ssh_key::LineEnding;
use russh::keys::ssh_key::private::Ed25519Keypair;
use russh::keys::{HashAlg, PrivateKey, PublicKey};
use russh::server::{Auth, ChannelOpenHandle, Msg, Server as _, Session, VerifiedPublicKey};
use russh::{Channel, ChannelId};
use tokio::io::{AsyncReadExt, AsyncWriteExt, copy_bidirectional};
use tokio::net::{TcpListener, TcpStream};

fn key_from_seed(seed_byte: u8) -> PrivateKey {
    let seed = [seed_byte; 32];
    PrivateKey::from(Ed25519Keypair::from_seed(&seed))
}

#[derive(Clone)]
struct MockSshServer {
    allowed_pubkey: PublicKey,
    shell_channel: Option<ChannelId>,
}

impl russh::server::Server for MockSshServer {
    type Handler = Self;

    fn new_client(&mut self, _: Option<SocketAddr>) -> Self {
        self.clone()
    }
}

impl russh::server::Handler for MockSshServer {
    type Error = russh::Error;

    async fn auth_password(&mut self, user: &str, password: &str) -> Result<Auth, Self::Error> {
        if user == "alice" && password == "pass123" {
            Ok(Auth::Accept)
        } else {
            Ok(Auth::reject())
        }
    }

    async fn auth_publickey(
        &mut self,
        user: &str,
        key: VerifiedPublicKey<'_>,
    ) -> Result<Auth, Self::Error> {
        if user == "alice"
            && key.public_key.fingerprint(HashAlg::Sha256)
                == self.allowed_pubkey.fingerprint(HashAlg::Sha256)
        {
            Ok(Auth::Accept)
        } else {
            Ok(Auth::reject())
        }
    }

    async fn channel_open_session(
        &mut self,
        channel: Channel<Msg>,
        reply: ChannelOpenHandle,
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        self.shell_channel = Some(channel.id());
        reply.accept().await;
        Ok(())
    }

    async fn pty_request(
        &mut self,
        channel: ChannelId,
        _term: &str,
        _col_width: u32,
        _row_height: u32,
        _pix_width: u32,
        _pix_height: u32,
        _modes: &[(russh::Pty, u32)],
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        session.channel_success(channel)?;
        Ok(())
    }

    async fn shell_request(
        &mut self,
        channel: ChannelId,
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        session.channel_success(channel)?;
        session.data(channel, b"READY\n".to_vec())?;
        Ok(())
    }

    async fn data(
        &mut self,
        channel: ChannelId,
        data: &[u8],
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        if Some(channel) == self.shell_channel {
            let mut resp = b"ECHO:".to_vec();
            resp.extend_from_slice(data);
            session.data(channel, resp)?;
        }
        Ok(())
    }

    async fn channel_open_direct_tcpip(
        &mut self,
        channel: Channel<Msg>,
        host_to_connect: &str,
        port_to_connect: u32,
        _originator_address: &str,
        _originator_port: u32,
        reply: ChannelOpenHandle,
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        reply.accept().await;
        let host = host_to_connect.to_string();
        let port = u16::try_from(port_to_connect).unwrap_or(0);
        tokio::spawn(async move {
            if let Ok(mut tcp) = TcpStream::connect((host.as_str(), port)).await {
                let mut stream = channel.into_stream();
                let _ = copy_bidirectional(&mut stream, &mut tcp).await;
            }
        });
        Ok(())
    }
}

async fn start_mock_ssh(host_key: PrivateKey, allowed_pubkey: PublicKey) -> u16 {
    let config = Arc::new(russh::server::Config {
        inactivity_timeout: Some(Duration::from_secs(60)),
        auth_rejection_time: Duration::from_millis(50),
        auth_rejection_time_initial: Some(Duration::from_millis(0)),
        keys: vec![host_key],
        ..Default::default()
    });
    let listener = TcpListener::bind(("127.0.0.1", 0))
        .await
        .expect("bind loopback ssh");
    let port = listener.local_addr().expect("local addr").port();
    let mut server = MockSshServer {
        allowed_pubkey,
        shell_channel: None,
    };
    tokio::spawn(async move {
        let _ = server.run_on_socket(config, &listener).await;
    });
    port
}

async fn start_mock_ssh_on_port(
    port: u16,
    host_key: PrivateKey,
    allowed_pubkey: PublicKey,
) -> tokio::task::JoinHandle<()> {
    let config = Arc::new(russh::server::Config {
        inactivity_timeout: Some(Duration::from_secs(60)),
        auth_rejection_time: Duration::from_millis(50),
        auth_rejection_time_initial: Some(Duration::from_millis(0)),
        keys: vec![host_key],
        ..Default::default()
    });
    let listener = TcpListener::bind(("127.0.0.1", port))
        .await
        .expect("rebind loopback ssh");
    let mut server = MockSshServer {
        allowed_pubkey,
        shell_channel: None,
    };
    tokio::spawn(async move {
        let _ = server.run_on_socket(config, &listener).await;
    })
}

async fn start_echo_tcp() -> u16 {
    let listener = TcpListener::bind(("127.0.0.1", 0))
        .await
        .expect("bind echo");
    let port = listener.local_addr().expect("echo addr").port();
    tokio::spawn(async move {
        loop {
            let Ok((mut sock, _)) = listener.accept().await else {
                break;
            };
            tokio::spawn(async move {
                let mut buf = [0u8; 1024];
                while let Ok(n) = sock.read(&mut buf).await {
                    if n == 0 {
                        break;
                    }
                    let _ = sock.write_all(&buf[..n]).await;
                }
            });
        }
    });
    port
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ssh_tofu_known_hosts_and_mismatch_detection() {
    let dir = tempfile::tempdir().expect("tempdir");
    let known_path = dir.path().join("known_hosts.json");
    let client_key = key_from_seed(11);
    let host_key_1 = key_from_seed(21);
    let host_key_2 = key_from_seed(22);

    let listener = TcpListener::bind(("127.0.0.1", 0))
        .await
        .expect("reserve port");
    let port = listener.local_addr().expect("addr").port();
    drop(listener);

    let server_task_1 =
        start_mock_ssh_on_port(port, host_key_1.clone(), client_key.public_key().clone()).await;

    // 1. First connection: Unknown host key -> accept & remember
    let (h1, mut ev1) = spawn_ssh_session(SshConnectRequest {
        host: "127.0.0.1".into(),
        port,
        username: "alice".into(),
        auth: SshAuth::Password(SecretString::new("pass123".into())),
        jump_host: None,
        port_forwards: vec![],
        startup_command: None,
        cols: 80,
        rows: 24,
        known_hosts_path: Some(known_path.clone()),
        connect_timeout_secs: 5,
    });

    let mut prompted_unknown = false;
    let mut connected_1 = false;
    while let Some(ev) = tokio::time::timeout(Duration::from_secs(8), ev1.recv())
        .await
        .expect("event timeout")
    {
        match ev {
            SshEvent::HostKeyPrompt(info) => {
                assert_eq!(info.kind, HostKeyPromptKind::Unknown);
                prompted_unknown = true;
                h1.respond_host_key(true, true).expect("respond");
            }
            SshEvent::Connected => {
                connected_1 = true;
                break;
            }
            SshEvent::Error(e) => panic!("unexpected error: {e}"),
            _ => {}
        }
    }
    assert!(prompted_unknown);
    assert!(connected_1);
    h1.disconnect();
    tokio::time::sleep(Duration::from_millis(80)).await;

    // 2. Reconnection on same server key: NO prompt
    let (h2, mut ev2) = spawn_ssh_session(SshConnectRequest {
        host: "127.0.0.1".into(),
        port,
        username: "alice".into(),
        auth: SshAuth::Password(SecretString::new("pass123".into())),
        jump_host: None,
        port_forwards: vec![],
        startup_command: None,
        cols: 80,
        rows: 24,
        known_hosts_path: Some(known_path.clone()),
        connect_timeout_secs: 5,
    });
    let mut connected_2 = false;
    while let Some(ev) = tokio::time::timeout(Duration::from_secs(8), ev2.recv())
        .await
        .expect("event timeout")
    {
        match ev {
            SshEvent::HostKeyPrompt(p) => panic!("unexpected prompt on trusted key: {p:?}"),
            SshEvent::Connected => {
                connected_2 = true;
                break;
            }
            SshEvent::Error(e) => panic!("unexpected error: {e}"),
            _ => {}
        }
    }
    assert!(connected_2);
    h2.disconnect();
    server_task_1.abort();
    tokio::time::sleep(Duration::from_millis(120)).await;

    // 3. Server key changed on same host:port -> Mismatch detected, reject aborts handshake
    let server_task_2 =
        start_mock_ssh_on_port(port, host_key_2.clone(), client_key.public_key().clone()).await;

    let (h3, mut ev3) = spawn_ssh_session(SshConnectRequest {
        host: "127.0.0.1".into(),
        port,
        username: "alice".into(),
        auth: SshAuth::Password(SecretString::new("pass123".into())),
        jump_host: None,
        port_forwards: vec![],
        startup_command: None,
        cols: 80,
        rows: 24,
        known_hosts_path: Some(known_path),
        connect_timeout_secs: 5,
    });

    let mut saw_mismatch = false;
    let mut saw_disconnected = false;
    while let Some(ev) = tokio::time::timeout(Duration::from_secs(8), ev3.recv())
        .await
        .expect("event timeout")
    {
        match ev {
            SshEvent::HostKeyPrompt(info) => {
                assert_eq!(info.kind, HostKeyPromptKind::Mismatch);
                assert!(info.expected_fingerprint.is_some());
                assert_ne!(
                    info.expected_fingerprint.as_deref(),
                    Some(info.fingerprint_sha256.as_str())
                );
                saw_mismatch = true;
                h3.respond_host_key(false, false).expect("reject");
            }
            SshEvent::Connected => panic!("must not connect after rejecting mismatched host key"),
            SshEvent::Disconnected(_) => {
                saw_disconnected = true;
                break;
            }
            _ => {}
        }
    }
    assert!(saw_mismatch);
    assert!(saw_disconnected);
    server_task_2.abort();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ssh_password_auth_and_pty_shell_echo() {
    let dir = tempfile::tempdir().expect("tempdir");
    let client_key = key_from_seed(31);
    let port = start_mock_ssh(key_from_seed(41), client_key.public_key().clone()).await;

    let (handle, mut events) = spawn_ssh_session(SshConnectRequest {
        host: "127.0.0.1".into(),
        port,
        username: "alice".into(),
        auth: SshAuth::Password(SecretString::new("pass123".into())),
        jump_host: None,
        port_forwards: vec![],
        startup_command: None,
        cols: 100,
        rows: 30,
        known_hosts_path: Some(dir.path().join("known_hosts.json")),
        connect_timeout_secs: 5,
    });

    let mut collected = Vec::new();
    let mut sent_input = false;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(8);
    while tokio::time::Instant::now() < deadline {
        if let Ok(Some(ev)) = tokio::time::timeout(Duration::from_secs(2), events.recv()).await {
            match ev {
                SshEvent::HostKeyPrompt(_) => {
                    handle.respond_host_key(true, false).expect("accept");
                }
                SshEvent::Connected => {
                    if !sent_input {
                        handle.write_bytes(b"uname -a\n".to_vec()).expect("write");
                        sent_input = true;
                    }
                }
                SshEvent::Data(chunk) => {
                    collected.extend_from_slice(&chunk);
                    let text = String::from_utf8_lossy(&collected);
                    if text.contains("READY") && text.contains("ECHO:uname -a") {
                        break;
                    }
                }
                SshEvent::Error(e) => panic!("unexpected error: {e}"),
                _ => {}
            }
        }
    }

    let final_text = String::from_utf8_lossy(&collected).to_string();
    assert!(
        final_text.contains("READY") && final_text.contains("ECHO:uname -a"),
        "received output was: {final_text}"
    );
    handle.disconnect();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ssh_ed25519_key_auth_and_local_port_forward() {
    let dir = tempfile::tempdir().expect("tempdir");
    let client_key = key_from_seed(51);
    let client_pem = client_key
        .to_openssh(LineEnding::LF)
        .expect("openssh pem")
        .to_string();
    let ssh_port = start_mock_ssh(key_from_seed(61), client_key.public_key().clone()).await;
    let echo_port = start_echo_tcp().await;

    let (handle, mut events) = spawn_ssh_session(SshConnectRequest {
        host: "127.0.0.1".into(),
        port: ssh_port,
        username: "alice".into(),
        auth: SshAuth::PrivateKeyPem {
            pem: SecretString::new(client_pem),
            passphrase: None,
        },
        jump_host: None,
        port_forwards: vec![PortForward {
            kind: PortForwardKind::Local,
            bind_address: "127.0.0.1".into(),
            bind_port: 0,
            target_host: Some("127.0.0.1".into()),
            target_port: Some(echo_port),
        }],
        startup_command: None,
        cols: 80,
        rows: 24,
        known_hosts_path: Some(dir.path().join("known_hosts.json")),
        connect_timeout_secs: 5,
    });

    let mut local_bound_port = None;
    let mut connected = false;
    while let Some(ev) = tokio::time::timeout(Duration::from_secs(8), events.recv())
        .await
        .expect("event timeout")
    {
        match ev {
            SshEvent::HostKeyPrompt(_) => {
                handle.respond_host_key(true, true).expect("accept");
            }
            SshEvent::TunnelStatus(tun) => {
                assert!(tun.active, "tunnel failed: {:?}", tun.error);
                local_bound_port = tun.bound_port;
            }
            SshEvent::Connected => {
                connected = true;
                if local_bound_port.is_some() {
                    break;
                }
            }
            SshEvent::Error(e) => panic!("unexpected error: {e}"),
            _ => {}
        }
        if connected && local_bound_port.is_some() {
            break;
        }
    }

    let bound = local_bound_port.expect("bound local port");
    let mut tcp = TcpStream::connect(("127.0.0.1", bound))
        .await
        .expect("connect forwarded port");
    tcp.write_all(b"hello-tunnel").await.expect("write tunnel");
    let mut buf = [0u8; 32];
    let n = tokio::time::timeout(Duration::from_secs(4), tcp.read(&mut buf))
        .await
        .expect("read timeout")
        .expect("read tunnel");
    assert_eq!(&buf[..n], b"hello-tunnel");

    handle.disconnect();
}
