use chrono::Utc;
use malvision_core::{
    Connection, ConnectionId, Folder, FolderId, FolderSortMode, Protocol, ProtocolConfig,
    RdpConfig, VaultId, VaultKind,
};
use malvision_crypto::{KdfParams, SecretString, VaultKeyHeader, WindowsDpapiSealer};
use malvision_vault::schema::CURRENT_SCHEMA_VERSION;
use malvision_vault::{VaultManager, VaultStore};
use rusqlite::{Connection as SqlConnection, params};
use tempfile::tempdir;

fn make_folder(
    id: FolderId,
    vault_id: VaultId,
    parent_id: Option<FolderId>,
    name: &str,
    sort_order: i32,
    sort_mode: Option<FolderSortMode>,
) -> Folder {
    let now = Utc::now();
    Folder {
        id,
        vault_id,
        parent_id,
        name: name.to_string(),
        icon: None,
        color: None,
        notes_markdown: String::new(),
        sort_order,
        sort_mode,
        created_at: now,
        updated_at: now,
    }
}

fn make_conn(vault_id: VaultId, folder_id: FolderId, name: &str) -> Connection {
    let now = Utc::now();
    Connection {
        id: ConnectionId::new(),
        vault_id,
        folder_id: Some(folder_id),
        credential_id: None,
        name: name.to_string(),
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
    }
}

#[test]
fn recursive_sort_updates_subtree_and_isolates_siblings() {
    let dir = tempdir().expect("tempdir");
    let path = dir.path().join("sort_tree.mvault");
    let mut store = VaultStore::create_unprotected(&path, "TriTest", VaultKind::Personal)
        .expect("create store");
    let vid = store.vault_id();

    let a_id = FolderId::new();
    let a1_z_id = FolderId::new();
    let a1_a_id = FolderId::new();
    let a1a_id = FolderId::new();
    let b_id = FolderId::new();
    let b1_id = FolderId::new();

    // Target subtree A -> (A1-Z -> A1a, A1-A)
    store
        .create_folder(make_folder(a_id, vid, None, "A", 0, None))
        .expect("A");
    store
        .create_folder(make_folder(a1_z_id, vid, Some(a_id), "Zeta", 0, None))
        .expect("Zeta");
    store
        .create_folder(make_folder(a1_a_id, vid, Some(a_id), "Alpha", 1, None))
        .expect("Alpha");
    store
        .create_folder(make_folder(a1a_id, vid, Some(a1_z_id), "A1a", 0, None))
        .expect("A1a");

    // Sibling subtree B -> B1 preconfigured with NameDesc
    store
        .create_folder(make_folder(
            b_id,
            vid,
            None,
            "B",
            5,
            Some(FolderSortMode::NameDesc),
        ))
        .expect("B");
    store
        .create_folder(make_folder(
            b1_id,
            vid,
            Some(b_id),
            "B1",
            7,
            Some(FolderSortMode::NameDesc),
        ))
        .expect("B1");

    // Connections: 3 in A subtree, 1 in B subtree
    store
        .create_connection(make_conn(vid, a_id, "C1"), None)
        .expect("C1");
    store
        .create_connection(make_conn(vid, a1_z_id, "C2"), None)
        .expect("C2");
    store
        .create_connection(make_conn(vid, a1a_id, "C3"), None)
        .expect("C3");
    store
        .create_connection(make_conn(vid, b_id, "CB"), None)
        .expect("CB");

    let summary = store
        .sort_folder_recursive(a_id, FolderSortMode::ProtocolAsc)
        .expect("sort A");
    assert_eq!(summary.folders_updated, 4);
    assert_eq!(summary.connections_affected, 3);
    assert_eq!(summary.mode, FolderSortMode::ProtocolAsc);

    // Subtree A must all be ProtocolAsc
    for fid in [a_id, a1_z_id, a1_a_id, a1a_id] {
        let f = store.get_folder(fid).expect("get").expect("exists");
        assert_eq!(f.sort_mode, Some(FolderSortMode::ProtocolAsc));
    }

    // Sibling B & B1 must remain strictly untouched (mode and sort_order)
    let b = store.get_folder(b_id).expect("get").expect("exists");
    let b1 = store.get_folder(b1_id).expect("get").expect("exists");
    assert_eq!(b.sort_mode, Some(FolderSortMode::NameDesc));
    assert_eq!(b.sort_order, 5);
    assert_eq!(b1.sort_mode, Some(FolderSortMode::NameDesc));
    assert_eq!(b1.sort_order, 7);

    // Direct child sort_order inside A: Alpha (0) < Zeta (1) for ProtocolAsc
    let alpha = store.get_folder(a1_a_id).expect("get").expect("exists");
    let zeta = store.get_folder(a1_z_id).expect("get").expect("exists");
    assert_eq!(alpha.sort_order, 0);
    assert_eq!(zeta.sort_order, 1);

    // Applying NameDesc on A reverses direct child sort_order while keeping A's own sort_order
    store
        .sort_folder_recursive(a_id, FolderSortMode::NameDesc)
        .expect("sort A desc");
    let a = store.get_folder(a_id).expect("get").expect("exists");
    let alpha = store.get_folder(a1_a_id).expect("get").expect("exists");
    let zeta = store.get_folder(a1_z_id).expect("get").expect("exists");
    assert_eq!(a.sort_order, 0);
    assert_eq!(zeta.sort_order, 0);
    assert_eq!(alpha.sort_order, 1);

    // Persistence across close/reopen
    drop(store);
    let mut reopened = VaultStore::open(&path, false).expect("reopen");
    reopened.unlock_unprotected().expect("unlock");
    assert_eq!(
        reopened
            .get_folder(a1a_id)
            .expect("get")
            .expect("exists")
            .sort_mode,
        Some(FolderSortMode::NameDesc)
    );
    assert_eq!(
        reopened
            .get_folder(b_id)
            .expect("get")
            .expect("exists")
            .sort_mode,
        Some(FolderSortMode::NameDesc)
    );
}

#[test]
fn legacy_vault_without_sort_mode_column_opens_read_only_and_migrates_rw() {
    let dir = tempdir().expect("tempdir");
    let path = dir.path().join("legacy_v1.mvault");
    let vault_id = VaultId::new();
    let folder_id = FolderId::new();
    let (header, _key) = VaultKeyHeader::create_unprotected(vault_id);
    let header_json = serde_json::to_string(&header).expect("serialize header");
    let now = Utc::now().to_rfc3339();

    {
        let conn = SqlConnection::open(&path).expect("raw sqlite");
        conn.execute_batch(
            r#"
            CREATE TABLE vault_meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
            CREATE TABLE folders (
                id TEXT PRIMARY KEY,
                parent_id TEXT NULL,
                name TEXT NOT NULL,
                icon TEXT NULL,
                color TEXT NULL,
                notes_markdown TEXT NOT NULL,
                sort_order INTEGER NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );
            CREATE TABLE credentials (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                kind TEXT NOT NULL,
                username TEXT NOT NULL,
                domain TEXT NOT NULL,
                encrypted_secret BLOB NULL,
                description TEXT NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );
            CREATE TABLE connections (
                id TEXT PRIMARY KEY,
                folder_id TEXT NULL,
                credential_id TEXT NULL,
                name TEXT NOT NULL,
                protocol TEXT NOT NULL,
                host TEXT NOT NULL,
                port INTEGER NOT NULL,
                username TEXT NOT NULL,
                encrypted_secret BLOB NULL,
                protocol_config_json TEXT NOT NULL,
                wol_json TEXT NULL,
                icon TEXT NULL,
                color TEXT NULL,
                notes_markdown TEXT NOT NULL,
                is_priority INTEGER NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );
            CREATE TABLE tags (id TEXT PRIMARY KEY, name TEXT NOT NULL, color TEXT NOT NULL);
            CREATE TABLE connection_tags (
                connection_id TEXT NOT NULL,
                tag_id TEXT NOT NULL,
                PRIMARY KEY (connection_id, tag_id)
            );
            CREATE TABLE snippets (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                description TEXT NOT NULL,
                command TEXT NOT NULL,
                protocol_filter TEXT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );
            CREATE TABLE personal_overrides (
                target_kind TEXT NOT NULL,
                target_id TEXT NOT NULL,
                is_favorite INTEGER NOT NULL,
                is_pinned INTEGER NOT NULL,
                override_credential_id TEXT NULL,
                personal_notes_markdown TEXT NULL,
                custom_color TEXT NULL,
                last_connected_at TEXT NULL,
                updated_at TEXT NOT NULL,
                PRIMARY KEY (target_kind, target_id)
            );
            CREATE TABLE recent_connections (
                connection_id TEXT PRIMARY KEY,
                connected_at TEXT NOT NULL
            );
            "#,
        )
        .expect("legacy schema");
        conn.pragma_update(None, "user_version", CURRENT_SCHEMA_VERSION)
            .expect("user_version");
        conn.execute(
            "INSERT INTO vault_meta (key, value) VALUES (?1, ?2)",
            params!["vault_id", vault_id.to_string()],
        )
        .expect("meta id");
        conn.execute(
            "INSERT INTO vault_meta (key, value) VALUES (?1, ?2)",
            params!["vault_name", "Legacy"],
        )
        .expect("meta name");
        conn.execute(
            "INSERT INTO vault_meta (key, value) VALUES (?1, ?2)",
            params!["vault_kind", "personal"],
        )
        .expect("meta kind");
        conn.execute(
            "INSERT INTO vault_meta (key, value) VALUES (?1, ?2)",
            params!["key_header", header_json],
        )
        .expect("meta header");
        conn.execute(
            "INSERT INTO vault_meta (key, value) VALUES (?1, ?2)",
            params!["revision", "1"],
        )
        .expect("meta rev");
        conn.execute(
            "INSERT INTO vault_meta (key, value) VALUES (?1, ?2)",
            params!["created_at", now],
        )
        .expect("meta created");
        conn.execute(
            "INSERT INTO folders (id, parent_id, name, icon, color, notes_markdown, sort_order, created_at, updated_at)
             VALUES (?1, NULL, 'AncienDossier', NULL, NULL, '', 0, ?2, ?2)",
            params![folder_id.to_string(), now],
        )
        .expect("insert legacy folder");
    }

    // 1. Read-only open succeeds without altering the file
    {
        let mut ro = VaultStore::open(&path, true).expect("open ro");
        ro.unlock_unprotected().expect("unlock ro");
        let f = ro.get_folder(folder_id).expect("get ro").expect("exists");
        assert_eq!(f.name, "AncienDossier");
        assert_eq!(f.sort_mode, None);
    }

    // 2. Read-write open soft-migrates `sort_mode` and allows sorting
    {
        let mut rw = VaultStore::open(&path, false).expect("open rw");
        rw.unlock_unprotected().expect("unlock rw");
        let summary = rw
            .sort_folder_recursive(folder_id, FolderSortMode::LastConnectedDesc)
            .expect("sort migrated");
        assert_eq!(summary.folders_updated, 1);
        let f = rw.get_folder(folder_id).expect("get rw").expect("exists");
        assert_eq!(f.sort_mode, Some(FolderSortMode::LastConnectedDesc));
    }
}

#[test]
fn recursive_sort_enforces_admin_guard_on_shared_vault() {
    let dir = tempdir().expect("tempdir");
    let data_dir = dir.path().join("appdata");
    let shared_path = dir.path().join("shared_guarded.mvault");
    let sealer = WindowsDpapiSealer;
    let master_pw = SecretString::new("MasterPass#2026".to_string());
    let admin_pw = SecretString::new("AdminGuard#2026".to_string());
    let wrong_admin_pw = SecretString::new("WrongAdmin#2026".to_string());

    let mut mgr = VaultManager::initialize(&data_dir, &sealer).expect("init");
    let shared_id = mgr
        .register_and_create_vault(
            &shared_path,
            "Partagé Guardé",
            VaultKind::Shared,
            Some(&master_pw),
            KdfParams::fast_for_tests(),
            false,
            None,
            &sealer,
        )
        .expect("create shared");

    let folder_id = FolderId::new();
    mgr.create_folder(
        shared_id,
        make_folder(folder_id, shared_id, None, "Clients", 0, None),
    )
    .expect("create folder");

    mgr.set_vault_admin_guard(
        shared_id,
        &master_pw,
        None,
        &admin_pw,
        KdfParams::fast_for_tests(),
    )
    .expect("enable admin guard");

    // Missing admin password must fail without modifying sort_mode
    assert!(
        mgr.sort_folder_recursive(shared_id, folder_id, FolderSortMode::NameDesc, None)
            .is_err()
    );
    // Wrong admin password must fail
    assert!(
        mgr.sort_folder_recursive(
            shared_id,
            folder_id,
            FolderSortMode::NameDesc,
            Some(&wrong_admin_pw),
        )
        .is_err()
    );
    assert_eq!(
        mgr.store(shared_id)
            .expect("store")
            .get_folder(folder_id)
            .expect("get")
            .expect("exists")
            .sort_mode,
        None
    );

    // Valid admin password succeeds
    let summary = mgr
        .sort_folder_recursive(
            shared_id,
            folder_id,
            FolderSortMode::NameDesc,
            Some(&admin_pw),
        )
        .expect("sort with valid admin pw");
    assert_eq!(summary.folders_updated, 1);
    assert_eq!(
        mgr.store(shared_id)
            .expect("store")
            .get_folder(folder_id)
            .expect("get")
            .expect("exists")
            .sort_mode,
        Some(FolderSortMode::NameDesc)
    );
}
