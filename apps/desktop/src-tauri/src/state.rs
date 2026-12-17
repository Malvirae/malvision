use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicU64;
use std::sync::{Arc, Mutex, MutexGuard};

use malvision_crypto::WindowsDpapiSealer;
use malvision_vault::VaultManager;
use malvision_vault::fs_util::{atomic_write_file, default_v2_data_dir};
use serde::{Deserialize, Serialize};

const UI_SETTINGS_FILE: &str = "ui_settings.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UiThemeMode {
    #[default]
    Dark,
    Light,
    System,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UiDensity {
    #[default]
    Comfortable,
    Compact,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiSettings {
    #[serde(default)]
    pub theme_mode: UiThemeMode,
    #[serde(default)]
    pub density: UiDensity,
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
}

const fn default_sidebar_width() -> u16 {
    296
}

const fn default_clipboard_clear_secs() -> u64 {
    20
}

impl Default for UiSettings {
    fn default() -> Self {
        Self {
            theme_mode: UiThemeMode::Dark,
            density: UiDensity::Comfortable,
            sidebar_width: default_sidebar_width(),
            close_to_tray: false,
            lock_on_tray_minimize: false,
            start_minimized: false,
            clipboard_clear_secs: default_clipboard_clear_secs(),
        }
    }
}

impl UiSettings {
    pub fn clamped(mut self) -> Self {
        self.sidebar_width = self.sidebar_width.clamp(240, 460);
        self.clipboard_clear_secs = self.clipboard_clear_secs.clamp(5, 300);
        self
    }
}

pub struct AppState {
    pub manager: Mutex<VaultManager>,
    pub settings: Mutex<UiSettings>,
    pub data_dir: PathBuf,
    pub clipboard_gen: Arc<AtomicU64>,
}

impl AppState {
    pub fn bootstrap() -> Result<Self, String> {
        let data_dir = default_v2_data_dir().map_err(|e| e.to_string())?;
        let sealer = WindowsDpapiSealer;
        let manager = VaultManager::initialize(&data_dir, &sealer).map_err(|e| e.to_string())?;
        let settings = load_ui_settings(&data_dir)?.clamped();

        Ok(Self {
            manager: Mutex::new(manager),
            settings: Mutex::new(settings),
            data_dir,
            clipboard_gen: Arc::new(AtomicU64::new(0)),
        })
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
