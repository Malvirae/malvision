use std::net::UdpSocket;
use std::time::Duration;

use malvision_core::{
    CoreError, DEFAULT_WOL_PORT, MAGIC_PACKET_LEN, WolConfig, build_magic_packet,
    format_mac_address, normalize_and_parse_web_url, parse_mac_address, sanitize_remote_id,
    send_magic_packet, validate_host, validate_non_empty_name, validate_port, validate_web_url,
};

#[test]
fn host_validation_accepts_valid_and_rejects_cli_injection() {
    assert_eq!(validate_host("192.168.1.10").unwrap(), "192.168.1.10");
    assert_eq!(
        validate_host("  srv-01.corp.local  ").unwrap(),
        "srv-01.corp.local"
    );
    assert_eq!(validate_host("[fe80::1]").unwrap(), "fe80::1");
    assert_eq!(validate_host("2001:db8::1").unwrap(), "2001:db8::1");

    // Rejet strict des hôtes commençant par '-' (protection injection SSH/CLI)
    for dangerous in ["-oProxyCommand=calc.exe", "-v", "-", "  -J attacker"] {
        assert!(
            matches!(validate_host(dangerous), Err(CoreError::InvalidHost { .. })),
            "host '{dangerous}' should be rejected"
        );
    }

    for invalid in [
        "",
        "   ",
        "host with space",
        "host\ncmd",
        "host\0null",
        "a..b",
        "-bad.local",
        "bad-.local",
        "[::1",
    ] {
        assert!(
            validate_host(invalid).is_err(),
            "host '{invalid}' should be invalid"
        );
    }
}

#[test]
fn port_and_name_validation() {
    assert!(matches!(
        validate_port(0),
        Err(CoreError::InvalidPort { port: 0 })
    ));
    assert_eq!(validate_port(1).unwrap(), 1);
    assert_eq!(validate_port(22).unwrap(), 22);
    assert_eq!(validate_port(3389).unwrap(), 3389);
    assert_eq!(validate_port(65535).unwrap(), 65535);

    assert_eq!(
        validate_non_empty_name("name", "  Bastion  ", 50).unwrap(),
        "Bastion"
    );
    assert!(validate_non_empty_name("name", "   ", 50).is_err());
    assert!(validate_non_empty_name("name", "abc\ndef", 50).is_err());
    assert!(validate_non_empty_name("name", "abcdef", 5).is_err());
}

#[test]
fn remote_id_sanitization_and_web_url_validation() {
    assert_eq!(sanitize_remote_id("123 456 789").unwrap(), "123 456 789");
    assert_eq!(
        sanitize_remote_id("pc-support@ad").unwrap(),
        "pc-support@ad"
    );
    assert_eq!(sanitize_remote_id("node_01.corp").unwrap(), "node_01.corp");

    for injected in [
        "",
        "-password",
        "123; calc.exe",
        "123 & whoami",
        "123 | notepad",
        "123\" --arg",
        "123'test",
        "`id`",
        "123\n456",
        "123$env",
    ] {
        assert!(
            matches!(
                sanitize_remote_id(injected),
                Err(CoreError::InvalidRemoteId { .. })
            ),
            "remote id '{injected}' should be rejected"
        );
    }

    assert_eq!(
        validate_web_url("https://panel.example.com:8443/admin?tab=1").unwrap(),
        "https://panel.example.com:8443/admin?tab=1"
    );
    assert_eq!(
        validate_web_url("http://[::1]:8080/").unwrap(),
        "http://[::1]:8080/"
    );

    for bad_url in [
        "",
        "javascript:alert(1)",
        "file:///C:/Windows/win.ini",
        "ftp://example.com",
        "https://",
        "https://-evil.com",
        "https://host with spaces.com",
    ] {
        assert!(
            validate_web_url(bad_url).is_err(),
            "url '{bad_url}' should be rejected"
        );
    }
}

#[test]
fn mac_parsing_formats_and_magic_packet_udp_roundtrip() {
    let expected = [0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF];
    assert_eq!(parse_mac_address("aa:bb:cc:dd:ee:ff").unwrap(), expected);
    assert_eq!(parse_mac_address("AA-BB-CC-DD-EE-FF").unwrap(), expected);
    assert_eq!(parse_mac_address("aabb.ccdd.eeff").unwrap(), expected);
    assert_eq!(parse_mac_address("AABBCCDDEEFF").unwrap(), expected);
    assert_eq!(format_mac_address(expected), "AA:BB:CC:DD:EE:FF");

    for bad_mac in [
        "",
        "AA:BB:CC:DD:EE",
        "AA:BB:CC:DD:EE:FF:00",
        "ZZ:BB:CC:DD:EE:FF",
        "A:ABBCCDDEEFF",
        "AA:BB-CC:DD:EE:FF",
    ] {
        assert!(
            matches!(
                parse_mac_address(bad_mac),
                Err(CoreError::InvalidMacAddress { .. })
            ),
            "mac '{bad_mac}' should fail"
        );
    }

    let pkt = build_magic_packet(expected);
    assert_eq!(pkt.len(), MAGIC_PACKET_LEN);
    assert_eq!(&pkt[0..6], &[0xFF; 6]);
    for i in 0..16 {
        assert_eq!(&pkt[6 + i * 6..12 + i * 6], &expected);
    }

    assert_eq!(DEFAULT_WOL_PORT, 9);

    let sock = UdpSocket::bind("127.0.0.1:0").expect("bind loopback UDP socket");
    sock.set_read_timeout(Some(Duration::from_secs(2)))
        .expect("set timeout");
    let port = sock.local_addr().expect("local addr").port();

    let cfg = WolConfig {
        host: "127.0.0.1".to_string(),
        mac: "AA-BB-CC-DD-EE-FF".to_string(),
        port,
    };
    let sent = send_magic_packet(&cfg).expect("send magic packet");
    assert_eq!(sent.len(), 1);

    let mut buf = [0u8; 128];
    let (n, _) = sock.recv_from(&mut buf).expect("receive magic packet");
    assert_eq!(n, MAGIC_PACKET_LEN);
    assert_eq!(&buf[..MAGIC_PACKET_LEN], &pkt);
}

#[test]
fn web_url_normalization_and_host_port_extraction() {
    assert_eq!(
        normalize_and_parse_web_url("https://192.168.1.249").unwrap(),
        (
            "https://192.168.1.249".to_string(),
            "192.168.1.249".to_string(),
            443
        )
    );
    assert_eq!(
        normalize_and_parse_web_url("http://192.168.1.1").unwrap(),
        (
            "http://192.168.1.1".to_string(),
            "192.168.1.1".to_string(),
            80
        )
    );
    assert_eq!(
        normalize_and_parse_web_url("https://192.168.1.249:8006/pve").unwrap(),
        (
            "https://192.168.1.249:8006/pve".to_string(),
            "192.168.1.249".to_string(),
            8006
        )
    );
    assert_eq!(
        normalize_and_parse_web_url("192.168.1.249").unwrap(),
        (
            "https://192.168.1.249".to_string(),
            "192.168.1.249".to_string(),
            443
        )
    );
    assert_eq!(
        normalize_and_parse_web_url("proxmox.lan:8006").unwrap(),
        (
            "https://proxmox.lan:8006".to_string(),
            "proxmox.lan".to_string(),
            8006
        )
    );
    assert_eq!(
        normalize_and_parse_web_url("http://[::1]:8080/ui").unwrap(),
        ("http://[::1]:8080/ui".to_string(), "::1".to_string(), 8080)
    );

    for bad in [
        "",
        "   ",
        "https://",
        "javascript:alert(1)",
        "ftp://example.com",
        "file:///C:/Windows/win.ini",
    ] {
        assert!(
            normalize_and_parse_web_url(bad).is_err(),
            "url '{bad}' should fail"
        );
    }
}
