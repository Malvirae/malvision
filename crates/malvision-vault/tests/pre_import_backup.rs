use std::fs;
use std::path::Path;

use chrono::Utc;
use malvision_core::{Connection, ConnectionId, Protocol, ProtocolConfig, RdpConfig, VaultKind};
use malvision_crypto::{KdfParams, SecretString, WindowsDpapiSealer, sha256_file};
use malvision_vault::{VaultManager, VaultStore};
use rusqlite::{Connection as SqlConnection, params};
use tempfile::tempdir;

fn create_v1_db_with_two_connections(path: &Path) {
    let db = SqlConnection::open(path).expect("open v1");
    db.execute_batch(
        "CREATE TABLE folders (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            parent_id INTEGER,
            name TEXT NOT NULL,
            sort_order INTEGER NOT NULL DEFAULT 0,
            is_expanded INTEGER NOT NULL DEFAULT 1,
            is_pinned INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE TABLE credentials (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            username TEXT NOT NULL DEFAULT '',
            domain TEXT,
            encrypted_password BLOB,
            description TEXT NOT NULL DEFAULT '',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE TABLE connections (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            folder_id INTEGER,
            credential_id INTEGER,
            name TEXT NOT NULL,
            protocol TEXT NOT NULL,
            host TEXT NOT NULL,
            port INTEGER NOT NULL DEFAULT 3389,
            username TEXT NOT NULL DEFAULT '',
            domain TEXT NOT NULL DEFAULT '',
            description TEXT NOT NULL DEFAULT '',
            is_favorite INTEGER NOT NULL DEFAULT 0,
            is_pinned INTEGER NOT NULL DEFAULT 0,
            save_password INTEGER NOT NULL DEFAULT 0,
            encrypted_password BLOB,
            dynamic_resolution INTEGER NOT NULL DEFAULT 1,
            redirect_clipboard INTEGER NOT NULL DEFAULT 1,
            sort_order INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            last_connected_at TEXT,
            is_priority INTEGER NOT NULL DEFAULT 0,
            wol_host TEXT,
            wol_mac TEXT,
            wol_port INTEGER
        );",
    )
    .expect("schema");

    let ts = "2026-02-01T12:00:00Z";
    db.execute(
        "INSERT INTO connections (
            folder_id, credential_id, name, protocol, host, port, username, domain,
            description, is_favorite, is_pinned, save_password, encrypted_password,
            dynamic_resolution, redirect_clipboard, sort_order, created_at, updated_at,
            is_priority
         ) VALUES
         (NULL, NULL, 'V1-Imported-A', 'RDP', '10.1.0.10', 3389, 'userA', 'DOMA', '', 0, 0, 0, NULL, 1, 1, 0, ?1, ?1, 0),
         (NULL, NULL, 'V1-Imported-B', 'SSH', '10.1.0.20', 22, 'root', '', '', 0, 0, 0, NULL, 0, 0, 1, ?1, ?1, 0)",
        params![ts],
    )
    .expect("insert");
}

fn seed_initial_connection(
    mgr: &mut VaultManager,
    vault_id: malvision_core::VaultId,
) -> ConnectionId {
    let id = ConnectionId::new();
    let now = Utc::now();
    mgr.create_connection(
        vault_id,
        Connection {
            id,
            vault_id,
            folder_id: None,
            credential_id: None,
            name: "Initial-Conn".to_string(),
            protocol: Protocol::Rdp,
            host: "10.0.0.1".to_string(),
            port: Some(3389),
            username: Some("admin".to_string()),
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
        Some(&SecretString::new("InitSecret!42".to_string())),
    )
    .expect("seed conn");
    id
}

#[test]
fn pre_import_backup_is_created_verified_and_restorable() {
    let dir = tempdir().expect("tempdir");
    let v1_path = dir.path().join("malvision.db");
    create_v1_db_with_two_connections(&v1_path);

    let sealer = WindowsDpapiSealer;
    let mut mgr = VaultManager::initialize(dir.path(), &sealer).expect("init");
    let vault_id = mgr.personal_vault_id().expect("personal");
    let init_id = seed_initial_connection(&mut mgr, vault_id);

    let report = mgr.import_v1_into(&v1_path, vault_id).expect("import v1");
    assert_eq!(report.connections_imported, 2);

    let backup_path_str = report.backup_path.expect("backup path present");
    let backup_path = Path::new(&backup_path_str);
    assert!(backup_path.exists());
    assert!(
        backup_path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.contains("_pre-import-v1_") && n.ends_with(".mvault"))
    );
    assert_eq!(
        backup_path
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str()),
        Some("backups")
    );

    // Target vault now contains 3 connections
    assert_eq!(
        mgr.store(vault_id)
            .expect("store")
            .list_connections()
            .expect("list")
            .len(),
        3
    );

    // Backup file itself is valid, decryptable, and holds strictly the 1 initial connection
    let mut backup_store = VaultStore::open(backup_path, true).expect("open backup");
    backup_store.unlock_unprotected().expect("unlock backup");
    let bak_conns = backup_store.list_connections().expect("backup conns");
    assert_eq!(bak_conns.len(), 1);
    assert_eq!(bak_conns[0].id, init_id);
    assert_eq!(
        backup_store
            .decrypt_inline_secret(init_id)
            .expect("dec")
            .expect("some")
            .expose_secret(),
        "InitSecret!42"
    );
    drop(backup_store);

    // One-click restore brings target vault back to exactly 1 connection with secret intact
    mgr.restore_vault_from_backup(vault_id, backup_path, None)
        .expect("restore");
    let restored = mgr.store(vault_id).expect("store");
    let after_conns = restored.list_connections().expect("list after restore");
    assert_eq!(after_conns.len(), 1);
    assert_eq!(after_conns[0].id, init_id);
    assert_eq!(
        restored
            .decrypt_inline_secret(init_id)
            .expect("dec after restore")
            .expect("some")
            .expose_secret(),
        "InitSecret!42"
    );
}

#[test]
fn failed_pre_import_backup_aborts_import_without_modifying_vault() {
    let dir = tempdir().expect("tempdir");
    let v1_path = dir.path().join("malvision.db");
    create_v1_db_with_two_connections(&v1_path);

    let sealer = WindowsDpapiSealer;
    let mut mgr = VaultManager::initialize(dir.path(), &sealer).expect("init");
    let vault_id = mgr.personal_vault_id().expect("personal");
    seed_initial_connection(&mut mgr, vault_id);
    mgr.store(vault_id)
        .expect("store")
        .checkpoint_and_flush()
        .expect("flush");

    let vault_file = mgr.store(vault_id).expect("store").path().to_path_buf();
    let sha_before = sha256_file(&vault_file).expect("sha before");

    // Regular file paths cannot be used as backup directories -> both primary & fallback fail
    let blocker = dir.path().join("not_a_directory");
    fs::write(&blocker, b"blocker").expect("write blocker");

    let err = mgr
        .import_v1_into_with_backup_dirs(&v1_path, vault_id, Some(&blocker), Some(&blocker))
        .expect_err("must block import when backup fails");
    assert!(err.to_string().contains("Sauvegarde préalable impossible"));

    let conns_after = mgr
        .store(vault_id)
        .expect("store")
        .list_connections()
        .expect("list");
    assert_eq!(conns_after.len(), 1);
    assert_eq!(sha256_file(&vault_file).expect("sha after"), sha_before);
}

#[test]
fn restore_rejects_path_traversal_and_enforces_admin_guard() {
    let dir = tempdir().expect("tempdir");
    let v1_path = dir.path().join("malvision.db");
    create_v1_db_with_two_connections(&v1_path);

    let sealer = WindowsDpapiSealer;
    let mut mgr = VaultManager::initialize(dir.path(), &sealer).expect("init");

    let shared_path = dir.path().join("guarded.mvault");
    let master_pw = SecretString::new("MasterPass!123".to_string());
    let admin_pw = SecretString::new("AdminGuard!456".to_string());
    let shared_id = mgr
        .register_and_create_vault_with_admin(
            &shared_path,
            "Guarded Shared",
            VaultKind::Shared,
            Some(&master_pw),
            Some(&admin_pw),
            KdfParams::fast_for_tests(),
            false,
            None,
            &sealer,
        )
        .expect("create guarded");
    seed_initial_connection(&mut mgr, shared_id);

    let report = mgr.import_v1_into(&v1_path, shared_id).expect("import");
    let backup_path = Path::new(report.backup_path.as_deref().expect("bak")).to_path_buf();

    // Outside backups/ directory -> rejected
    let outside = dir.path().join("outside.mvault");
    fs::copy(&backup_path, &outside).expect("copy outside");
    assert!(
        mgr.restore_vault_from_backup(shared_id, &outside, Some(&admin_pw))
            .is_err()
    );

    // Missing or wrong admin password -> rejected
    assert!(
        mgr.restore_vault_from_backup(shared_id, &backup_path, None)
            .is_err()
    );
    let wrong_admin = SecretString::new("WrongAdmin!999".to_string());
    assert!(
        mgr.restore_vault_from_backup(shared_id, &backup_path, Some(&wrong_admin))
            .is_err()
    );

    // Correct admin password -> succeeds and restores exact pre-import count (1)
    mgr.restore_vault_from_backup(shared_id, &backup_path, Some(&admin_pw))
        .expect("restore with admin");
    assert_eq!(
        mgr.store(shared_id)
            .expect("store")
            .list_connections()
            .expect("list")
            .len(),
        1
    );
}
