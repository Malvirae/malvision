use chrono::Utc;
use malvision_core::{
    Connection, ConnectionId, Credential, CredentialId, CredentialKind, Folder, FolderId,
    OverrideTarget, PersonalOverride, Protocol, ProtocolConfig, RdpConfig, VaultKind,
};
use malvision_crypto::{KdfParams, SecretString, WindowsDpapiSealer, sha256_file};
use tempfile::tempdir;

use malvision_vault::{FolderDeleteMode, VaultManager, VaultStore};

#[test]
fn personal_in_shared_and_overlay_never_touch_shared_file_and_handle_orphans() {
    let dir = tempdir().expect("tempdir");
    let data_dir = dir.path().join("appdata");
    let shared_path = dir.path().join("company_shared.mvault");
    let sealer = WindowsDpapiSealer;

    let mut mgr = VaultManager::initialize(&data_dir, &sealer).expect("init");
    let personal_id = mgr.personal_vault_id().expect("personal");

    let shared_id = mgr
        .register_and_create_vault(
            &shared_path,
            "Company Shared",
            VaultKind::Shared,
            None,
            KdfParams::fast_for_tests(),
            false,
            None,
            &sealer,
        )
        .expect("create shared");

    let now = Utc::now();
    let clients_id = FolderId::new();
    let acme_id = FolderId::new();
    mgr.create_folder(
        shared_id,
        Folder {
            id: clients_id,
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
    .expect("create Clients");
    mgr.create_folder(
        shared_id,
        Folder {
            id: acme_id,
            vault_id: shared_id,
            parent_id: Some(clients_id),
            name: "Acme".into(),
            icon: None,
            color: None,
            notes_markdown: String::new(),
            sort_order: 1,
            sort_mode: None,
            created_at: now,
            updated_at: now,
        },
    )
    .expect("create Acme");

    let shared_cred_id = CredentialId::new();
    mgr.create_credential(
        shared_id,
        Credential {
            id: shared_cred_id,
            vault_id: shared_id,
            name: "Acme Shared Cred".into(),
            kind: CredentialKind::Password,
            username: "svc-acme".into(),
            domain: None,
            has_secret: true,
            description: String::new(),
            created_at: now,
            updated_at: now,
        },
        Some(&SecretString::new("shared_pw".into())),
    )
    .expect("shared cred");

    let shared_conn_id = ConnectionId::new();
    mgr.create_connection(
        shared_id,
        Connection {
            id: shared_conn_id,
            vault_id: shared_id,
            folder_id: Some(acme_id),
            credential_id: Some(shared_cred_id),
            name: "Acme Prod RDP".into(),
            protocol: Protocol::Rdp,
            host: "rdp.acme.local".into(),
            port: None,
            username: Some("svc-acme".into()),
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
    .expect("shared conn");

    // Snapshot exact SHA-256 and revision of shared `.mvault` file before ALL personal operations.
    let hash_before = sha256_file(&shared_path).expect("sha before");
    let rev_before = mgr
        .store(shared_id)
        .expect("shared store")
        .current_revision()
        .expect("rev");

    // 1. Add personal credential + personal connection inside Shared folder `Acme`.
    let personal_cred_id = CredentialId::new();
    mgr.create_credential(
        personal_id,
        Credential {
            id: personal_cred_id,
            vault_id: personal_id,
            name: "My Admin Key".into(),
            kind: CredentialKind::Password,
            username: "axel-adm".into(),
            domain: None,
            has_secret: true,
            description: String::new(),
            created_at: now,
            updated_at: now,
        },
        Some(&SecretString::new("personal_override_pw".into())),
    )
    .expect("personal cred");

    let personal_conn_id = ConnectionId::new();
    mgr.create_connection(
        personal_id,
        Connection {
            id: personal_conn_id,
            vault_id: personal_id,
            folder_id: Some(acme_id),
            credential_id: Some(personal_cred_id),
            name: "My Acme Bastion".into(),
            protocol: Protocol::Ssh,
            host: "bastion.acme.local".into(),
            port: Some(22),
            username: Some("axel".into()),
            protocol_config: Protocol::Ssh.default_config(),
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
    .expect("personal conn in shared folder");

    // 2. Favorite + pin + override credential + personal notes + recent usage on shared connection.
    mgr.upsert_personal_override(PersonalOverride {
        target: OverrideTarget::Connection(shared_conn_id),
        source_vault_id: personal_id,
        is_favorite: true,
        is_pinned: true,
        override_credential_id: Some(personal_cred_id),
        personal_notes_markdown: Some("Use MFA token 2".into()),
        custom_color: Some("#ff5500".into()),
        last_connected_at: None,
        updated_at: now,
    })
    .expect("upsert override");
    mgr.record_connection_used(shared_conn_id, now)
        .expect("record usage");

    // STRICT CHECK: Shared file did not change by a single byte or revision!
    let hash_after = sha256_file(&shared_path).expect("sha after");
    let rev_after = mgr
        .store(shared_id)
        .expect("shared store")
        .current_revision()
        .expect("rev");
    assert_eq!(hash_before, hash_after);
    assert_eq!(rev_before, rev_after);

    // Merged workspace reflects `is_personal_in_shared` and overlay metadata.
    let ws = mgr.merged_workspace().expect("merged");
    let personal_merged = ws
        .connections
        .iter()
        .find(|c| c.connection.id == personal_conn_id)
        .expect("personal conn present");
    assert!(personal_merged.is_personal_in_shared);
    assert!(!personal_merged.is_orphaned_parent);
    assert_eq!(personal_merged.connection.folder_id, Some(acme_id));

    let shared_merged = ws
        .connections
        .iter()
        .find(|c| c.connection.id == shared_conn_id)
        .expect("shared conn present");
    assert!(shared_merged.is_favorite);
    assert!(shared_merged.is_pinned);
    assert_eq!(
        shared_merged.personal_notes_markdown.as_deref(),
        Some("Use MFA token 2")
    );
    assert_eq!(ws.recent_connections.len(), 1);

    // Now simulate a colleague deleting folder `Acme` on the shared vault!
    let mut colleague = VaultStore::open(&shared_path, false).expect("colleague open");
    colleague.unlock_unprotected().expect("unlock");
    colleague
        .delete_folder(acme_id, FolderDeleteMode::DeleteChildren)
        .expect("colleague delete Acme");

    let changed = mgr.poll_shared_vaults_for_changes().expect("poll");
    assert_eq!(changed, vec![shared_id]);

    // Personal connection inside deleted `Acme` is NEVER lost: promoted cleanly with `is_orphaned_parent == true`.
    let ws_after = mgr.merged_workspace().expect("merged after");
    let rescued = ws_after
        .connections
        .iter()
        .find(|c| c.connection.id == personal_conn_id)
        .expect("personal conn must survive");
    assert!(rescued.is_orphaned_parent);
    assert_eq!(rescued.connection.folder_id, None);
}
