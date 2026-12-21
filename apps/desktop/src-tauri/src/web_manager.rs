use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct WebBoundsDto {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct WebNavEventDto {
    pub url: String,
    pub isolated_session: bool,
    pub ignore_cert_errors: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct WebSessionSnapshotDto {
    pub open: bool,
    pub window_label: String,
    pub current_url: String,
    pub isolated_session: bool,
    pub ignore_cert_errors: bool,
}

#[derive(Clone)]
pub struct WebSessionEntry {
    pub webview_label: String,
    pub window_label: String,
    pub current_url: String,
    pub isolated_session: bool,
    pub ignore_cert_errors: bool,
    pub user_agent: Option<String>,
    pub data_dir: PathBuf,
}

impl WebSessionEntry {
    pub fn snapshot(&self) -> WebSessionSnapshotDto {
        WebSessionSnapshotDto {
            open: true,
            window_label: self.window_label.clone(),
            current_url: self.current_url.clone(),
            isolated_session: self.isolated_session,
            ignore_cert_errors: self.ignore_cert_errors,
        }
    }
}

#[derive(Default)]
pub struct WebSessionManager {
    entries: HashMap<Uuid, WebSessionEntry>,
}

impl WebSessionManager {
    pub fn get(&self, session_id: Uuid) -> Option<WebSessionEntry> {
        self.entries.get(&session_id).cloned()
    }

    pub fn upsert(&mut self, session_id: Uuid, entry: WebSessionEntry) {
        self.entries.insert(session_id, entry);
    }

    pub fn update_url(&mut self, session_id: Uuid, url: String) {
        if let Some(entry) = self.entries.get_mut(&session_id) {
            entry.current_url = url;
        }
    }

    pub fn update_window_label(&mut self, session_id: Uuid, window_label: String) {
        if let Some(entry) = self.entries.get_mut(&session_id) {
            entry.window_label = window_label;
        }
    }

    pub fn remove(&mut self, session_id: Uuid) -> Option<WebSessionEntry> {
        self.entries.remove(&session_id)
    }

    pub fn drain_all(&mut self) -> Vec<WebSessionEntry> {
        self.entries.drain().map(|(_, v)| v).collect()
    }

    pub fn entries_in_window(&self, window_label: &str) -> Vec<(Uuid, String)> {
        self.entries
            .iter()
            .filter(|&(_, entry)| entry.window_label == window_label)
            .map(|(id, entry)| (*id, entry.webview_label.clone()))
            .collect()
    }

    pub fn all_webview_labels(&self) -> Vec<String> {
        self.entries
            .values()
            .map(|entry| entry.webview_label.clone())
            .collect()
    }
}

pub fn close_web_session(app: &AppHandle, session_id: Uuid) {
    let removed = app
        .state::<crate::state::AppState>()
        .lock_web()
        .ok()
        .and_then(|mut w| w.remove(session_id));
    if let Some(entry) = removed
        && let Some(wv) = app.get_webview(&entry.webview_label)
    {
        let _ = wv.close();
    }
}

pub fn close_all_web_sessions(app: &AppHandle) {
    let entries = app
        .state::<crate::state::AppState>()
        .lock_web()
        .map(|mut w| w.drain_all())
        .unwrap_or_default();
    for entry in entries {
        if let Some(wv) = app.get_webview(&entry.webview_label) {
            let _ = wv.close();
        }
    }
}

pub fn set_visible_web_sessions(app: &AppHandle, window_label: &str, visible_ids: &[Uuid]) {
    let visible_set: HashSet<Uuid> = visible_ids.iter().copied().collect();
    let entries = app
        .state::<crate::state::AppState>()
        .lock_web()
        .map(|w| w.entries_in_window(window_label))
        .unwrap_or_default();
    let mut hid_any = false;
    for (sid, wv_label) in entries {
        if !visible_set.contains(&sid)
            && let Some(wv) = app.get_webview(&wv_label)
        {
            let _ = wv.hide();
            hid_any = true;
        }
    }
    if hid_any && visible_set.is_empty() {
        crate::focus::restore_main_webview_focus(app, window_label);
    }
}

/// Masque immédiatement toutes les child webviews WebView2 sur toutes les fenêtres.
pub fn hide_all_web_sessions(app: &AppHandle) {
    let labels = app
        .state::<crate::state::AppState>()
        .lock_web()
        .map(|w| w.all_webview_labels())
        .unwrap_or_default();
    for wv_label in labels {
        if let Some(wv) = app.get_webview(&wv_label) {
            let _ = wv.hide();
        }
    }
}
