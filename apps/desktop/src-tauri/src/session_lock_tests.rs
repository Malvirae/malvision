use malvision_core::{VaultId, VaultKind};
use malvision_crypto::{CryptoError, KdfParams, LocalKeySealer, SecretBytes, SecretString};
use malvision_vault::VaultManager;
use tempfile::tempdir;

use super::*;
use crate::state::UiSettings;

struct MemorySealer;

impl LocalKeySealer for MemorySealer {
    fn seal(&self, plaintext: &[u8], _entropy: &[u8]) -> Result<Vec<u8>, CryptoError> {
        Ok(plaintext.to_vec())
    }

    fn unseal(&self, blob: &[u8], _entropy: &[u8]) -> Result<SecretBytes, CryptoError> {
        Ok(SecretBytes::new(blob.to_vec()))
    }
}

fn setup_two_unlocked_vaults() -> (tempfile::TempDir, VaultManager, VaultId, VaultId) {
    let dir = tempdir().expect("tempdir");
    let sealer = MemorySealer;
    let mut mgr = VaultManager::initialize_desktop(dir.path(), &sealer).expect("init");
    let pw = SecretString::new("MasterPass!2026".to_string());
    let kdf = KdfParams {
        memory_kib: 8 * 1024,
        iterations: 1,
        parallelism: 1,
    };
    let id_a = mgr
        .register_and_create_vault_with_admin(
            dir.path().join("malvi.mvault"),
            "Malvi".to_string(),
            VaultKind::Personal,
            Some(&pw),
            None,
            kdf,
            true,
            None,
            &sealer,
        )
        .expect("create vault A");
    let id_b = mgr
        .register_and_create_vault_with_admin(
            dir.path().join("aloa.mvault"),
            "Aloa Commun".to_string(),
            VaultKind::Shared,
            Some(&pw),
            None,
            kdf,
            true,
            None,
            &sealer,
        )
        .expect("create vault B");
    (dir, mgr, id_a, id_b)
}

#[test]
fn pbt_apmsuspend_and_console_disconnect_apply_selective_lock() {
    assert_eq!(
        classify_system_lock_event(WM_POWERBROADCAST_MSG, PBT_APMSUSPEND_EVT),
        Some(LockTrigger::SystemSuspend)
    );
    assert_eq!(
        classify_system_lock_event(WM_WTSSESSION_CHANGE_MSG, WTS_CONSOLE_DISCONNECT_EVT),
        Some(LockTrigger::WindowsConsoleDisconnect)
    );
    assert_eq!(
        classify_system_lock_event(WM_WTSSESSION_CHANGE_MSG, WTS_REMOTE_DISCONNECT_EVT),
        Some(LockTrigger::WindowsRemoteDisconnect)
    );
    assert_eq!(
        classify_system_lock_event(WM_WTSSESSION_CHANGE_MSG, WTS_SESSION_LOCK_EVT),
        Some(LockTrigger::WindowsSessionLock)
    );
    assert_eq!(classify_system_lock_event(WM_POWERBROADCAST_MSG, 99), None);

    // Cas 1 : les deux coffres ont lock_on_pc_lock = false -> rien ne se verrouille
    let (_dir, mut mgr, id_a, id_b) = setup_two_unlocked_vaults();
    mgr.set_vault_lock_on_pc_lock(id_a, false).expect("set A");
    mgr.set_vault_lock_on_pc_lock(id_b, false).expect("set B");
    let settings = UiSettings {
        lock_on_windows_lock: true,
        idle_lock_minutes: 0,
        ..UiSettings::default()
    };
    for trigger in [
        LockTrigger::SystemSuspend,
        LockTrigger::WindowsConsoleDisconnect,
        LockTrigger::WindowsRemoteDisconnect,
        LockTrigger::WindowsSessionLock,
    ] {
        let out = apply_vault_lock_policy(&mut mgr, &settings, trigger);
        assert_eq!(out.locked_count, 0);
        assert_eq!(out.remaining_unlocked, 2);
        assert!(!out.should_show_lock_screen);
    }

    // Cas 2 : seul B a lock_on_pc_lock = true -> A reste ouvert, pas de AppLockScreen
    mgr.set_vault_lock_on_pc_lock(id_b, true)
        .expect("set B true");
    let out = apply_vault_lock_policy(&mut mgr, &settings, LockTrigger::SystemSuspend);
    assert_eq!(out.locked_count, 1);
    assert_eq!(out.remaining_unlocked, 1);
    assert!(!out.should_show_lock_screen);
}

#[test]
fn idle_zero_never_locks_even_after_four_hour_sleep_jump() {
    assert_eq!(evaluate_idle_tick(0, 4 * 3600, false), (false, false));
    assert_eq!(evaluate_idle_tick(0, 24 * 3600, true), (false, false));

    let (_dir, mut mgr, id_a, id_b) = setup_two_unlocked_vaults();
    mgr.set_vault_lock_on_pc_lock(id_a, true).expect("set A");
    mgr.set_vault_lock_on_pc_lock(id_b, true).expect("set B");
    let settings = UiSettings {
        idle_lock_minutes: 0,
        ..UiSettings::default()
    };
    let out = apply_vault_lock_policy(&mut mgr, &settings, LockTrigger::IdleTimeout);
    assert_eq!(out.locked_count, 0);
    assert_eq!(out.remaining_unlocked, 2);
    assert!(!out.should_show_lock_screen);

    // Même si idle_lock_minutes > 0, un coffre marqué lock_on_pc_lock = false reste ouvert.
    mgr.set_vault_lock_on_pc_lock(id_a, false)
        .expect("set A false");
    let active_idle = UiSettings {
        idle_lock_minutes: 15,
        ..UiSettings::default()
    };
    let out2 = apply_vault_lock_policy(&mut mgr, &active_idle, LockTrigger::IdleTimeout);
    assert_eq!(out2.locked_count, 1);
    assert_eq!(out2.remaining_unlocked, 1);
    assert!(!out2.should_show_lock_screen);
}

#[test]
fn dynamic_idle_setting_change_to_zero_disables_lock_immediately() {
    assert_eq!(evaluate_idle_tick(15, 16 * 60, false), (true, true));
    assert_eq!(evaluate_idle_tick(15, 17 * 60, true), (false, true));
    // Passage dynamique à 0 ("Jamais") : désactivation immédiate sans redémarrage
    assert_eq!(evaluate_idle_tick(0, 20 * 60, true), (false, false));
    assert_eq!(evaluate_idle_tick(0, 20 * 60, false), (false, false));

    let (_dir, mut mgr, _id_a, _id_b) = setup_two_unlocked_vaults();
    let updated_settings = UiSettings {
        idle_lock_minutes: 0,
        ..UiSettings::default()
    };
    let out = apply_vault_lock_policy(&mut mgr, &updated_settings, LockTrigger::IdleTimeout);
    assert_eq!(out.locked_count, 0);
    assert_eq!(out.remaining_unlocked, 2);
    assert!(!out.should_show_lock_screen);
}

#[test]
fn manual_lock_always_locks_all_vaults() {
    let (_dir, mut mgr, id_a, id_b) = setup_two_unlocked_vaults();
    mgr.set_vault_lock_on_pc_lock(id_a, false).expect("set A");
    mgr.set_vault_lock_on_pc_lock(id_b, false).expect("set B");
    let settings = UiSettings {
        lock_on_windows_lock: false,
        idle_lock_minutes: 0,
        lock_on_tray_minimize: false,
        ..UiSettings::default()
    };
    let out = apply_vault_lock_policy(&mut mgr, &settings, LockTrigger::Manual);
    assert_eq!(out.locked_count, 2);
    assert_eq!(out.remaining_unlocked, 0);
    assert!(out.should_show_lock_screen);
}
