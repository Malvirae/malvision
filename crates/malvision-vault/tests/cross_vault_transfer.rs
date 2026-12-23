use chrono::Utc;
use malvision_core::{
    Connection, ConnectionId, Folder, FolderId, OverrideTarget, PersonalOverride, Protocol,
    ProtocolConfig, RdpConfig, Tag, TagId, VaultKind,
};
use malvision_crypto::{KdfParams, SecretString, WindowsDpapiSealer};
use tempfile::tempdir;

use malvision_vault::{SecretSource, VaultManager};

#[test]
fn move_and_duplicate_connection_across_vaults_preserves_secrets_tags_and_overlays() {
    let dir = tempdir().expect("tempdir");
    let data_dir = dir.path().join("appdata");
    let shared_path = dir.path().join("shared_xfer.mvault");
    let sealer = WindowsDpapiSealer;

    let mut mgr = VaultManager::initialize(&data_dir, &sealer).expect("init");
    let personal_id = mgr.personal_vault_id().expect("personal");
    let shared_id = mgr
        .register_and_create_vault(
            &shared_path,
            "Équipe",
            VaultKind::Shared,
            None,
            KdfParams::fast_for_tests(),
            false,
            None,
            &sealer,
        )
        .expect("create shared");

    let now = Utc::now();
    let shared_folder_id = FolderId::new();
    mgr.create_folder(
        shared_id,
        Folder {
            id: shared_folder_id,
            vault_id: shared_id,
            parent_id: None,
            name: "Clients".into(),
            icon: None,
            color: None,
            notes_markdown: String::new(),
            sort_order: 0,
            sort_mode: None,
            created_at: now,
            updated_at: now,
        },
    )
    .expect("shared folder");

    let tag_id = TagId::new();
    mgr.store_mut(shared_id)
        .expect("s")
        .upsert_tag(Tag {
            id: tag_id,
            vault_id: shared_id,
            name: "critique".into(),
            color: "#EF4444".into(),
        })
        .expect("tag");

    let conn_id = ConnectionId::new();
    mgr.create_connection(
        shared_id,
        Connection {
            id: conn_id,
            vault_id: shared_id,
            folder_id: Some(shared_folder_id),
            credential_id: None,
            name: "DC-Client".into(),
            protocol: Protocol::Rdp,
            host: "10.20.0.10".into(),
            port: Some(3389),
            username: Some("admin".into()),
            protocol_config: ProtocolConfig::Rdp(RdpConfig::default()),
            wol: None,
            tags: vec![tag_id],
            icon: None,
            color: None,
            notes_markdown: "Prod".into(),
            is_priority: true,
            created_at: now,
            updated_at: now,
        },
        Some(&SecretString::new("CrossVaultSecret!".into())),
    )
    .expect("create conn");

    mgr.upsert_personal_override(PersonalOverride {
        target: OverrideTarget::Connection(conn_id),
        source_vault_id: personal_id,
        is_favorite: true,
        is_pinned: true,
        override_credential_id: None,
        personal_notes_markdown: Some("Note perso conservée".into()),
        custom_color: None,
        last_connected_at: None,
        updated_at: now,
    })
    .expect("override");

    // 1. Duplicate from Shared -> Personal
    let dup = mgr
        .duplicate_connection_to_vault(conn_id, personal_id, None)
        .expect("duplicate to personal");
    assert_ne!(dup.id, conn_id);
    assert_eq!(dup.vault_id, personal_id);
    let dup_sec = mgr
        .resolve_effective_secret(dup.id)
        .expect("resolve dup")
        .expect("some");
    assert_eq!(dup_sec.secret.expose_secret(), "CrossVaultSecret!");
    assert_eq!(dup_sec.source_vault_id, personal_id);
    assert_eq!(dup.tags.len(), 1);
    assert!(
        mgr.store(personal_id)
            .expect("p")
            .list_tags()
            .expect("t")
            .iter()
            .any(|t| t.name == "critique")
    );

    // Original still in Shared
    assert!(
        mgr.store(shared_id)
            .expect("s")
            .get_connection(conn_id)
            .expect("g")
            .is_some()
    );

    // 2. Move original from Shared -> Personal (preserves ID, personal override & secret)
    let moved = mgr
        .move_connection_to_vault(conn_id, personal_id, None)
        .expect("move to personal");
    assert_eq!(moved.id, conn_id);
    assert_eq!(moved.vault_id, personal_id);
    assert!(
        mgr.store(shared_id)
            .expect("s")
            .get_connection(conn_id)
            .expect("g")
            .is_none()
    );

    let moved_sec = mgr
        .resolve_effective_secret(conn_id)
        .expect("resolve moved")
        .expect("some");
    assert_eq!(moved_sec.secret.expose_secret(), "CrossVaultSecret!");
    assert_eq!(moved_sec.source, SecretSource::ConnectionInline(conn_id));
    assert_eq!(moved_sec.source_vault_id, personal_id);

    let ws = mgr.merged_workspace().expect("ws");
    let merged_moved = ws
        .connections
        .iter()
        .find(|c| c.connection.id == conn_id)
        .expect("present");
    assert!(merged_moved.is_favorite);
    assert!(merged_moved.is_pinned);
    assert_eq!(
        merged_moved.personal_notes_markdown.as_deref(),
        Some("Note perso conservée")
    );
}
