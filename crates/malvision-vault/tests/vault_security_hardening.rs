use malvision_core::{VaultKind, VaultProtection};
use malvision_crypto::{KdfParams, SecretString, WindowsDpapiSealer};
use tempfile::tempdir;

use malvision_vault::{VaultManager, VaultSecurityChange, VaultStatus};

#[test]
fn cannot_remove_or_shorten_password_on_protected_vault() {
    let dir = tempdir().expect("tempdir");
    let data_dir = dir.path().join("appdata");
    let vault_path = dir.path().join("solo.mvault");
    let sealer = WindowsDpapiSealer;
    let pw = SecretString::new("ValidMaster#2026".into());
    let empty = SecretString::new(String::new());
    let short = SecretString::new("abc1234".into());

    let mut mgr = VaultManager::initialize_desktop(&data_dir, &sealer).expect("init");
    let id = mgr
        .register_and_create_vault(
            &vault_path,
            "Personnel",
            VaultKind::Personal,
            Some(&pw),
            KdfParams::fast_for_tests(),
            true,
            None,
            &sealer,
        )
        .expect("create");

    // Empty and <8 char passwords must be rejected on protected vaults.
    assert!(
        mgr.update_vault_security(
            id,
            VaultSecurityChange::Change {
                current_password: pw.clone(),
                new_password: empty,
                admin_password: None,
            },
            KdfParams::fast_for_tests(),
            true,
            &sealer,
        )
        .is_err()
    );
    assert!(
        mgr.update_vault_security(
            id,
            VaultSecurityChange::Change {
                current_password: pw.clone(),
                new_password: short,
                admin_password: None,
            },
            KdfParams::fast_for_tests(),
            true,
            &sealer,
        )
        .is_err()
    );
    // Enable on already-protected vault must also be rejected.
    assert!(
        mgr.update_vault_security(
            id,
            VaultSecurityChange::Enable {
                new_password: SecretString::new("AnotherValid#9".into()),
            },
            KdfParams::fast_for_tests(),
            true,
            &sealer,
        )
        .is_err()
    );
    assert_eq!(
        mgr.store(id).expect("store").protection(),
        VaultProtection::MasterPassword
    );
}

#[test]
fn change_password_rejects_wrong_current_password_and_read_only() {
    let dir = tempdir().expect("tempdir");
    let data_dir = dir.path().join("appdata");
    let vault_path = dir.path().join("rw.mvault");
    let sealer = WindowsDpapiSealer;
    let pw1 = SecretString::new("FirstMaster#1".into());
    let wrong = SecretString::new("WrongMaster#1".into());
    let pw2 = SecretString::new("SecondMaster#2".into());

    let mut mgr = VaultManager::initialize_desktop(&data_dir, &sealer).expect("init");
    let id = mgr
        .register_and_create_vault(
            &vault_path,
            "Équipe",
            VaultKind::Shared,
            Some(&pw1),
            KdfParams::fast_for_tests(),
            false,
            None,
            &sealer,
        )
        .expect("create");

    // Wrong current password rejected even while unlocked in memory.
    assert!(
        mgr.update_vault_security(
            id,
            VaultSecurityChange::Change {
                current_password: wrong,
                new_password: pw2.clone(),
                admin_password: None,
            },
            KdfParams::fast_for_tests(),
            false,
            &sealer,
        )
        .is_err()
    );

    // Read-only mount rejects password change.
    let ro_data = dir.path().join("appdata_ro");
    let mut ro_mgr = VaultManager::initialize_desktop(&ro_data, &sealer).expect("ro init");
    let ro_id = ro_mgr
        .register_existing_vault(&vault_path, true, false, None, &sealer)
        .expect("open ro");
    ro_mgr
        .unlock_vault_with_password(ro_id, &pw1, false, &sealer)
        .expect("unlock ro");
    assert!(
        ro_mgr
            .update_vault_security(
                ro_id,
                VaultSecurityChange::Change {
                    current_password: pw1,
                    new_password: pw2,
                    admin_password: None,
                },
                KdfParams::fast_for_tests(),
                false,
                &sealer,
            )
            .is_err()
    );
}

#[test]
fn shared_vault_admin_guard_enforces_both_passwords_and_rotation() {
    let dir = tempdir().expect("tempdir");
    let data_dir = dir.path().join("appdata");
    let shared_path = dir.path().join("team_guarded.mvault");
    let sealer = WindowsDpapiSealer;
    let pw1 = SecretString::new("TeamMaster#1".into());
    let pw2 = SecretString::new("TeamMaster#2".into());
    let wrong_pw = SecretString::new("WrongMaster#X".into());
    let admin1 = SecretString::new("AdminGuard#1".into());
    let admin2 = SecretString::new("AdminGuard#2".into());
    let wrong_admin = SecretString::new("WrongAdmin#X".into());

    let mut mgr = VaultManager::initialize_desktop(&data_dir, &sealer).expect("init");
    let id = mgr
        .register_and_create_vault_with_admin(
            &shared_path,
            "IT Guarded",
            VaultKind::Shared,
            Some(&pw1),
            Some(&admin1),
            KdfParams::fast_for_tests(),
            false,
            None,
            &sealer,
        )
        .expect("create guarded");
    assert!(mgr.has_admin_guard(id));

    // Missing admin password rejected.
    assert!(
        mgr.update_vault_security(
            id,
            VaultSecurityChange::Change {
                current_password: pw1.clone(),
                new_password: pw2.clone(),
                admin_password: None,
            },
            KdfParams::fast_for_tests(),
            false,
            &sealer,
        )
        .is_err()
    );
    // Wrong admin password rejected.
    assert!(
        mgr.update_vault_security(
            id,
            VaultSecurityChange::Change {
                current_password: pw1.clone(),
                new_password: pw2.clone(),
                admin_password: Some(wrong_admin.clone()),
            },
            KdfParams::fast_for_tests(),
            false,
            &sealer,
        )
        .is_err()
    );
    // Correct admin password with wrong current password rejected.
    assert!(
        mgr.update_vault_security(
            id,
            VaultSecurityChange::Change {
                current_password: wrong_pw,
                new_password: pw2.clone(),
                admin_password: Some(admin1.clone()),
            },
            KdfParams::fast_for_tests(),
            false,
            &sealer,
        )
        .is_err()
    );
    // Both correct -> succeeds!
    mgr.update_vault_security(
        id,
        VaultSecurityChange::Change {
            current_password: pw1,
            new_password: pw2.clone(),
            admin_password: Some(admin1.clone()),
        },
        KdfParams::fast_for_tests(),
        false,
        &sealer,
    )
    .expect("change with both passwords");

    // Rotating admin guard requires old admin password.
    assert!(
        mgr.set_vault_admin_guard(
            id,
            &pw2,
            Some(&wrong_admin),
            &admin2,
            KdfParams::fast_for_tests(),
        )
        .is_err()
    );
    mgr.set_vault_admin_guard(
        id,
        &pw2,
        Some(&admin1),
        &admin2,
        KdfParams::fast_for_tests(),
    )
    .expect("rotate admin guard");
    assert!(
        mgr.store(id)
            .expect("store")
            .key_header()
            .verify_admin_password(&admin2)
            .expect("verify new admin")
    );
}

#[test]
fn set_vault_remember_on_pc_false_purges_dpapi_seal_file() {
    let dir = tempdir().expect("tempdir");
    let data_dir = dir.path().join("appdata");
    let vault_path = dir.path().join("rem.mvault");
    let sealer = WindowsDpapiSealer;
    let pw = SecretString::new("RememberMe#2026".into());

    let mut mgr = VaultManager::initialize_desktop(&data_dir, &sealer).expect("init");
    let id = mgr
        .register_and_create_vault(
            &vault_path,
            "Personnel",
            VaultKind::Personal,
            Some(&pw),
            KdfParams::fast_for_tests(),
            true,
            None,
            &sealer,
        )
        .expect("create");
    let seal_path = data_dir.join("sealed_keys").join(format!("{id}.seal"));
    assert!(seal_path.exists());
    assert!(mgr.is_remembered_on_pc(id));

    mgr.set_vault_remember_on_pc(id, false, None, &sealer)
        .expect("disable remember");
    assert!(!seal_path.exists());
    assert!(!mgr.is_remembered_on_pc(id));

    mgr.set_vault_remember_on_pc(id, true, None, &sealer)
        .expect("re-enable remember");
    assert!(seal_path.exists());
    assert!(mgr.is_remembered_on_pc(id));
}

#[test]
fn unlock_unprotected_vaults_never_bypasses_password_vault_with_dpapi() {
    let dir = tempdir().expect("tempdir");
    let data_dir = dir.path().join("appdata");
    let sealer = WindowsDpapiSealer;
    let pw = SecretString::new("LockedStrict#2026".into());

    let mut mgr = VaultManager::initialize_desktop(&data_dir, &sealer).expect("init");
    let legacy_id = mgr
        .register_and_create_vault(
            data_dir.join("legacy.mvault"),
            "Legacy",
            VaultKind::Personal,
            None,
            KdfParams::fast_for_tests(),
            false,
            None,
            &sealer,
        )
        .expect("legacy");
    let protected_id = mgr
        .register_and_create_vault(
            dir.path().join("protected.mvault"),
            "Protected",
            VaultKind::Shared,
            Some(&pw),
            KdfParams::fast_for_tests(),
            true,
            None,
            &sealer,
        )
        .expect("protected");

    mgr.lock_all_vaults();
    let reopened = mgr.unlock_unprotected_vaults();
    assert_eq!(reopened, 1);
    assert_eq!(mgr.status(legacy_id), Some(&VaultStatus::Unlocked));
    assert_eq!(mgr.status(protected_id), Some(&VaultStatus::Locked));
}

#[test]
fn vaults_json_without_lock_on_pc_lock_defaults_to_true() {
    use malvision_core::VaultId;
    use malvision_vault::AppVaultRegistry;

    let dir = tempdir().expect("tempdir");
    let data_dir = dir.path().join("appdata");
    std::fs::create_dir_all(&data_dir).expect("mkdir");
    let vid = VaultId::new();
    let legacy_json = format!(
        r#"{{
  "active_vault_id": "{vid}",
  "onboarding_completed": true,
  "vaults": [
    {{
      "id": "{vid}",
      "name": "Malvi",
      "path": "C:\\temp\\malvi.mvault",
      "kind": "personal",
      "protection": "master_password",
      "remember_on_this_pc": true,
      "is_read_only": false,
      "color": null
    }}
  ]
}}"#
    );
    std::fs::write(data_dir.join("vaults.json"), legacy_json).expect("write legacy vaults.json");

    let reg = AppVaultRegistry::load_or_init_in(&data_dir).expect("load registry");
    let desc = reg.find_vault(vid).expect("vault found");
    assert!(desc.lock_on_pc_lock);
}

#[test]
fn lock_on_pc_lock_persists_and_selectively_locks_on_windows_lock() {
    use malvision_vault::AppVaultRegistry;

    let dir = tempdir().expect("tempdir");
    let data_dir = dir.path().join("appdata");
    let sealer = WindowsDpapiSealer;
    let pw = SecretString::new("WinLockTest#2026".into());

    let mut mgr = VaultManager::initialize_desktop(&data_dir, &sealer).expect("init");
    let vault_lock = mgr
        .register_and_create_vault(
            dir.path().join("lock_me.mvault"),
            "Aloa Commun",
            VaultKind::Shared,
            Some(&pw),
            KdfParams::fast_for_tests(),
            false,
            None,
            &sealer,
        )
        .expect("create shared");
    let vault_stay = mgr
        .register_and_create_vault(
            dir.path().join("stay_open.mvault"),
            "Malvi",
            VaultKind::Personal,
            Some(&pw),
            KdfParams::fast_for_tests(),
            true,
            None,
            &sealer,
        )
        .expect("create personal");

    assert!(
        mgr.registry()
            .find_vault(vault_lock)
            .expect("a")
            .lock_on_pc_lock
    );
    assert!(
        mgr.registry()
            .find_vault(vault_stay)
            .expect("b")
            .lock_on_pc_lock
    );

    mgr.set_vault_lock_on_pc_lock(vault_stay, false)
        .expect("disable lock_on_pc_lock");
    let reloaded = AppVaultRegistry::load_or_init_in(&data_dir).expect("reload reg");
    assert!(
        !reloaded
            .find_vault(vault_stay)
            .expect("stay")
            .lock_on_pc_lock
    );
    assert!(
        reloaded
            .find_vault(vault_lock)
            .expect("lock")
            .lock_on_pc_lock
    );

    // Selective Win+L lock: only vault_lock locks; vault_stay remains unlocked.
    let (locked, remaining) = mgr.lock_vaults_on_pc_lock();
    assert_eq!((locked, remaining), (1, 1));
    assert_eq!(mgr.status(vault_lock), Some(&VaultStatus::Locked));
    assert_eq!(mgr.status(vault_stay), Some(&VaultStatus::Unlocked));

    // Manual lock always locks ALL vaults regardless of lock_on_pc_lock.
    let manual_locked = mgr.lock_all_vaults();
    assert_eq!(manual_locked, 1);
    assert_eq!(mgr.status(vault_lock), Some(&VaultStatus::Locked));
    assert_eq!(mgr.status(vault_stay), Some(&VaultStatus::Locked));
}
