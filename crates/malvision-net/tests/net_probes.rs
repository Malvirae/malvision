use std::net::Ipv4Addr;

use chrono::Utc;
use malvision_core::{
    Connection, ConnectionId, ExternalAppConfig, FileTransferConfig, Protocol, ProtocolConfig,
    RdpConfig, SshConfig, VaultId, WebConfig, WolConfig,
};
use malvision_net::{
    COMMON_ADMIN_PORTS, CancelToken, ProbeState, ProbeTarget, extract_probe_target, ping_once,
    probe_batch, probe_tcp, resolve_host, scan_ports, wake_and_wait,
};
use tokio::net::{TcpListener, UdpSocket};

fn sample_connection(
    protocol: Protocol,
    host: &str,
    port: Option<u16>,
    config: ProtocolConfig,
) -> Connection {
    let now = Utc::now();
    Connection {
        id: ConnectionId::new(),
        vault_id: VaultId::new(),
        folder_id: None,
        credential_id: None,
        name: format!("srv-{protocol:?}"),
        protocol,
        host: host.to_string(),
        port,
        username: None,
        protocol_config: config,
        wol: None,
        tags: Vec::new(),
        icon: None,
        color: None,
        notes_markdown: String::new(),
        is_priority: false,
        created_at: now,
        updated_at: now,
    }
}

#[test]
fn extract_probe_target_handles_all_8_protocols() {
    let rdp = sample_connection(
        Protocol::Rdp,
        "10.0.0.10",
        None,
        ProtocolConfig::Rdp(RdpConfig::default()),
    );
    assert_eq!(
        extract_probe_target(&rdp),
        Some(("10.0.0.10".to_string(), 3389))
    );

    let ssh = sample_connection(
        Protocol::Ssh,
        "10.0.0.11",
        Some(2222),
        ProtocolConfig::Ssh(SshConfig::default()),
    );
    assert_eq!(
        extract_probe_target(&ssh),
        Some(("10.0.0.11".to_string(), 2222))
    );

    let sftp = sample_connection(
        Protocol::Sftp,
        "10.0.0.12",
        None,
        ProtocolConfig::FileTransfer(FileTransferConfig::default()),
    );
    assert_eq!(
        extract_probe_target(&sftp),
        Some(("10.0.0.12".to_string(), 22))
    );

    let ftps = sample_connection(
        Protocol::Ftps,
        "10.0.0.13",
        None,
        ProtocolConfig::FileTransfer(FileTransferConfig::default()),
    );
    assert_eq!(
        extract_probe_target(&ftps),
        Some(("10.0.0.13".to_string(), 21))
    );

    let ftp = sample_connection(
        Protocol::Ftp,
        "10.0.0.14",
        Some(2121),
        ProtocolConfig::FileTransfer(FileTransferConfig::default()),
    );
    assert_eq!(
        extract_probe_target(&ftp),
        Some(("10.0.0.14".to_string(), 2121))
    );

    let web = sample_connection(
        Protocol::Web,
        "ignored.local",
        None,
        ProtocolConfig::Web(WebConfig {
            url: "https://192.168.1.249:8006/login".to_string(),
            ..WebConfig::default()
        }),
    );
    assert_eq!(
        extract_probe_target(&web),
        Some(("192.168.1.249".to_string(), 8006))
    );

    let anydesk = sample_connection(
        Protocol::AnyDesk,
        "123456789",
        None,
        ProtocolConfig::ExternalApp(ExternalAppConfig {
            remote_id: "123456789".to_string(),
            custom_args: None,
        }),
    );
    assert_eq!(extract_probe_target(&anydesk), None);

    let rustdesk = sample_connection(
        Protocol::RustDesk,
        "987654321",
        None,
        ProtocolConfig::ExternalApp(ExternalAppConfig {
            remote_id: "987654321".to_string(),
            custom_args: None,
        }),
    );
    assert_eq!(extract_probe_target(&rustdesk), None);
}

#[tokio::test]
async fn probe_tcp_and_batch_detect_open_and_closed_ports() {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind listener");
    let open_port = listener.local_addr().expect("local addr").port();

    let closed_listener = TcpListener::bind("127.0.0.1:0").await.expect("bind temp");
    let closed_port = closed_listener.local_addr().expect("closed addr").port();
    drop(closed_listener);

    let id_open = ConnectionId::new();
    let id_closed = ConnectionId::new();

    let single_open = probe_tcp(id_open, "127.0.0.1", open_port, 1500).await;
    assert_eq!(single_open.state, ProbeState::Online);
    assert!(single_open.latency_ms.is_some());

    let batch = probe_batch(
        vec![
            ProbeTarget {
                connection_id: id_open,
                host: "127.0.0.1".to_string(),
                port: open_port,
            },
            ProbeTarget {
                connection_id: id_closed,
                host: "127.0.0.1".to_string(),
                port: closed_port,
            },
        ],
        1000,
        20,
    )
    .await;

    assert_eq!(batch.len(), 2);
    let res_open = batch
        .iter()
        .find(|r| r.connection_id == id_open)
        .expect("open item");
    let res_closed = batch
        .iter()
        .find(|r| r.connection_id == id_closed)
        .expect("closed item");
    assert_eq!(res_open.state, ProbeState::Online);
    assert_eq!(res_closed.state, ProbeState::Offline);
}

#[tokio::test]
async fn scan_ports_and_dns_resolve_localhost() {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind listener");
    let open_port = listener.local_addr().expect("addr").port();

    let closed_listener = TcpListener::bind("127.0.0.1:0").await.expect("bind temp");
    let closed_port = closed_listener.local_addr().expect("closed").port();
    drop(closed_listener);

    let dns = resolve_host("localhost", 2000)
        .await
        .expect("resolve localhost");
    assert!(!dns.addresses.is_empty());

    let mut ports = vec![(open_port, "Test Open"), (closed_port, "Test Closed")];
    ports.extend_from_slice(&COMMON_ADMIN_PORTS[..1]);
    let scanned = scan_ports("127.0.0.1", &ports, 900)
        .await
        .expect("scan ports");
    let open_entry = scanned
        .iter()
        .find(|p| p.port == open_port)
        .expect("open entry");
    let closed_entry = scanned
        .iter()
        .find(|p| p.port == closed_port)
        .expect("closed entry");
    assert!(open_entry.open);
    assert!(!closed_entry.open);
}

#[tokio::test]
async fn native_windows_icmp_ping_loopback_succeeds() {
    let reply = ping_once(Ipv4Addr::LOCALHOST, 1, 1500, None)
        .await
        .expect("icmp ping_once");
    assert!(
        reply.success,
        "expected loopback ICMP success, got: {reply:?}"
    );
    assert_eq!(reply.addr.as_deref(), Some("127.0.0.1"));
}

#[tokio::test]
async fn wake_and_wait_sends_magic_packet_and_detects_tcp_online() {
    let udp_sink = UdpSocket::bind("127.0.0.1:0").await.expect("bind udp sink");
    let udp_port = udp_sink.local_addr().expect("udp addr").port();

    let tcp_listener = TcpListener::bind("127.0.0.1:0").await.expect("bind tcp");
    let tcp_port = tcp_listener.local_addr().expect("tcp addr").port();

    let wol = WolConfig {
        host: "127.0.0.1".to_string(),
        mac: "AA:BB:CC:DD:EE:FF".to_string(),
        port: udp_port,
    };

    let mut ticks = Vec::new();
    let online = wake_and_wait(&wol, "127.0.0.1", tcp_port, 6, CancelToken::new(), |tick| {
        ticks.push(tick);
    })
    .await
    .expect("wake_and_wait");

    assert!(online);
    assert!(!ticks.is_empty());
    assert!(ticks.last().is_some_and(|t| t.online));

    let mut pkt = [0u8; 128];
    let (len, _) = udp_sink
        .recv_from(&mut pkt)
        .await
        .expect("receive magic packet");
    assert_eq!(len, 102);
}
