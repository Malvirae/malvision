use std::collections::HashSet;
use std::path::PathBuf;
use std::time::Duration;

use chrono::Utc;
use malvision_core::{
    Connection, ConnectionId, CoreError, Credential, CredentialId, CredentialKind,
    ExternalAppConfig, FileTransferConfig, Folder, FolderId, KeyboardHookMode, OverrideTarget,
    PersonalOverride, PortForward, PortForwardKind, Protocol, ProtocolConfig, RdpConfig, Snippet,
    SnippetId, SshConfig, Tag, TagId, VaultDescriptor, VaultId, VaultKind, VaultProtection,
    WebConfig, WolConfig,
};

#[test]
fn uuidv7_generation_uniqueness_and_chronological_order() {
    let mut seen = HashSet::new();
    for _ in 0..200 {
        let id = ConnectionId::new();
        assert_eq!(id.as_uuid().get_version_num(), 7);
        assert!(seen.insert(id));
    }

    let id_early = FolderId::new();
    std::thread::sleep(Duration::from_millis(2));
    let id_late = FolderId::new();
    assert!(id_early < id_late, "UUIDv7 must sort chronologically");

    let text = id_early.to_string();
    let parsed = FolderId::parse(&text).expect("valid UUID string");
    assert_eq!(parsed, id_early);

    let bad = VaultId::parse("not-a-valid-uuid");
    assert!(matches!(bad, Err(CoreError::InvalidUuid { .. })));
}

#[test]
fn protocol_defaults_and_configs_json_roundtrip() {
    assert_eq!(Protocol::Rdp.default_port(), Some(3389));
    assert_eq!(Protocol::Ssh.default_port(), Some(22));
    assert_eq!(Protocol::Sftp.default_port(), Some(22));
    assert_eq!(Protocol::Ftps.default_port(), Some(21));
    assert_eq!(Protocol::Ftp.default_port(), Some(21));
    assert_eq!(Protocol::Web.default_port(), Some(443));
    assert_eq!(Protocol::AnyDesk.default_port(), None);
    assert_eq!(Protocol::RustDesk.default_port(), None);

    assert_eq!(
        serde_json::to_string(&Protocol::AnyDesk).expect("ser anydesk"),
        "\"anydesk\""
    );
    assert_eq!(
        serde_json::to_string(&Protocol::RustDesk).expect("ser rustdesk"),
        "\"rustdesk\""
    );
    assert_eq!(
        serde_json::from_str::<Protocol>("\"anydesk\"").expect("de anydesk"),
        Protocol::AnyDesk
    );
    assert_eq!(
        serde_json::from_str::<Protocol>("\"any_desk\"").expect("de any_desk alias"),
        Protocol::AnyDesk
    );
    assert_eq!(
        serde_json::from_str::<Protocol>("\"rustdesk\"").expect("de rustdesk"),
        Protocol::RustDesk
    );
    assert_eq!(
        serde_json::from_str::<Protocol>("\"rust_desk\"").expect("de rust_desk alias"),
        Protocol::RustDesk
    );

    let configs = vec![
        ProtocolConfig::Rdp(RdpConfig {
            domain: Some("CORP".to_string()),
            dynamic_resolution: false,
            custom_resolution: Some((1920, 1080)),
            redirect_clipboard: true,
            redirect_drives: true,
            redirect_audio: true,
            redirect_printers: false,
            multi_monitor: true,
            gateway_host: Some("rdgw.corp.local".to_string()),
            keyboard_hook_mode: KeyboardHookMode::InFullScreenOnly,
        }),
        ProtocolConfig::Ssh(SshConfig {
            private_key_credential_id: Some(CredentialId::new()),
            private_key_path: Some(r"C:\Users\Axel\.ssh\id_ed25519".to_string()),
            jump_host: Some("bastion@10.0.0.1:2222".to_string()),
            port_forwards: vec![
                PortForward {
                    kind: PortForwardKind::Local,
                    bind_address: "127.0.0.1".to_string(),
                    bind_port: 8080,
                    target_host: Some("10.10.10.5".to_string()),
                    target_port: Some(80),
                },
                PortForward {
                    kind: PortForwardKind::Remote,
                    bind_address: "0.0.0.0".to_string(),
                    bind_port: 9000,
                    target_host: Some("127.0.0.1".to_string()),
                    target_port: Some(3000),
                },
                PortForward {
                    kind: PortForwardKind::Dynamic,
                    bind_address: "127.0.0.1".to_string(),
                    bind_port: 1080,
                    target_host: None,
                    target_port: None,
                },
            ],
            startup_command: Some("htop".to_string()),
        }),
        ProtocolConfig::FileTransfer(FileTransferConfig {
            initial_remote_path: Some("/var/www/html".to_string()),
            passive_mode: true,
            accept_invalid_certs: true,
            timeout_secs: 45,
        }),
        ProtocolConfig::Web(WebConfig {
            url: "https://proxmox.internal:8006/".to_string(),
            ignore_cert_errors: true,
            isolated_session: true,
            custom_user_agent: Some("Malvision/2.0".to_string()),
        }),
        ProtocolConfig::ExternalApp(ExternalAppConfig {
            remote_id: "123 456 789".to_string(),
            custom_args: Some("--fullscreen".to_string()),
        }),
    ];

    for cfg in configs {
        let json = serde_json::to_string(&cfg).expect("serialize ProtocolConfig");
        let decoded: ProtocolConfig =
            serde_json::from_str(&json).expect("deserialize ProtocolConfig");
        assert_eq!(decoded, cfg);
    }
}

#[test]
fn vault_entities_and_personal_override_roundtrip_and_validation() {
    let now = Utc::now();
    let shared_vault_id = VaultId::new();
    let personal_vault_id = VaultId::new();

    let vault_desc = VaultDescriptor {
        id: shared_vault_id,
        name: "Infra Équipe".to_string(),
        path: PathBuf::from(r"\\nas\vaults\team.mvault"),
        kind: VaultKind::Shared,
        protection: VaultProtection::MasterPassword,
        remember_on_this_pc: true,
        lock_on_pc_lock: true,
        is_read_only: true,
        color: Some("#0078D4".to_string()),
    };
    assert!(vault_desc.validate().is_ok());

    let shared_folder_id = FolderId::new();
    let personal_subfolder = Folder {
        id: FolderId::new(),
        vault_id: personal_vault_id,
        parent_id: Some(shared_folder_id),
        name: "Mes raccourcis locaux".to_string(),
        icon: Some("folder-star".to_string()),
        color: Some("#FFB900".to_string()),
        notes_markdown: "# Notes".to_string(),
        sort_order: 1,
        sort_mode: None,
        created_at: now,
        updated_at: now,
    };
    assert!(personal_subfolder.validate().is_ok());

    let cred = Credential {
        id: CredentialId::new(),
        vault_id: personal_vault_id,
        name: "Admin Domaine".to_string(),
        kind: CredentialKind::Password,
        username: "admin".to_string(),
        domain: Some("CORP".to_string()),
        has_secret: true,
        description: "Compte admin".to_string(),
        created_at: now,
        updated_at: now,
    };
    assert!(cred.validate().is_ok());
    let cred_val = serde_json::to_value(&cred).expect("serialize Credential");
    let cred_obj = cred_val.as_object().expect("Credential JSON object");
    assert!(!cred_obj.contains_key("password"));
    assert!(!cred_obj.contains_key("secret"));
    assert!(!cred_obj.contains_key("encrypted_password"));
    assert_eq!(
        cred_obj.get("has_secret").and_then(|v| v.as_bool()),
        Some(true)
    );

    let tag = Tag {
        id: TagId::new(),
        vault_id: shared_vault_id,
        name: "Production".to_string(),
        color: "#E81123".to_string(),
    };
    assert!(tag.validate().is_ok());

    let snippet = Snippet {
        id: SnippetId::new(),
        vault_id: shared_vault_id,
        name: "Check systemd".to_string(),
        description: "Liste services en échec".to_string(),
        command: "systemctl --failed".to_string(),
        protocol_filter: Some(Protocol::Ssh),
        tags: vec![tag.id],
        created_at: now,
        updated_at: now,
    };
    assert!(snippet.validate().is_ok());

    let conn = Connection {
        id: ConnectionId::new(),
        vault_id: shared_vault_id,
        folder_id: Some(shared_folder_id),
        credential_id: Some(cred.id),
        name: "DC-01".to_string(),
        protocol: Protocol::Rdp,
        host: "10.0.1.10".to_string(),
        port: None,
        username: Some("jdupont".to_string()),
        protocol_config: Protocol::Rdp.default_config(),
        wol: Some(WolConfig {
            host: "10.0.1.255".to_string(),
            mac: "AA:BB:CC:DD:EE:FF".to_string(),
            port: 9,
        }),
        tags: vec![tag.id],
        icon: None,
        color: None,
        notes_markdown: "Contrôleur principal".to_string(),
        is_priority: true,
        created_at: now,
        updated_at: now,
    };
    assert_eq!(conn.effective_port(), Some(3389));
    assert!(conn.validate().is_ok());

    let override_conn = PersonalOverride {
        target: OverrideTarget::Connection(conn.id),
        source_vault_id: shared_vault_id,
        is_favorite: true,
        is_pinned: true,
        override_credential_id: Some(cred.id),
        personal_notes_markdown: Some("Note perso".to_string()),
        custom_color: Some("#107C10".to_string()),
        last_connected_at: Some(now),
        updated_at: now,
    };
    let ov_json = serde_json::to_string(&override_conn).expect("serialize PersonalOverride");
    let ov_dec: PersonalOverride =
        serde_json::from_str(&ov_json).expect("deserialize PersonalOverride");
    assert_eq!(ov_dec, override_conn);

    let override_folder = PersonalOverride {
        target: OverrideTarget::Folder(shared_folder_id),
        source_vault_id: shared_vault_id,
        is_favorite: false,
        is_pinned: true,
        override_credential_id: None,
        personal_notes_markdown: None,
        custom_color: None,
        last_connected_at: None,
        updated_at: now,
    };
    let ovf_json = serde_json::to_string(&override_folder).expect("serialize folder override");
    let ovf_dec: PersonalOverride =
        serde_json::from_str(&ovf_json).expect("deserialize folder override");
    assert_eq!(ovf_dec, override_folder);
}

#[test]
fn connection_validation_rejects_mismatched_config_or_dangerous_fields() {
    let now = Utc::now();
    let mut conn = Connection {
        id: ConnectionId::new(),
        vault_id: VaultId::new(),
        folder_id: None,
        credential_id: None,
        name: "Bad Conn".to_string(),
        protocol: Protocol::Ssh,
        host: "srv.example.com".to_string(),
        port: Some(22),
        username: None,
        protocol_config: ProtocolConfig::Rdp(RdpConfig::default()),
        wol: None,
        tags: vec![],
        icon: None,
        color: None,
        notes_markdown: String::new(),
        is_priority: false,
        created_at: now,
        updated_at: now,
    };
    assert!(matches!(
        conn.validate(),
        Err(CoreError::ValidationError { .. })
    ));

    conn.protocol_config = ProtocolConfig::Ssh(SshConfig {
        jump_host: Some("-oProxyCommand=calc".to_string()),
        ..SshConfig::default()
    });
    assert!(matches!(
        conn.validate(),
        Err(CoreError::InvalidHost { .. })
    ));

    conn.protocol_config = ProtocolConfig::Ssh(SshConfig::default());
    conn.port = Some(0);
    assert!(matches!(
        conn.validate(),
        Err(CoreError::InvalidPort { port: 0 })
    ));
}
