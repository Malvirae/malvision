use chrono::Utc;
use malvision_core::{
    Connection, ConnectionId, Credential, CredentialId, CredentialKind, KeyboardHookMode, Protocol,
    ProtocolConfig, RdpConfig, VaultKind,
};
use malvision_crypto::{KdfParams, SecretString, WindowsDpapiSealer};
use malvision_protocols::rdp::RdpHostBounds;
use malvision_vault::VaultManager;
use tempfile::tempdir;

use super::build_rdp_config_from_resolved;
use crate::commands::cred_resolver::resolve_connection_from_manager;

#[test]
fn shared_vault_linked_credentials_forward_domain_and_split_prefix_for_rdp() {
    let dir = tempdir().expect("tempdir");
    let sealer = WindowsDpapiSealer;
    let mut mgr = VaultManager::initialize(dir.path(), &sealer).expect("init");
    let personal_id = mgr.personal_vault_id().expect("personal");

    let shared_path = dir.path().join("shared_team.mvault");
    let shared_pw = SecretString::new("TeamVaultPass!2026".to_string());
    let shared_id = mgr
        .register_and_create_vault(
            &shared_path,
            "Aloa Commun",
            VaultKind::Shared,
            Some(&shared_pw),
            KdfParams::fast_for_tests(),
            false,
            None,
            &sealer,
        )
        .expect("create shared");

    let now = Utc::now();

    // Credential 1: explicit domain field
    let cred1_id = CredentialId::new();
    mgr.create_credential(
        shared_id,
        Credential {
            id: cred1_id,
            vault_id: shared_id,
            name: "Admin Explicite".to_string(),
            kind: CredentialKind::Password,
            username: "Aloadm!n".to_string(),
            domain: Some("ALOACLI".to_string()),
            has_secret: true,
            description: String::new(),
            created_at: now,
            updated_at: now,
        },
        Some(&SecretString::new("SharedPass!1".to_string())),
    )
    .expect("cred1");

    // Credential 2: DOMAIN\username inside username field, domain = None
    let cred2_id = CredentialId::new();
    mgr.create_credential(
        shared_id,
        Credential {
            id: cred2_id,
            vault_id: shared_id,
            name: "Admin Préfixe".to_string(),
            kind: CredentialKind::Password,
            username: r"ALOACLI\Aloadm!n".to_string(),
            domain: None,
            has_secret: true,
            description: String::new(),
            created_at: now,
            updated_at: now,
        },
        Some(&SecretString::new("SharedPass!2".to_string())),
    )
    .expect("cred2");

    // Shared RDP connection 1 linked to cred1 with rdp.domain = None
    let conn1_id = ConnectionId::new();
    mgr.create_connection(
        shared_id,
        Connection {
            id: conn1_id,
            vault_id: shared_id,
            folder_id: None,
            credential_id: Some(cred1_id),
            name: "SRV-APP-01".to_string(),
            protocol: Protocol::Rdp,
            host: "10.0.0.10".to_string(),
            port: Some(3389),
            username: None,
            protocol_config: ProtocolConfig::Rdp(RdpConfig::default()),
            wol: None,
            tags: Vec::new(),
            icon: None,
            color: None,
            notes_markdown: String::new(),
            is_priority: false,
            created_at: now,
            updated_at: now,
        },
        None,
    )
    .expect("conn1");

    // Shared RDP connection 2 linked to cred2 with rdp.domain = None
    let conn2_id = ConnectionId::new();
    mgr.create_connection(
        shared_id,
        Connection {
            id: conn2_id,
            vault_id: shared_id,
            folder_id: None,
            credential_id: Some(cred2_id),
            name: "SRV-APP-02".to_string(),
            protocol: Protocol::Rdp,
            host: "10.0.0.11".to_string(),
            port: Some(3389),
            username: None,
            protocol_config: ProtocolConfig::Rdp(RdpConfig::default()),
            wol: None,
            tags: Vec::new(),
            icon: None,
            color: None,
            notes_markdown: String::new(),
            is_priority: false,
            created_at: now,
            updated_at: now,
        },
        None,
    )
    .expect("conn2");

    // Personal RDP connection cross-referencing shared credential 1
    let conn3_id = ConnectionId::new();
    mgr.create_connection(
        personal_id,
        Connection {
            id: conn3_id,
            vault_id: personal_id,
            folder_id: None,
            credential_id: Some(cred1_id),
            name: "Perso Cross Shared".to_string(),
            protocol: Protocol::Rdp,
            host: "10.0.0.12".to_string(),
            port: Some(3389),
            username: None,
            protocol_config: ProtocolConfig::Rdp(RdpConfig::default()),
            wol: None,
            tags: Vec::new(),
            icon: None,
            color: None,
            notes_markdown: String::new(),
            is_priority: false,
            created_at: now,
            updated_at: now,
        },
        None,
    )
    .expect("conn3");

    let bounds = RdpHostBounds {
        x: 0,
        y: 0,
        width: 1280,
        height: 720,
    };

    let (r1, _) = resolve_connection_from_manager(&mgr, conn1_id, "").expect("resolve 1");
    let cfg1 = build_rdp_config_from_resolved(r1, bounds, KeyboardHookMode::OnRemote).expect("c1");
    assert_eq!(cfg1.domain, "ALOACLI");
    assert_eq!(cfg1.username, "Aloadm!n");
    assert_eq!(
        cfg1.password.as_ref().map(|p| p.expose_secret()),
        Some("SharedPass!1")
    );

    let (r2, _) = resolve_connection_from_manager(&mgr, conn2_id, "").expect("resolve 2");
    let cfg2 = build_rdp_config_from_resolved(r2, bounds, KeyboardHookMode::OnRemote).expect("c2");
    assert_eq!(cfg2.domain, "ALOACLI");
    assert_eq!(cfg2.username, "Aloadm!n");
    assert_eq!(
        cfg2.password.as_ref().map(|p| p.expose_secret()),
        Some("SharedPass!2")
    );

    let (r3, _) = resolve_connection_from_manager(&mgr, conn3_id, "").expect("resolve 3");
    let cfg3 = build_rdp_config_from_resolved(r3, bounds, KeyboardHookMode::OnRemote).expect("c3");
    assert_eq!(cfg3.domain, "ALOACLI");
    assert_eq!(cfg3.username, "Aloadm!n");
    assert_eq!(
        cfg3.password.as_ref().map(|p| p.expose_secret()),
        Some("SharedPass!1")
    );
}

#[test]
fn rdp_state_registry_cleans_up_removed_and_cleared_sessions() {
    use crate::rdp_manager::RdpStateRegistry;
    use crate::sessions::SessionStatus;
    use uuid::Uuid;

    let mut reg = RdpStateRegistry::default();
    let s1 = Uuid::now_v7();
    let s2 = Uuid::now_v7();

    assert!(reg.try_begin_connecting(s1, "main".to_string()).is_ok());
    assert!(reg.try_begin_connecting(s1, "main".to_string()).is_err());
    reg.update_status(s1, SessionStatus::Connected, None, None);
    assert!(!reg.has_any_fullscreen());
    reg.set_fullscreen(s1, true);
    assert!(reg.has_any_fullscreen());
    reg.set_fullscreen(s1, false);
    assert!(!reg.has_any_fullscreen());
    let gen1 = reg.bump_display_gen(s1);
    assert!(reg.is_display_gen_current(s1, gen1));

    assert!(reg.try_begin_connecting(s2, "main".to_string()).is_ok());
    assert_eq!(reg.sessions_in_window("main").len(), 2);

    reg.remove_session(s1);
    assert!(reg.snapshot(s1).is_none());
    assert!(!reg.is_display_gen_current(s1, gen1));
    assert_eq!(reg.sessions_in_window("main"), vec![s2]);

    let drained = reg.clear_all();
    assert_eq!(drained, vec![s2]);
    assert!(reg.snapshot(s2).is_none());
    assert!(reg.sessions_in_window("main").is_empty());
}
