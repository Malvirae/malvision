use chrono::Utc;
use malvision_core::{
    Credential, CredentialId, CredentialKind, Folder, FolderId, VaultKind, VaultProtection,
};
use malvision_crypto::{KdfParams, SecretString, WindowsDpapiSealer};
use rusqlite::Connection as SqlConnection;
use tempfile::tempdir;

use malvision_vault::{VaultError, VaultManager, VaultStatus, VaultStore};

#[test]
fn vault_lifecycle_password_dpapi_backup_and_schema_guard() {
    let dir = tempdir().expect("tempdir");
    let data_dir = dir.path().join("appdata");
    let shared_path = dir.path().join("team.mvault");
    let backup_path = dir.path().join("backups/team.bak.mvault");
    let sealer = WindowsDpapiSealer;

    let pw1 = SecretString::new("TeamSecret!1".into());
    let pw2 = SecretString::new("TeamSecret!2".into());

    let shared_id;
    let cred_id = CredentialId::new();
    {
        let mut mgr = VaultManager::initialize(&data_dir, &sealer).expect("init");
        shared_id = mgr
            .register_and_create_vault(
                &shared_path,
                "Team Vault",
                VaultKind::Shared,
                Some(&pw1),
                KdfParams::fast_for_tests(),
                true,
                None,
                &sealer,
            )
            .expect("create shared");
        assert_eq!(mgr.status(shared_id), Some(&VaultStatus::Unlocked));

        let now = Utc::now();
        let cred = Credential {
            id: cred_id,
            vault_id: shared_id,
            name: "Admin".into(),
            kind: CredentialKind::Password,
            username: "admin".into(),
            domain: None,
            has_secret: true,
            description: String::new(),
            created_at: now,
            updated_at: now,
        };
        mgr.create_credential(shared_id, cred, Some(&SecretString::new("hunter2".into())))
            .expect("create cred");

        mgr.store(shared_id)
            .expect("store")
            .backup_to(&backup_path)
            .expect("backup");
    }

    // Re-open via fresh manager -> should auto-unlock using DPAPI sealed KEK!
    {
        let mut mgr = VaultManager::initialize(&data_dir, &sealer).expect("re-init");
        assert_eq!(mgr.status(shared_id), Some(&VaultStatus::Unlocked));
        let secret = mgr
            .store(shared_id)
            .expect("store")
            .decrypt_credential_secret(cred_id)
            .expect("decrypt")
            .expect("present");
        assert_eq!(secret.expose_secret(), "hunter2");

        // Change master password directly on the vault store (simulating colleague changing password)
        mgr.store_mut(shared_id)
            .expect("mut store")
            .change_password(&pw1, &pw2, None, KdfParams::fast_for_tests())
            .expect("change password");
        assert_eq!(
            mgr.store(shared_id).expect("store").protection(),
            VaultProtection::MasterPassword
        );
    }

    // Next init still has stale sealed KEK for pw1 -> must fall back cleanly to Locked!
    {
        let mut mgr = VaultManager::initialize(&data_dir, &sealer).expect("init 3");
        assert_eq!(mgr.status(shared_id), Some(&VaultStatus::Locked));
        assert!(
            mgr.unlock_vault_with_password(shared_id, &pw1, false, &sealer)
                .is_err()
        );
        mgr.unlock_vault_with_password(shared_id, &pw2, true, &sealer)
            .expect("unlock pw2");
        assert_eq!(mgr.status(shared_id), Some(&VaultStatus::Unlocked));
        let secret = mgr
            .store(shared_id)
            .expect("store")
            .decrypt_credential_secret(cred_id)
            .expect("decrypt")
            .expect("present");
        assert_eq!(secret.expose_secret(), "hunter2");
    }

    // Backup can be opened and unlocked with pw1 (taken before password change).
    let mut bak = VaultStore::open(&backup_path, false).expect("open backup");
    bak.unlock_with_password(&pw1).expect("unlock backup");
    assert_eq!(
        bak.decrypt_credential_secret(cred_id)
            .expect("decrypt bak")
            .expect("some")
            .expose_secret(),
        "hunter2"
    );

    // SchemaTooNew guard
    let future_db = dir.path().join("future.mvault");
    {
        let c = SqlConnection::open(&future_db).expect("create future db");
        c.pragma_update(None, "user_version", 99_i64)
            .expect("set version");
    }
    let err = match VaultStore::open(&future_db, false) {
        Ok(_) => panic!("expected SchemaTooNew error"),
        Err(e) => e,
    };
    assert!(matches!(
        err,
        VaultError::SchemaTooNew {
            found: 99,
            supported: 1
        }
    ));
}

#[test]
fn smb_two_handle_external_change_detection_and_polling() {
    let dir = tempdir().expect("tempdir");
    let data_dir = dir.path().join("appdata");
    let shared_path = dir.path().join("smb_team.mvault");
    let sealer = WindowsDpapiSealer;

    let mut mgr = VaultManager::initialize(&data_dir, &sealer).expect("init");
    let shared_id = mgr
        .register_and_create_vault(
            &shared_path,
            "SMB Team",
            VaultKind::Shared,
            None,
            KdfParams::fast_for_tests(),
            false,
            None,
            &sealer,
        )
        .expect("create shared");

    // Second handle simulates another colleague on the SMB share.
    let mut colleague = VaultStore::open(&shared_path, false).expect("colleague open");
    colleague.unlock_unprotected().expect("unlock colleague");

    assert!(
        !mgr.store(shared_id)
            .expect("s")
            .has_external_changes()
            .expect("check")
    );
    assert!(
        mgr.poll_shared_vaults_for_changes()
            .expect("poll")
            .is_empty()
    );

    let now = Utc::now();
    colleague
        .create_folder(Folder {
            id: FolderId::new(),
            vault_id: shared_id,
            parent_id: None,
            name: "From Colleague".into(),
            icon: None,
            color: None,
            notes_markdown: String::new(),
            sort_order: 0,
            sort_mode: None,
            created_at: now,
            updated_at: now,
        })
        .expect("colleague create folder");

    assert!(
        mgr.store(shared_id)
            .expect("s")
            .has_external_changes()
            .expect("changed")
    );
    let changed = mgr.poll_shared_vaults_for_changes().expect("poll");
    assert_eq!(changed, vec![shared_id]);
    assert!(
        !mgr.store(shared_id)
            .expect("s")
            .has_external_changes()
            .expect("refreshed")
    );

    let ws = mgr.merged_workspace().expect("merged");
    assert!(ws.folders.iter().any(|f| f.folder.name == "From Colleague"));
}

#[test]
fn unlock_with_remember_false_deletes_seal_and_relocks_on_restart() {
    let dir = tempdir().expect("tempdir");
    let data_dir = dir.path().join("appdata");
    let shared_path = dir.path().join("team_lock.mvault");
    let sealer = WindowsDpapiSealer;
    let pw = SecretString::new("LockPersist!1".into());

    let shared_id = {
        let mut mgr = VaultManager::initialize(&data_dir, &sealer).expect("init 1");
        mgr.register_and_create_vault(
            &shared_path,
            "Locked Team",
            VaultKind::Shared,
            Some(&pw),
            KdfParams::fast_for_tests(),
            true,
            None,
            &sealer,
        )
        .expect("create shared with remember=true")
    };

    let seal_file = data_dir
        .join("sealed_keys")
        .join(format!("{shared_id}.seal"));
    assert!(
        seal_file.exists(),
        "seal file must exist when remember=true"
    );

    // Lock, then unlock with remember=false -> seal file MUST be removed and registry updated!
    {
        let mut mgr = VaultManager::initialize(&data_dir, &sealer).expect("init 2");
        assert_eq!(mgr.status(shared_id), Some(&VaultStatus::Unlocked));
        mgr.lock_vault(shared_id).expect("lock");
        assert_eq!(mgr.status(shared_id), Some(&VaultStatus::Locked));

        mgr.unlock_vault_with_password(shared_id, &pw, false, &sealer)
            .expect("unlock with remember=false");
        assert!(
            !seal_file.exists(),
            "seal file MUST be deleted when remember=false"
        );
        assert!(
            !mgr.registry()
                .find_vault(shared_id)
                .expect("desc")
                .remember_on_this_pc
        );
    }

    // Cold restart -> vault MUST start Locked!
    {
        let mgr = VaultManager::initialize(&data_dir, &sealer).expect("init 3");
        assert_eq!(mgr.status(shared_id), Some(&VaultStatus::Locked));
    }
}

#[test]
fn initialize_desktop_starts_empty_on_fresh_dir() {
    let dir = tempdir().expect("tempdir");
    let data_dir = dir.path().join("appdata_fresh");
    let sealer = WindowsDpapiSealer;

    let mgr = VaultManager::initialize_desktop(&data_dir, &sealer).expect("init desktop");
    assert!(mgr.registry().vaults().is_empty());
    assert_eq!(mgr.personal_vault_id(), None);
    assert_eq!(mgr.unlocked_vault_count(), 0);
}

#[test]
fn lock_all_and_unlock_auto_unlockable_roundtrip() {
    let dir = tempdir().expect("tempdir");
    let data_dir = dir.path().join("appdata_lock");
    let sealer = WindowsDpapiSealer;
    let pw = SecretString::new("StrongPass!2026".to_string());

    let mut mgr = VaultManager::initialize_desktop(&data_dir, &sealer).expect("init desktop");
    let personal_id = mgr
        .register_and_create_vault(
            data_dir.join("personal.mvault"),
            "Personnel",
            VaultKind::Personal,
            None,
            KdfParams::fast_for_tests(),
            false,
            None,
            &sealer,
        )
        .expect("personal");
    let remembered_id = mgr
        .register_and_create_vault(
            dir.path().join("team_rem.mvault"),
            "Équipe Mémorisée",
            VaultKind::Shared,
            Some(&pw),
            KdfParams::fast_for_tests(),
            true,
            None,
            &sealer,
        )
        .expect("remembered");
    let manual_id = mgr
        .register_and_create_vault(
            dir.path().join("team_man.mvault"),
            "Équipe Manuelle",
            VaultKind::Shared,
            Some(&pw),
            KdfParams::fast_for_tests(),
            false,
            None,
            &sealer,
        )
        .expect("manual");

    assert_eq!(mgr.personal_vault_id(), Some(personal_id));
    assert_eq!(mgr.unlocked_vault_count(), 3);
    assert!(mgr.can_auto_unlock(personal_id));
    assert!(mgr.can_auto_unlock(remembered_id));
    assert!(!mgr.can_auto_unlock(manual_id));

    let locked = mgr.lock_all_vaults();
    assert_eq!(locked, 3);
    assert_eq!(mgr.unlocked_vault_count(), 0);
    assert_eq!(mgr.status(personal_id), Some(&VaultStatus::Locked));
    assert_eq!(mgr.status(remembered_id), Some(&VaultStatus::Locked));
    assert_eq!(mgr.status(manual_id), Some(&VaultStatus::Locked));

    let reopened = mgr.unlock_all_auto_unlockable(&sealer);
    assert_eq!(reopened, 2);
    assert_eq!(mgr.status(personal_id), Some(&VaultStatus::Unlocked));
    assert_eq!(mgr.status(remembered_id), Some(&VaultStatus::Unlocked));
    assert_eq!(mgr.status(manual_id), Some(&VaultStatus::Locked));
}
