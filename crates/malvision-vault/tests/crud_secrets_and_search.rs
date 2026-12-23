use chrono::{Duration, Utc};
use malvision_core::{
    Connection, ConnectionId, Credential, CredentialId, CredentialKind, Folder, FolderId,
    OverrideTarget, PersonalOverride, Protocol, ProtocolConfig, RdpConfig, Snippet, SnippetId, Tag,
    TagId, VaultKind, WolConfig,
};
use malvision_crypto::{KdfParams, SecretString, WindowsDpapiSealer};
use tempfile::tempdir;

use malvision_vault::{FolderDeleteMode, SearchFilter, SecretSource, VaultError, VaultManager};

#[test]
fn folder_cycles_delete_modes_duplication_secret_priority_and_search() {
    let dir = tempdir().expect("tempdir");
    let data_dir = dir.path().join("appdata");
    let sealer = WindowsDpapiSealer;
    let mut mgr = VaultManager::initialize(&data_dir, &sealer).expect("init");
    let pid = mgr.personal_vault_id().expect("personal");
    let now = Utc::now();

    // 1. Folder cycles + PromoteChildrenToParent
    let f_a = FolderId::new();
    let f_b = FolderId::new();
    mgr.create_folder(
        pid,
        Folder {
            id: f_a,
            vault_id: pid,
            parent_id: None,
            name: "Folder A".into(),
            icon: None,
            color: None,
            notes_markdown: String::new(),
            sort_order: 0,
            sort_mode: None,
            created_at: now,
            updated_at: now,
        },
    )
    .expect("create A");
    mgr.create_folder(
        pid,
        Folder {
            id: f_b,
            vault_id: pid,
            parent_id: Some(f_a),
            name: "Folder B".into(),
            icon: None,
            color: None,
            notes_markdown: String::new(),
            sort_order: 1,
            sort_mode: None,
            created_at: now,
            updated_at: now,
        },
    )
    .expect("create B");

    let cycle_err = mgr
        .store_mut(pid)
        .expect("store")
        .move_folder(f_a, Some(f_b), 0)
        .expect_err("must reject cycle A -> B -> A");
    assert!(matches!(cycle_err, VaultError::FolderCycleDetected));

    mgr.store_mut(pid)
        .expect("store")
        .delete_folder(f_a, FolderDeleteMode::PromoteChildrenToParent)
        .expect("promote B to root");
    let b_after = mgr
        .store(pid)
        .expect("store")
        .get_folder(f_b)
        .expect("get B")
        .expect("B exists");
    assert_eq!(b_after.parent_id, None);

    // 2. Tags, Snippets & full Connection duplication with WoL + tags + inline secret
    let tag_prod = TagId::new();
    let tag_rdp = TagId::new();
    mgr.store_mut(pid)
        .expect("store")
        .upsert_tag(Tag {
            id: tag_prod,
            vault_id: pid,
            name: "production".into(),
            color: "#e11d48".into(),
        })
        .expect("tag 1");
    mgr.store_mut(pid)
        .expect("store")
        .upsert_tag(Tag {
            id: tag_rdp,
            vault_id: pid,
            name: "windows".into(),
            color: "#2563eb".into(),
        })
        .expect("tag 2");

    let snip_id = SnippetId::new();
    mgr.store_mut(pid)
        .expect("store")
        .create_snippet(Snippet {
            id: snip_id,
            vault_id: pid,
            name: "Disk Usage".into(),
            description: "Check space".into(),
            command: "df -h".into(),
            protocol_filter: Some(Protocol::Ssh),
            tags: vec![tag_prod],
            created_at: now,
            updated_at: now,
        })
        .expect("snippet");
    assert_eq!(
        mgr.store(pid)
            .expect("s")
            .list_snippets()
            .expect("snips")
            .len(),
        1
    );

    let shared_cred_id = CredentialId::new();
    mgr.create_credential(
        pid,
        Credential {
            id: shared_cred_id,
            vault_id: pid,
            name: "Corp Domain Cred".into(),
            kind: CredentialKind::Password,
            username: "jdoe".into(),
            domain: Some("CORP".into()),
            has_secret: true,
            description: String::new(),
            created_at: now,
            updated_at: now,
        },
        Some(&SecretString::new("cred_pw".into())),
    )
    .expect("cred");

    let conn_id = ConnectionId::new();
    mgr.create_connection(
        pid,
        Connection {
            id: conn_id,
            vault_id: pid,
            folder_id: Some(f_b),
            credential_id: Some(shared_cred_id),
            name: "ERP Primary".into(),
            protocol: Protocol::Rdp,
            host: "erp01.corp.local".into(),
            port: Some(3390),
            username: Some("erpadmin".into()),
            protocol_config: ProtocolConfig::Rdp(RdpConfig {
                domain: Some("CORP".into()),
                multi_monitor: true,
                ..RdpConfig::default()
            }),
            wol: Some(WolConfig {
                host: "192.168.10.255".into(),
                mac: "AA:BB:CC:DD:EE:FF".into(),
                port: 9,
            }),
            tags: vec![tag_prod, tag_rdp],
            icon: None,
            color: None,
            notes_markdown: "Finance SQL box".into(),
            is_priority: true,
            created_at: now,
            updated_at: now,
        },
        Some(&SecretString::new("inline_pw".into())),
    )
    .expect("conn");

    let copy = mgr
        .store_mut(pid)
        .expect("store")
        .duplicate_connection(conn_id, None)
        .expect("duplicate");
    assert_ne!(copy.id, conn_id);
    assert_eq!(copy.name, "ERP Primary (Copy)");
    assert_eq!(copy.tags.len(), 2);
    assert!(copy.wol.is_some());
    assert_eq!(
        mgr.store(pid)
            .expect("s")
            .decrypt_inline_secret(copy.id)
            .expect("dec")
            .expect("some")
            .expose_secret(),
        "inline_pw"
    );

    // 3. Secret priority: PersonalOverride > Inline > Credential
    let res_inline = mgr
        .resolve_effective_secret(conn_id)
        .expect("resolve")
        .expect("some");
    assert_eq!(res_inline.source, SecretSource::ConnectionInline(conn_id));
    assert_eq!(res_inline.secret.expose_secret(), "inline_pw");

    let ov_cred_id = CredentialId::new();
    mgr.create_credential(
        pid,
        Credential {
            id: ov_cred_id,
            vault_id: pid,
            name: "Personal Override Cred".into(),
            kind: CredentialKind::Password,
            username: "axel".into(),
            domain: None,
            has_secret: true,
            description: String::new(),
            created_at: now,
            updated_at: now,
        },
        Some(&SecretString::new("override_pw".into())),
    )
    .expect("ov cred");

    mgr.upsert_personal_override(PersonalOverride {
        target: OverrideTarget::Connection(conn_id),
        source_vault_id: pid,
        is_favorite: true,
        is_pinned: false,
        override_credential_id: Some(ov_cred_id),
        personal_notes_markdown: Some("Primary billing node".into()),
        custom_color: None,
        last_connected_at: None,
        updated_at: now,
    })
    .expect("ov");

    let res_ov = mgr
        .resolve_effective_secret(conn_id)
        .expect("resolve ov")
        .expect("some");
    assert_eq!(res_ov.source, SecretSource::PersonalOverride(ov_cred_id));
    assert_eq!(res_ov.secret.expose_secret(), "override_pw");

    // Fallback to ConnectionCredential when override + inline are cleared
    mgr.upsert_personal_override(PersonalOverride {
        target: OverrideTarget::Connection(conn_id),
        source_vault_id: pid,
        is_favorite: true,
        is_pinned: false,
        override_credential_id: None,
        personal_notes_markdown: Some("Primary billing node".into()),
        custom_color: None,
        last_connected_at: None,
        updated_at: now,
    })
    .expect("clear ov cred");
    let orig = mgr
        .store(pid)
        .expect("s")
        .get_connection(conn_id)
        .expect("g")
        .expect("c");
    mgr.store_mut(pid)
        .expect("s")
        .update_connection(orig, malvision_vault::SecretUpdate::Clear)
        .expect("clear inline");
    let res_cred = mgr
        .resolve_effective_secret(conn_id)
        .expect("resolve cred")
        .expect("some");
    assert_eq!(
        res_cred.source,
        SecretSource::ConnectionCredential(shared_cred_id)
    );
    assert_eq!(res_cred.secret.expose_secret(), "cred_pw");

    // 4. Combined SearchFilter (searches tag names, personal notes, favorites, protocol, vault kind)
    let found = mgr
        .search(&SearchFilter {
            query: Some("billing".into()),
            protocol: Some(Protocol::Rdp),
            tag_ids: vec![tag_prod, tag_rdp],
            only_favorites: true,
            vault_kind: Some(VaultKind::Personal),
        })
        .expect("search");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].connection.id, conn_id);

    // 5. Recent connections cap at 50
    for i in 0..60_i64 {
        mgr.record_connection_used(ConnectionId::new(), now + Duration::seconds(i))
            .expect("rec");
    }
    let recents = mgr
        .store(pid)
        .expect("s")
        .list_recent_connections()
        .expect("list recents");
    assert_eq!(recents.len(), 50);

    // Verify fast KDF helper compiles cleanly if needed
    let _ = KdfParams::fast_for_tests();
}

#[test]
fn update_connection_switches_rdp_to_rustdesk_and_anydesk() {
    use malvision_core::ExternalAppConfig;
    use malvision_vault::SecretUpdate;

    let dir = tempdir().expect("tempdir");
    let data_dir = dir.path().join("appdata");
    let sealer = WindowsDpapiSealer;
    let mut mgr = VaultManager::initialize(&data_dir, &sealer).expect("init");
    let pid = mgr.personal_vault_id().expect("personal");
    let now = Utc::now();

    let conn_id = ConnectionId::new();
    mgr.create_connection(
        pid,
        Connection {
            id: conn_id,
            vault_id: pid,
            folder_id: None,
            credential_id: None,
            name: "2023SRV (HyperV)".into(),
            protocol: Protocol::Rdp,
            host: "431355810".into(),
            port: Some(3389),
            username: Some("admin".into()),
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
    .expect("create rdp");

    let mut as_rustdesk = mgr
        .store(pid)
        .expect("store")
        .get_connection(conn_id)
        .expect("get")
        .expect("exists");
    as_rustdesk.protocol = Protocol::RustDesk;
    as_rustdesk.host = "431355810".into();
    as_rustdesk.port = None;
    as_rustdesk.username = None;
    as_rustdesk.protocol_config = ProtocolConfig::ExternalApp(ExternalAppConfig {
        remote_id: "431355810".into(),
        custom_args: None,
    });
    mgr.store_mut(pid)
        .expect("store")
        .update_connection(as_rustdesk, SecretUpdate::Keep)
        .expect("update to rustdesk");

    let reloaded_rst = mgr
        .store(pid)
        .expect("store")
        .get_connection(conn_id)
        .expect("get")
        .expect("exists");
    assert_eq!(reloaded_rst.protocol, Protocol::RustDesk);
    assert_eq!(reloaded_rst.port, None);
    assert_eq!(reloaded_rst.host, "431355810");
    assert!(matches!(
        &reloaded_rst.protocol_config,
        ProtocolConfig::ExternalApp(cfg) if cfg.remote_id == "431355810"
    ));

    let mut as_anydesk = reloaded_rst;
    as_anydesk.protocol = Protocol::AnyDesk;
    as_anydesk.host = "987 654 321".into();
    as_anydesk.port = None;
    as_anydesk.protocol_config = ProtocolConfig::ExternalApp(ExternalAppConfig {
        remote_id: "987 654 321".into(),
        custom_args: None,
    });
    mgr.store_mut(pid)
        .expect("store")
        .update_connection(as_anydesk, SecretUpdate::Keep)
        .expect("update to anydesk");

    let reloaded_any = mgr
        .store(pid)
        .expect("store")
        .get_connection(conn_id)
        .expect("get")
        .expect("exists");
    assert_eq!(reloaded_any.protocol, Protocol::AnyDesk);
    assert_eq!(reloaded_any.port, None);
    assert_eq!(reloaded_any.host, "987 654 321");
    assert!(matches!(
        &reloaded_any.protocol_config,
        ProtocolConfig::ExternalApp(cfg) if cfg.remote_id == "987 654 321"
    ));
}
