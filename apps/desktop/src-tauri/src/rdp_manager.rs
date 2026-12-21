use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

#[cfg(windows)]
use malvision_protocols::rdp::{RdpHostBounds, RdpNativeHost};
use serde::Serialize;
use tauri::{AppHandle, Manager};
use uuid::Uuid;

use crate::sessions::SessionStatus;

#[cfg(windows)]
thread_local! {
    static MAIN_RDP_HOSTS: RefCell<HashMap<Uuid, RdpNativeHost>> = RefCell::new(HashMap::new());
}

#[derive(Debug, Clone, Serialize)]
pub struct RdpStatusEventDto {
    pub status: SessionStatus,
    pub detail: Option<String>,
    pub disconnect_code: Option<i32>,
    pub fullscreen: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct RdpSessionSnapshotDto {
    pub active: bool,
    pub status: SessionStatus,
    pub last_error: Option<String>,
    pub disconnect_code: Option<i32>,
    pub fullscreen: bool,
    pub window_label: String,
}

#[derive(Clone)]
struct RdpSessionMeta {
    status: SessionStatus,
    last_error: Option<String>,
    disconnect_code: Option<i32>,
    fullscreen: bool,
    window_label: String,
}

#[derive(Default)]
pub struct RdpStateRegistry {
    entries: HashMap<Uuid, RdpSessionMeta>,
    connecting_sessions: HashSet<Uuid>,
    display_gen: HashMap<Uuid, u64>,
}

impl RdpStateRegistry {
    pub fn try_begin_connecting(
        &mut self,
        session_id: Uuid,
        window_label: String,
    ) -> Result<(), ()> {
        if self.connecting_sessions.contains(&session_id) {
            return Err(());
        }
        self.connecting_sessions.insert(session_id);
        self.entries.insert(
            session_id,
            RdpSessionMeta {
                status: SessionStatus::Connecting,
                last_error: None,
                disconnect_code: None,
                fullscreen: false,
                window_label,
            },
        );
        Ok(())
    }

    pub fn clear_connecting(&mut self, session_id: Uuid) {
        self.connecting_sessions.remove(&session_id);
    }

    pub fn update_status(
        &mut self,
        session_id: Uuid,
        status: SessionStatus,
        detail: Option<String>,
        disconnect_code: Option<i32>,
    ) {
        if status != SessionStatus::Connecting {
            self.connecting_sessions.remove(&session_id);
        }
        if let Some(entry) = self.entries.get_mut(&session_id) {
            entry.status = status;
            entry.last_error =
                if matches!(status, SessionStatus::Error | SessionStatus::Disconnected) {
                    detail
                } else {
                    None
                };
            entry.disconnect_code = disconnect_code;
        }
    }

    pub fn set_fullscreen(&mut self, session_id: Uuid, fullscreen: bool) {
        if let Some(entry) = self.entries.get_mut(&session_id) {
            entry.fullscreen = fullscreen;
        }
    }

    pub fn set_window_label(&mut self, session_id: Uuid, window_label: String) {
        if let Some(entry) = self.entries.get_mut(&session_id) {
            entry.window_label = window_label;
        }
    }

    pub fn window_label(&self, session_id: Uuid) -> Option<String> {
        self.entries
            .get(&session_id)
            .map(|e| e.window_label.clone())
    }

    pub fn sessions_in_window(&self, window_label: &str) -> Vec<Uuid> {
        self.entries
            .iter()
            .filter_map(|(id, meta)| (meta.window_label == window_label).then_some(*id))
            .collect()
    }

    pub fn bump_display_gen(&mut self, session_id: Uuid) -> u64 {
        let next = self
            .display_gen
            .get(&session_id)
            .copied()
            .unwrap_or(0)
            .saturating_add(1);
        self.display_gen.insert(session_id, next);
        next
    }

    pub fn is_display_gen_current(&self, session_id: Uuid, gen_val: u64) -> bool {
        self.display_gen.get(&session_id).copied() == Some(gen_val)
            && self
                .entries
                .get(&session_id)
                .is_some_and(|e| e.status == SessionStatus::Connected)
    }

    pub fn snapshot(&self, session_id: Uuid) -> Option<RdpSessionSnapshotDto> {
        self.entries
            .get(&session_id)
            .map(|e| RdpSessionSnapshotDto {
                active: matches!(
                    e.status,
                    SessionStatus::Connecting | SessionStatus::Connected
                ),
                status: e.status,
                last_error: e.last_error.clone(),
                disconnect_code: e.disconnect_code,
                fullscreen: e.fullscreen,
                window_label: e.window_label.clone(),
            })
    }

    pub fn remove_session(&mut self, session_id: Uuid) {
        self.connecting_sessions.remove(&session_id);
        self.display_gen.remove(&session_id);
        self.entries.remove(&session_id);
    }

    pub fn clear_all(&mut self) -> Vec<Uuid> {
        self.connecting_sessions.clear();
        self.display_gen.clear();
        self.entries.drain().map(|(id, _)| id).collect()
    }
}

pub async fn run_on_main_async<F, T>(app: &AppHandle, f: F) -> Result<T, String>
where
    F: FnOnce() -> Result<T, String> + Send + 'static,
    T: Send + 'static,
{
    let (tx, rx) = tokio::sync::oneshot::channel();
    app.run_on_main_thread(move || {
        let _ = tx.send(f());
    })
    .map_err(|e| format!("Échec dispatch thread Win32 principal : {e}"))?;
    rx.await
        .map_err(|_| "Thread principal Win32 indisponible".to_string())?
}

pub fn resolve_parent_hwnd_raw(app: &AppHandle, window_label: &str) -> Result<isize, String> {
    #[cfg(windows)]
    {
        let win = app
            .get_window(window_label)
            .ok_or_else(|| format!("Fenêtre '{window_label}' introuvable"))?;
        let hwnd = win.hwnd().map_err(|e| e.to_string())?;
        Ok(hwnd.0 as isize)
    }
    #[cfg(not(windows))]
    {
        let _ = (app, window_label);
        Err("RDP natif supporté uniquement sur Windows".to_string())
    }
}

#[cfg(windows)]
pub fn with_main_hosts_mut<F, T>(f: F) -> T
where
    F: FnOnce(&mut HashMap<Uuid, RdpNativeHost>) -> T,
{
    MAIN_RDP_HOSTS.with(|cell| f(&mut cell.borrow_mut()))
}

#[cfg(windows)]
pub fn with_main_host_mut<F, T>(session_id: Uuid, f: F) -> Result<T, String>
where
    F: FnOnce(&mut RdpNativeHost) -> T,
{
    MAIN_RDP_HOSTS.with(|cell| {
        let mut map = cell.borrow_mut();
        let host = map
            .get_mut(&session_id)
            .ok_or_else(|| "Hôte ActiveX RDP non initialisé".to_string())?;
        Ok(f(host))
    })
}

pub fn destroy_rdp_session(app: &AppHandle, session_id: Uuid) {
    if let Ok(mut reg) = app.state::<crate::state::AppState>().lock_rdp() {
        reg.remove_session(session_id);
    }
    #[cfg(windows)]
    let _ = app.run_on_main_thread(move || {
        with_main_hosts_mut(|map| {
            if let Some(mut host) = map.remove(&session_id) {
                host.disconnect_and_destroy();
            }
        });
    });
}

pub fn destroy_all_rdp_sessions(app: &AppHandle) {
    if let Ok(mut reg) = app.state::<crate::state::AppState>().lock_rdp() {
        let _ = reg.clear_all();
    }
    #[cfg(windows)]
    let _ = app.run_on_main_thread(move || {
        with_main_hosts_mut(|map| {
            for (_, mut host) in map.drain() {
                host.disconnect_and_destroy();
            }
        });
    });
}

#[cfg(windows)]
pub fn insert_host_on_main(session_id: Uuid, host: RdpNativeHost) {
    with_main_hosts_mut(|map| {
        if let Some(mut prev) = map.insert(session_id, host) {
            prev.disconnect_and_destroy();
        }
    });
}

#[cfg(windows)]
pub fn sync_host_bounds_on_main(
    session_id: Uuid,
    new_parent_hwnd: Option<isize>,
    bounds: RdpHostBounds,
    visible: bool,
) -> Result<Option<(u32, u32)>, String> {
    with_main_host_mut(session_id, |host| {
        if let Some(hwnd) = new_parent_hwnd {
            host.reparent(hwnd, bounds, visible)
                .map_err(|e| e.to_string())?;
            Ok(None)
        } else {
            Ok(host.set_bounds(bounds, visible))
        }
    })?
}

/// Transfère un hôte ActiveX RDP actif vers une autre fenêtre Tauri sans déconnecter la session.
pub async fn reparent_rdp_session(
    app: &AppHandle,
    session_id: Uuid,
    target_window_label: &str,
    visible: bool,
) -> Result<(), String> {
    let exists = {
        let state = app.state::<crate::state::AppState>();
        let mut reg = state.lock_rdp()?;
        if reg.snapshot(session_id).is_some() {
            reg.set_window_label(session_id, target_window_label.to_string());
            true
        } else {
            false
        }
    };
    if !exists {
        return Ok(());
    }

    #[cfg(windows)]
    {
        let app_clone = app.clone();
        let target_label = target_window_label.to_string();
        run_on_main_async(app, move || {
            let new_hwnd = resolve_parent_hwnd_raw(&app_clone, &target_label)?;
            with_main_hosts_mut(|map| {
                if let Some(host) = map.get_mut(&session_id) {
                    let _ = host.reparent(
                        new_hwnd,
                        RdpHostBounds {
                            x: 0,
                            y: 0,
                            width: 100,
                            height: 100,
                        },
                        visible,
                    );
                }
            });
            Ok(())
        })
        .await?;
    }
    #[cfg(not(windows))]
    let _ = (target_window_label, visible);

    Ok(())
}

/// Masque tous les hôtes RDP natifs attachés à `window_label` absents de `visible_ids`.
pub async fn set_visible_rdp_sessions(
    app: &AppHandle,
    window_label: &str,
    visible_ids: Vec<Uuid>,
) -> Result<(), String> {
    let tracked: HashSet<Uuid> = app
        .state::<crate::state::AppState>()
        .lock_rdp()?
        .sessions_in_window(window_label)
        .into_iter()
        .collect();
    let visible_set: HashSet<Uuid> = visible_ids.into_iter().collect();

    #[cfg(windows)]
    {
        let app_clone = app.clone();
        let label_owned = window_label.to_string();
        run_on_main_async(app, move || {
            let target_parent = resolve_parent_hwnd_raw(&app_clone, &label_owned).ok();
            let mut hid_any = false;
            with_main_hosts_mut(|map| {
                for (&sid, host) in map.iter_mut() {
                    let in_window = tracked.contains(&sid)
                        || target_parent.is_some_and(|p| p == host.parent_hwnd_raw());
                    if in_window && !visible_set.contains(&sid) {
                        host.hide();
                        hid_any = true;
                    }
                }
            });
            if hid_any && visible_set.is_empty() {
                crate::focus::restore_main_webview_focus_on_main(&app_clone, &label_owned);
            }
            Ok(())
        })
        .await?;
    }
    #[cfg(not(windows))]
    let _ = (tracked, visible_set);

    Ok(())
}

/// Masque immédiatement tous les hôtes RDP natifs sur toutes les fenêtres (ex: verrouillage global).
pub fn hide_all_rdp_sessions(app: &AppHandle) {
    #[cfg(windows)]
    {
        let _ = app.run_on_main_thread(|| {
            with_main_hosts_mut(|map| {
                for host in map.values_mut() {
                    host.hide();
                }
            });
        });
    }
    #[cfg(not(windows))]
    let _ = app;
}
