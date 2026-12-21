use super::*;
use tempfile::tempdir;

#[test]
fn theme_mode_and_settings_persist_across_reloads() {
    let dir = tempdir().expect("tempdir");
    let path = dir.path().join(UI_SETTINGS_FILE);

    for (mode, layout) in [
        (UiThemeMode::Dark, DashboardLayout::List),
        (UiThemeMode::Light, DashboardLayout::Cards),
    ] {
        let settings = UiSettings {
            theme_mode: mode,
            dashboard_layout: layout,
            lock_on_windows_lock: false,
            idle_lock_minutes: 30,
            confirm_exit_active_sessions: false,
            enable_status_probes: false,
            status_probe_interval_secs: 120,
            status_probe_timeout_ms: 2500,
            auto_check_updates: false,
            last_seen_version: Some("2.0.0".to_string()),
            ..UiSettings::default()
        };
        let bytes = serde_json::to_vec_pretty(&settings).expect("serialize");
        atomic_write_file(&path, &bytes).expect("write");

        let loaded = load_ui_settings(dir.path()).expect("reload").clamped();
        assert_eq!(loaded.theme_mode, mode);
        assert_eq!(loaded.dashboard_layout, layout);
        assert!(!loaded.lock_on_windows_lock);
        assert_eq!(loaded.idle_lock_minutes, 30);
        assert!(!loaded.confirm_exit_active_sessions);
        assert!(!loaded.enable_status_probes);
        assert_eq!(loaded.status_probe_interval_secs, 120);
        assert_eq!(loaded.status_probe_timeout_ms, 2500);
        assert!(!loaded.auto_check_updates);
        assert_eq!(loaded.last_seen_version.as_deref(), Some("2.0.0"));
    }
}

#[test]
fn legacy_json_migrates_system_theme_and_ignores_density() {
    let legacy = r#"{"theme_mode":"system","density":"comfortable","sidebar_width":320,"rdp_default_keyboard_hook":"fullscreen_only","update_feed_url":"https://legacy.invalid/feed"}"#;
    let parsed = serde_json::from_str::<UiSettings>(legacy)
        .expect("legacy parse")
        .clamped();
    assert_eq!(parsed.theme_mode, UiThemeMode::Dark);
    assert_eq!(parsed.dashboard_layout, DashboardLayout::List);
    assert_eq!(parsed.sidebar_width, 320);
    assert!(parsed.lock_on_windows_lock);
    assert_eq!(parsed.idle_lock_minutes, 15);
    assert_eq!(parsed.rdp_default_keyboard_hook, "remote");
    assert!(parsed.last_seen_version.is_none());
    assert_eq!(UiSettings::default().rdp_default_keyboard_hook, "remote");
}

#[test]
fn rustdesk_cli_password_defaults_true_and_migrates_legacy_false_once() {
    assert!(UiSettings::default().allow_rustdesk_cli_password);
    assert!(UiSettings::default().rustdesk_cli_password_default_migrated);

    let dir = tempdir().expect("tempdir");
    let path = dir.path().join(UI_SETTINGS_FILE);

    // Ancien JSON sans flag de migration : allow_rustdesk_cli_password=false migre vers true
    fs::write(&path, r#"{"allow_rustdesk_cli_password":false}"#).expect("write legacy");
    let migrated = load_ui_settings(dir.path()).expect("migrate");
    assert!(migrated.allow_rustdesk_cli_password);
    assert!(migrated.rustdesk_cli_password_default_migrated);

    // Choix explicite ultérieur de l'utilisateur : false est préservé après migration
    let user_disabled = UiSettings {
        allow_rustdesk_cli_password: false,
        rustdesk_cli_password_default_migrated: true,
        ..UiSettings::default()
    };
    let bytes = serde_json::to_vec_pretty(&user_disabled).expect("serialize");
    atomic_write_file(&path, &bytes).expect("write disabled");

    let reloaded = load_ui_settings(dir.path()).expect("reload disabled");
    assert!(!reloaded.allow_rustdesk_cli_password);
    assert!(reloaded.rustdesk_cli_password_default_migrated);
}
