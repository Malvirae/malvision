use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use malvision_crypto::{SecretString, WindowsDpapiSealer};
use malvision_vault::VaultManager;
use malvision_vault::fs_util::atomic_write_file;
use serde::{Deserialize, Serialize};

use crate::file_manager::FileSessionManager;
use crate::net_monitor::NetMonitorState;
use crate::rdp_manager::RdpStateRegistry;
use crate::sessions::SessionRegistry;
use crate::ssh_manager::SshSessionManager;
use crate::web_manager::WebSessionManager;

const UI_SETTINGS_FILE: &str = "ui_settings.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UiThemeMode {
    #[default]
    #[serde(alias = "system")]
    Dark,
    Light,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DashboardLayout {
    #[default]
    List,
    #[serde(alias = "grid")]
    Cards,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiSettings {
    #[serde(default)]
    pub theme_mode: UiThemeMode,
    #[serde(default)]
    pub dashboard_layout: DashboardLayout,
    #[serde(default = "default_sidebar_width")]
    pub sidebar_width: u16,
    #[serde(default)]
    pub close_to_tray: bool,
    #[serde(default)]
    pub lock_on_tray_minimize: bool,
    #[serde(default)]
    pub start_minimized: bool,
    #[serde(default = "default_clipboard_clear_secs")]
    pub clipboard_clear_secs: u64,
    #[serde(default = "default_lock_on_windows_lock")]
    pub lock_on_windows_lock: bool,
    #[serde(default = "default_idle_lock_minutes")]
    pub idle_lock_minutes: u32,
    #[serde(default = "default_confirm_exit_active_sessions")]
    pub confirm_exit_active_sessions: bool,
    #[serde(default)]
    pub anydesk_path: Option<String>,
    #[serde(default)]
    pub rustdesk_path: Option<String>,
    #[serde(default)]
    pub allow_rustdesk_cli_password: bool,
    #[serde(default = "default_rdp_keyboard_hook")]
    pub rdp_default_keyboard_hook: String,
    #[serde(default = "default_enable_status_probes")]
    pub enable_status_probes: bool,
    #[serde(default = "default_status_probe_interval_secs")]
    pub status_probe_interval_secs: u64,
    #[serde(default = "default_status_probe_timeout_ms")]
    pub status_probe_timeout_ms: u64,
    #[serde(default = "default_auto_check_updates")]
    pub auto_check_updates: bool,
    #[serde(default)]
    pub update_feed_url: String,
}

const fn default_sidebar_width() -> u16 {
    296
}

const fn default_clipboard_clear_secs() -> u64 {
    20
}

const fn default_lock_on_windows_lock() -> bool {
    true
}

const fn default_idle_lock_minutes() -> u32 {
    15
}

const fn default_confirm_exit_active_sessions() -> bool {
    true
}

fn default_rdp_keyboard_hook() -> String {
    "remote".to_string()
}

const fn default_enable_status_probes() -> bool {
    true
}

const fn default_status_probe_interval_secs() -> u64 {
    60
}

const fn default_status_probe_timeout_ms() -> u64 {
    1800
}

const fn default_auto_check_updates() -> bool {
    true
}

impl Default for UiSettings {
    fn default() -> Self {
        Self {
            theme_mode: UiThemeMode::Dark,
            dashboard_layout: DashboardLayout::List,
            sidebar_width: default_sidebar_width(),
            close_to_tray: false,
            lock_on_tray_minimize: false,
            start_minimized: false,
            clipboard_clear_secs: default_clipboard_clear_secs(),
            lock_on_windows_lock: default_lock_on_windows_lock(),
            idle_lock_minutes: default_idle_lock_minutes(),
            confirm_exit_active_sessions: default_confirm_exit_active_sessions(),
            anydesk_path: None,
            rustdesk_path: None,
            allow_rustdesk_cli_password: false,
            rdp_default_keyboard_hook: default_rdp_keyboard_hook(),
            enable_status_probes: default_enable_status_probes(),
            status_probe_interval_secs: default_status_probe_interval_secs(),
            status_probe_timeout_ms: default_status_probe_timeout_ms(),
            auto_check_updates: default_auto_check_updates(),
            update_feed_url: String::new(),
        }
    }
}

impl UiSettings {
    pub fn clamped(mut self) -> Self {
        self.sidebar_width = self.sidebar_width.clamp(240, 460);
        self.clipboard_clear_secs = self.clipboard_clear_secs.clamp(5, 300);
        self.idle_lock_minutes = self.idle_lock_minutes.min(240);
        self.status_probe_interval_secs = self.status_probe_interval_secs.clamp(15, 600);
        self.status_probe_timeout_ms = self.status_probe_timeout_ms.clamp(500, 10_000);
        if self.rdp_default_keyboard_hook != "local" {
            self.rdp_default_keyboard_hook = default_rdp_keyboard_hook();
        }
        self.update_feed_url = self.update_feed_url.trim().to_string();
        self
    }
}

pub struct AppState {
    pub manager: Mutex<VaultManager>,
    pub settings: Mutex<UiSettings>,
    pub sessions: Mutex<SessionRegistry>,
    pub ssh: Arc<Mutex<SshSessionManager>>,
    pub files: Arc<Mutex<FileSessionManager>>,
    pub rdp: Arc<Mutex<RdpStateRegistry>>,
    pub web: Arc<Mutex<WebSessionManager>>,
    pub net: Arc<Mutex<NetMonitorState>>,
    pub net_notify: Arc<tokio::sync::Notify>,
    pub quitting_confirmed: AtomicBool,
    pub is_portable: bool,
    pub data_dir: PathBuf,
    pub clipboard_gen: Arc<AtomicU64>,
    pub last_copied_secret: Arc<Mutex<Option<SecretString>>>,
    pub session_lock_hwnd: Arc<AtomicIsize>,
    pub app_locked: AtomicBool,
}

impl AppState {
    pub fn bootstrap() -> Result<Self, String> {
        let paths = crate::paths::resolve_app_paths()?;
        let data_dir = paths.data_dir;
        let sealer = WindowsDpapiSealer;
        let manager =
            VaultManager::initialize_desktop(&data_dir, &sealer).map_err(|e| e.to_string())?;
        let starts_locked =
            !manager.registry().vaults().is_empty() && manager.unlocked_vault_count() == 0;
        let settings = load_ui_settings(&data_dir)?.clamped();

        Ok(Self {
            manager: Mutex::new(manager),
            settings: Mutex::new(settings),
            sessions: Mutex::new(SessionRegistry::default()),
            ssh: Arc::new(Mutex::new(SshSessionManager::default())),
            files: Arc::new(Mutex::new(FileSessionManager::default())),
            rdp: Arc::new(Mutex::new(RdpStateRegistry::default())),
            web: Arc::new(Mutex::new(WebSessionManager::default())),
            net: Arc::new(Mutex::new(NetMonitorState::default())),
            net_notify: Arc::new(tokio::sync::Notify::new()),
            quitting_confirmed: AtomicBool::new(false),
            is_portable: paths.is_portable,
            data_dir,
            clipboard_gen: Arc::new(AtomicU64::new(0)),
            last_copied_secret: Arc::new(Mutex::new(None)),
            session_lock_hwnd: Arc::new(AtomicIsize::new(0)),
            app_locked: AtomicBool::new(starts_locked),
        })
    }

    pub fn purge_clipboard_if_owned(&self) {
        self.clipboard_gen.fetch_add(1, Ordering::SeqCst);
        let secret_opt = self
            .last_copied_secret
            .lock()
            .ok()
            .and_then(|mut guard| guard.take());
        let Some(secret) = secret_opt else {
            return;
        };
        if let Ok(mut clipboard) = arboard::Clipboard::new()
            && let Ok(current) = clipboard.get_text()
            && current == secret.expose_secret()
        {
            let _ = clipboard.clear();
        }
    }

    pub fn lock_manager(&self) -> Result<MutexGuard<'_, VaultManager>, String> {
        self.manager
            .lock()
            .map_err(|_| "verrou interne VaultManager corrompu".to_string())
    }

    pub fn lock_settings(&self) -> Result<MutexGuard<'_, UiSettings>, String> {
        self.settings
            .lock()
            .map_err(|_| "verrou interne UiSettings corrompu".to_string())
    }

    pub fn lock_sessions(&self) -> Result<MutexGuard<'_, SessionRegistry>, String> {
        self.sessions
            .lock()
            .map_err(|_| "verrou interne SessionRegistry corrompu".to_string())
    }

    pub fn lock_ssh(&self) -> Result<MutexGuard<'_, SshSessionManager>, String> {
        self.ssh
            .lock()
            .map_err(|_| "verrou interne SshSessionManager corrompu".to_string())
    }

    pub fn disconnect_ssh_session(&self, session_id: uuid::Uuid) {
        if let Ok(mut ssh) = self.ssh.lock() {
            ssh.disconnect_session(session_id);
        }
    }

    pub fn disconnect_all_ssh_sessions(&self) {
        if let Ok(mut ssh) = self.ssh.lock() {
            ssh.disconnect_all();
        }
    }

    pub fn lock_files(&self) -> Result<MutexGuard<'_, FileSessionManager>, String> {
        self.files
            .lock()
            .map_err(|_| "verrou interne FileSessionManager corrompu".to_string())
    }

    pub fn disconnect_file_session(&self, session_id: uuid::Uuid) {
        if let Ok(mut files) = self.files.lock() {
            files.disconnect_session(session_id);
        }
    }

    pub fn disconnect_all_file_sessions(&self) {
        if let Ok(mut files) = self.files.lock() {
            files.disconnect_all();
        }
    }

    pub fn lock_rdp(&self) -> Result<MutexGuard<'_, RdpStateRegistry>, String> {
        self.rdp
            .lock()
            .map_err(|_| "verrou interne RdpStateRegistry corrompu".to_string())
    }

    pub fn lock_web(&self) -> Result<MutexGuard<'_, WebSessionManager>, String> {
        self.web
            .lock()
            .map_err(|_| "verrou interne WebSessionManager corrompu".to_string())
    }

    pub fn lock_net(&self) -> Result<MutexGuard<'_, NetMonitorState>, String> {
        self.net
            .lock()
            .map_err(|_| "verrou interne NetMonitorState corrompu".to_string())
    }

    pub fn cancel_all_net_tasks(&self) {
        if let Ok(mut net) = self.net.lock() {
            net.cancel_all();
        }
    }

    pub fn save_settings(&self, settings: &UiSettings) -> Result<(), String> {
        let bytes = serde_json::to_vec_pretty(settings).map_err(|e| e.to_string())?;
        atomic_write_file(&self.data_dir.join(UI_SETTINGS_FILE), &bytes).map_err(|e| e.to_string())
    }
}

fn load_ui_settings(data_dir: &Path) -> Result<UiSettings, String> {
    let path = data_dir.join(UI_SETTINGS_FILE);
    if !path.exists() {
        return Ok(UiSettings::default());
    }
    let raw = fs::read(&path).map_err(|e| e.to_string())?;
    serde_json::from_slice::<UiSettings>(&raw).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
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
                update_feed_url: "  https://example.invalid/latest.json  ".to_string(),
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
            assert_eq!(
                loaded.update_feed_url,
                "https://example.invalid/latest.json"
            );
        }
    }

    #[test]
    fn legacy_json_migrates_system_theme_and_ignores_density() {
        let legacy = r#"{"theme_mode":"system","density":"comfortable","sidebar_width":320,"rdp_default_keyboard_hook":"fullscreen_only"}"#;
        let parsed = serde_json::from_str::<UiSettings>(legacy)
            .expect("legacy parse")
            .clamped();
        assert_eq!(parsed.theme_mode, UiThemeMode::Dark);
        assert_eq!(parsed.dashboard_layout, DashboardLayout::List);
        assert_eq!(parsed.sidebar_width, 320);
        assert!(parsed.lock_on_windows_lock);
        assert_eq!(parsed.idle_lock_minutes, 15);
        assert_eq!(parsed.rdp_default_keyboard_hook, "remote");
        assert_eq!(UiSettings::default().rdp_default_keyboard_hook, "remote");
    }
}
