use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use uuid::Uuid;

/// Lean WebView2 flags keeping hardware GPU acceleration enabled while disabling
/// unused Edge background services (OOUI, PDF OOUI, SmartScreen) and bounding disk cache.
pub const WEBVIEW2_LEAN_BROWSER_ARGS: &str =
    "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --disk-cache-size=33554432";

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct WebBoundsDto {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IntWebBounds {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl IntWebBounds {
    #[must_use]
    pub fn from_dto(dto: WebBoundsDto) -> Self {
        Self {
            x: dto.x.round() as i32,
            y: dto.y.round() as i32,
            width: (dto.width.round() as i32).max(100),
            height: (dto.height.round() as i32).max(100),
        }
    }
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
    pub last_bounds: Option<(IntWebBounds, bool)>,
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
            entry.last_bounds = None;
        }
    }

    /// Deduplicates integer-rounded bounds & visibility updates before calling WebView2 APIs.
    pub fn try_update_bounds(
        &mut self,
        session_id: Uuid,
        bounds: WebBoundsDto,
        visible: bool,
    ) -> Option<IntWebBounds> {
        let entry = self.entries.get_mut(&session_id)?;
        let rounded = IntWebBounds::from_dto(bounds);
        if let Some((prev_bounds, prev_visible)) = entry.last_bounds
            && prev_visible == visible
            && (!visible || prev_bounds == rounded)
        {
            return None;
        }
        entry.last_bounds = Some((rounded, visible));
        Some(rounded)
    }

    pub fn mark_hidden(&mut self, session_id: Uuid) -> bool {
        let Some(entry) = self.entries.get_mut(&session_id) else {
            return false;
        };
        if let Some((prev_bounds, prev_visible)) = entry.last_bounds {
            if !prev_visible {
                return false;
            }
            entry.last_bounds = Some((prev_bounds, false));
            true
        } else {
            false
        }
    }

    pub fn mark_all_hidden(&mut self) {
        for entry in self.entries.values_mut() {
            if let Some((prev_bounds, _)) = entry.last_bounds {
                entry.last_bounds = Some((prev_bounds, false));
            }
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
    let to_hide: Vec<String> = app
        .state::<crate::state::AppState>()
        .lock_web()
        .map(|mut w| {
            let entries = w.entries_in_window(window_label);
            let mut list = Vec::new();
            for (sid, wv_label) in entries {
                if !visible_set.contains(&sid) && w.mark_hidden(sid) {
                    list.push(wv_label);
                }
            }
            list
        })
        .unwrap_or_default();
    let mut hid_any = false;
    for wv_label in to_hide {
        if let Some(wv) = app.get_webview(&wv_label) {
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
        .map(|mut w| {
            w.mark_all_hidden();
            w.all_webview_labels()
        })
        .unwrap_or_default();
    for wv_label in labels {
        if let Some(wv) = app.get_webview(&wv_label) {
            let _ = wv.hide();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_entry() -> WebSessionEntry {
        WebSessionEntry {
            webview_label: "web-sess-1".to_string(),
            window_label: "main".to_string(),
            current_url: "https://example.test".to_string(),
            isolated_session: true,
            ignore_cert_errors: false,
            user_agent: None,
            data_dir: PathBuf::from("."),
            last_bounds: None,
        }
    }

    #[test]
    fn deduplicates_rounded_bounds_and_cleans_up_entries() {
        let mut mgr = WebSessionManager::default();
        let id = Uuid::now_v7();
        mgr.upsert(id, sample_entry());

        let first = WebBoundsDto {
            x: 10.2,
            y: 20.4,
            width: 800.1,
            height: 600.2,
        };
        let same_rounded = WebBoundsDto {
            x: 10.4,
            y: 20.1,
            width: 800.4,
            height: 599.8,
        };
        let moved = WebBoundsDto {
            x: 11.0,
            y: 20.0,
            width: 800.0,
            height: 600.0,
        };

        assert_eq!(
            mgr.try_update_bounds(id, first, true),
            Some(IntWebBounds {
                x: 10,
                y: 20,
                width: 800,
                height: 600
            })
        );
        assert!(mgr.try_update_bounds(id, same_rounded, true).is_none());
        assert!(mgr.try_update_bounds(id, moved, true).is_some());
        assert!(mgr.try_update_bounds(id, moved, false).is_some());
        assert!(mgr.try_update_bounds(id, first, false).is_none());
        assert!(!mgr.mark_hidden(id));

        assert!(mgr.remove(id).is_some());
        assert!(mgr.get(id).is_none());
        assert!(mgr.try_update_bounds(id, moved, true).is_none());
    }
}
