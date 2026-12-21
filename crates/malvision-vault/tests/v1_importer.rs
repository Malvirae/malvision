use malvision_core::{Protocol, ProtocolConfig, VaultKind};
use malvision_crypto::sha256_file;
use rusqlite::{Connection as SqlConnection, params};
use tempfile::tempdir;

use malvision_vault::{VaultStore, import_v1_database};

#[cfg(windows)]
fn encrypt_v1_dpapi(plaintext: &str) -> Vec<u8> {
    use windows::Win32::Foundation::{HLOCAL, LocalFree};
    use windows::Win32::Security::Cryptography::{
        CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData,
    };

    let entropy_bytes = b"Malvision::Credentials::v1::DPAPI";
    let input = CRYPT_INTEGER_BLOB {
        cbData: u32::try_from(plaintext.len()).expect("len"),
        pbData: plaintext.as_ptr().cast_mut(),
    };
    let entropy = CRYPT_INTEGER_BLOB {
        cbData: u32::try_from(entropy_bytes.len()).expect("len"),
        pbData: entropy_bytes.as_ptr().cast_mut(),
    };
    let mut output = CRYPT_INTEGER_BLOB::default();
    // SAFETY: valid input and entropy buffers; CryptProtectData allocates output.pbData.
    unsafe {
        CryptProtectData(
            &input,
            None,
            Some(&entropy),
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut output,
        )
        .expect("CryptProtectData");
        let bytes = std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec();
        let _ = LocalFree(Some(HLOCAL(output.pbData.cast())));
        bytes
    }
}

#[cfg(not(windows))]
fn encrypt_v1_dpapi(_plaintext: &str) -> Vec<u8> {
    vec![1, 2, 3]
}

#[test]
fn imports_v1_schema_v9_read_only_and_migrates_secrets() {
    let dir = tempdir().expect("tempdir");
    let v1_path = dir.path().join("malvision_v1.db");
    let v2_path = dir.path().join("imported_v2.mvault");

    let rdp_secret_blob = encrypt_v1_dpapi("RdpSecret!99");
    let cred_secret_blob = encrypt_v1_dpapi("CredSecret!42");
    let foreign_pc_blob: Vec<u8> = vec![0xDE, 0xAD, 0xBE, 0xEF, 0x01, 0x02];

    {
        let db = SqlConnection::open(&v1_path).expect("open v1");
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
        .expect("create v1 schema");

        let ts = "2026-01-15T10:00:00Z";
        db.execute(
            "INSERT INTO folders (id, parent_id, name, sort_order, is_pinned, created_at, updated_at)
             VALUES (1, NULL, 'Datacenter', 0, 1, ?1, ?1), (2, 1, 'Linux', 1, 0, ?1, ?1)",
            params![ts],
        )
        .expect("insert folders");

        db.execute(
            "INSERT INTO credentials (id, name, username, domain, encrypted_password, description, created_at, updated_at)
             VALUES (10, 'Root Admin', 'root', 'LAB', ?1, 'Lab root', ?2, ?2)",
            params![cred_secret_blob, ts],
        )
        .expect("insert cred");

        db.execute(
            "INSERT INTO connections (
                folder_id, credential_id, name, protocol, host, port, username, domain,
                description, is_favorite, is_pinned, save_password, encrypted_password,
                dynamic_resolution, redirect_clipboard, sort_order, created_at, updated_at,
                is_priority, wol_host, wol_mac, wol_port
             ) VALUES
             (1, 10, 'DC-01 RDP', 'RDP', '10.0.0.10', 3389, 'admin', 'CORP',
              'Domain controller', 1, 1, 1, ?1, 1, 1, 0, ?2, ?2, 1, '10.0.0.255', 'AA-BB-CC-DD-EE-01', 9),
             (2, NULL, 'SFTP Drop', 'SFTP', 'sftp.lab.local', 22, 'deploy', '/srv/uploads',
              '', 0, 0, 1, ?3, 0, 0, 1, ?2, ?2, 0, NULL, NULL, NULL)",
            params![rdp_secret_blob, ts, foreign_pc_blob],
        )
        .expect("insert conns");
    }

    let v1_hash_before = sha256_file(&v1_path).expect("v1 sha before");

    let mut target = VaultStore::create_unprotected(&v2_path, "Imported", VaultKind::Personal)
        .expect("create v2");
    let report = import_v1_database(&v1_path, &mut target, None).expect("import v1");

    // Strict read-only verification
    let v1_hash_after = sha256_file(&v1_path).expect("v1 sha after");
    assert_eq!(v1_hash_before, v1_hash_after);

    assert_eq!(report.folders_imported, 2);
    assert_eq!(report.credentials_imported, 1);
    assert_eq!(report.connections_imported, 2);
    assert_eq!(report.personal_overrides_created, 2); // folder 1 pinned + RDP conn fav/pinned
    assert_eq!(report.passwords_migrated, 2); // cred + RDP inline
    assert_eq!(report.passwords_skipped, vec!["SFTP Drop".to_string()]);

    let folders = target.list_folders().expect("folders");
    assert_eq!(folders.len(), 2);
    let dc_folder = folders.iter().find(|f| f.name == "Datacenter").expect("dc");
    let linux_folder = folders.iter().find(|f| f.name == "Linux").expect("linux");
    assert_eq!(linux_folder.parent_id, Some(dc_folder.id));

    let creds = target.list_credentials().expect("creds");
    assert_eq!(creds.len(), 1);
    assert_eq!(
        target
            .decrypt_credential_secret(creds[0].id)
            .expect("dec cred")
            .expect("some")
            .expose_secret(),
        "CredSecret!42"
    );

    let conns = target.list_connections().expect("conns");
    let rdp = conns.iter().find(|c| c.name == "DC-01 RDP").expect("rdp");
    assert_eq!(rdp.protocol, Protocol::Rdp);
    assert!(rdp.is_priority);
    assert!(rdp.wol.is_some());
    assert!(matches!(
        &rdp.protocol_config,
        ProtocolConfig::Rdp(cfg) if cfg.domain.as_deref() == Some("CORP")
    ));
    assert_eq!(
        target
            .decrypt_inline_secret(rdp.id)
            .expect("dec rdp")
            .expect("some")
            .expose_secret(),
        "RdpSecret!99"
    );

    let sftp = conns.iter().find(|c| c.name == "SFTP Drop").expect("sftp");
    assert!(matches!(
        &sftp.protocol_config,
        ProtocolConfig::FileTransfer(cfg) if cfg.initial_remote_path.as_deref() == Some("/srv/uploads")
    ));
    assert!(
        target
            .decrypt_inline_secret(sftp.id)
            .expect("dec sftp")
            .is_none()
    );
}

#[test]
fn imports_v1_with_integer_unix_timestamps() {
    let dir = tempdir().expect("tempdir");
    let v1_path = dir.path().join("real_v1_int_ts.db");
    let v2_path = dir.path().join("imported_int.mvault");

    {
        let db = SqlConnection::open(&v1_path).expect("open v1");
        db.execute_batch(
            "CREATE TABLE folders (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                parent_id INTEGER,
                name TEXT NOT NULL,
                sort_order INTEGER NOT NULL DEFAULT 0,
                is_expanded INTEGER NOT NULL DEFAULT 1,
                is_pinned INTEGER NOT NULL DEFAULT 0,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL
            );
            CREATE TABLE credentials (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                username TEXT NOT NULL DEFAULT '',
                domain TEXT NOT NULL DEFAULT '',
                encrypted_password BLOB,
                description TEXT NOT NULL DEFAULT '',
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL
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
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL,
                last_connected_at INTEGER NULL,
                is_priority INTEGER NOT NULL DEFAULT 0,
                wol_host TEXT NOT NULL DEFAULT '',
                wol_mac TEXT NOT NULL DEFAULT '',
                wol_port INTEGER NOT NULL DEFAULT 9
            );",
        )
        .expect("schema");

        // Exact Unix integer timestamps (seconds and milliseconds) + NULL last_connected_at
        let ts_sec: i64 = 1_760_000_000;
        let ts_ms: i64 = 1_760_000_500_000;
        db.execute(
            "INSERT INTO folders (id, parent_id, name, sort_order, is_pinned, created_at, updated_at)
             VALUES (1, NULL, 'Infra IntTS', 0, 0, ?1, ?2)",
            params![ts_sec, ts_ms],
        )
        .expect("folder");
        db.execute(
            "INSERT INTO credentials (id, name, username, domain, encrypted_password, description, created_at, updated_at)
             VALUES (1, 'Svc Int', 'svc', '', NULL, '', ?1, ?1)",
            params![ts_sec],
        )
        .expect("cred");
        db.execute(
            "INSERT INTO connections (
                folder_id, credential_id, name, protocol, host, port, username, domain,
                description, is_favorite, is_pinned, save_password, encrypted_password,
                dynamic_resolution, redirect_clipboard, sort_order, created_at, updated_at,
                last_connected_at, is_priority, wol_host, wol_mac, wol_port
             ) VALUES
             (1, 1, 'Real V1 Box', 'rdp', '192.168.1.50', 3389, 'admin', 'CORP',
              'Created with integer unix timestamp', 1, 0, 0, NULL, 1, 1, 0, ?1, ?1, ?2, 0, '', '', 9),
             (1, NULL, 'Never Connected', 'ssh', '192.168.1.51', 22, 'root', '',
              '', 0, 0, 0, NULL, 0, 0, 1, ?1, ?1, NULL, 0, '', '', 9)",
            params![ts_sec, ts_ms],
        )
        .expect("conns");
    }

    let mut target = VaultStore::create_unprotected(&v2_path, "Imported", VaultKind::Personal)
        .expect("create v2");
    let report = import_v1_database(&v1_path, &mut target, None).expect("import v1 integer ts");
    assert_eq!(report.folders_imported, 1);
    assert_eq!(report.credentials_imported, 1);
    assert_eq!(report.connections_imported, 2);
    let conns = target.list_connections().expect("conns");
    assert_eq!(conns[0].created_at.timestamp(), 1_760_000_000);
}

#[test]
fn imports_v1_anydesk_and_rustdesk_without_rdp_or_port_3389() {
    let dir = tempdir().expect("tempdir");
    let v1_path = dir.path().join("v1_external_apps.db");
    let v2_path = dir.path().join("imported_ext.mvault");

    {
        let db = SqlConnection::open(&v1_path).expect("open v1");
        db.execute_batch(
            "CREATE TABLE folders (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                parent_id INTEGER,
                name TEXT NOT NULL,
                sort_order INTEGER NOT NULL DEFAULT 0,
                is_expanded INTEGER NOT NULL DEFAULT 1,
                is_pinned INTEGER NOT NULL DEFAULT 0,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL
            );
            CREATE TABLE credentials (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                username TEXT NOT NULL DEFAULT '',
                domain TEXT NOT NULL DEFAULT '',
                encrypted_password BLOB,
                description TEXT NOT NULL DEFAULT '',
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL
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
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL,
                last_connected_at INTEGER NULL,
                is_priority INTEGER NOT NULL DEFAULT 0,
                wol_host TEXT NOT NULL DEFAULT '',
                wol_mac TEXT NOT NULL DEFAULT '',
                wol_port INTEGER NOT NULL DEFAULT 9
            );",
        )
        .expect("schema");

        let ts: i64 = 1_760_000_000;
        db.execute(
            "INSERT INTO connections (
                folder_id, credential_id, name, protocol, host, port, username, domain,
                description, is_favorite, is_pinned, save_password, encrypted_password,
                dynamic_resolution, redirect_clipboard, sort_order, created_at, updated_at
             ) VALUES
             (NULL, NULL, 'Win RDP', 'rdp', '10.0.0.5', 3389, 'admin', 'CORP', '', 0, 0, 0, NULL, 1, 1, 0, ?1, ?1),
             (NULL, NULL, 'Linux SSH', 'ssh', '10.0.0.6', 22, 'root', '', '', 0, 0, 0, NULL, 0, 0, 1, ?1, ?1),
             (NULL, NULL, 'Any Lower', 'anydesk', '111 222 333', 3389, 'ghostuser', '', '', 0, 0, 0, NULL, 0, 0, 2, ?1, ?1),
             (NULL, NULL, 'Any Mixed', 'AnyDesk', '444555666:3389', 3389, 'ghost2', '', '', 0, 0, 0, NULL, 0, 0, 3, ?1, ?1),
             (NULL, NULL, 'Rust Lower', 'rustdesk', '431355810', 3389, 'ghost3', '', '', 0, 0, 0, NULL, 0, 0, 4, ?1, ?1),
             (NULL, NULL, 'Rust Mixed', 'RustDesk', '987654321', 3389, '', '', '', 0, 0, 0, NULL, 0, 0, 5, ?1, ?1)",
            params![ts],
        )
        .expect("insert conns");
    }

    let mut target = VaultStore::create_unprotected(&v2_path, "Imported", VaultKind::Personal)
        .expect("create v2");
    let report = import_v1_database(&v1_path, &mut target, None).expect("import v1");
    assert_eq!(report.connections_imported, 6);

    let conns = target.list_connections().expect("conns");
    let by_name = |name: &str| conns.iter().find(|c| c.name == name).expect("found");

    assert_eq!(by_name("Win RDP").protocol, Protocol::Rdp);
    assert_eq!(by_name("Win RDP").port, Some(3389));
    assert_eq!(by_name("Linux SSH").protocol, Protocol::Ssh);
    assert_eq!(by_name("Linux SSH").port, Some(22));

    let any_low = by_name("Any Lower");
    assert_eq!(any_low.protocol, Protocol::AnyDesk);
    assert_eq!(any_low.port, None);
    assert_eq!(any_low.username, None);
    assert_eq!(any_low.host, "111 222 333");
    assert!(matches!(
        &any_low.protocol_config,
        ProtocolConfig::ExternalApp(cfg) if cfg.remote_id == "111 222 333"
    ));

    let any_mix = by_name("Any Mixed");
    assert_eq!(any_mix.protocol, Protocol::AnyDesk);
    assert_eq!(any_mix.port, None);
    assert_eq!(any_mix.username, None);
    assert_eq!(any_mix.host, "444555666");
    assert!(matches!(
        &any_mix.protocol_config,
        ProtocolConfig::ExternalApp(cfg) if cfg.remote_id == "444555666"
    ));

    let rst_low = by_name("Rust Lower");
    assert_eq!(rst_low.protocol, Protocol::RustDesk);
    assert_eq!(rst_low.port, None);
    assert_eq!(rst_low.username, None);
    assert_eq!(rst_low.host, "431355810");
    assert!(matches!(
        &rst_low.protocol_config,
        ProtocolConfig::ExternalApp(cfg) if cfg.remote_id == "431355810"
    ));

    let rst_mix = by_name("Rust Mixed");
    assert_eq!(rst_mix.protocol, Protocol::RustDesk);
    assert_eq!(rst_mix.port, None);
    assert_eq!(rst_mix.username, None);
    assert_eq!(rst_mix.host, "987654321");
}
