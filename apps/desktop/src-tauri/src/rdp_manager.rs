use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

#[cfg(windows)]
use malvision_protocols::rdp::{RdpHostBounds, RdpNativeHost};
use tauri::{AppHandle, Manager};
use uuid::Uuid;

#[path = "rdp_registry.rs"]
mod rdp_registry;

pub use rdp_registry::{RdpSessionSnapshotDto, RdpStateRegistry, RdpStatusEventDto};

#[cfg(windows)]
thread_local! {
    static MAIN_RDP_HOSTS: RefCell<HashMap<Uuid, RdpNativeHost>> = RefCell::new(HashMap::new());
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
                if map.is_empty() {
                    malvision_protocols::rdp::trim_after_all_rdp_closed();
                }
            }
        });
    });
}

/// Attend la destruction COM/Win32 complète de l'hôte ActiveX sur le thread principal.
pub async fn destroy_rdp_session_async(app: &AppHandle, session_id: Uuid) {
    #[cfg(windows)]
    let _ = run_on_main_async(app, move || {
        with_main_hosts_mut(|map| {
            if let Some(mut host) = map.remove(&session_id) {
                host.disconnect_and_destroy();
                if map.is_empty() {
                    malvision_protocols::rdp::trim_after_all_rdp_closed();
                }
            }
        });
        Ok(())
    })
    .await;
    #[cfg(not(windows))]
    let _ = (app, session_id);
}

pub fn destroy_all_rdp_sessions(app: &AppHandle) {
    if let Ok(mut reg) = app.state::<crate::state::AppState>().lock_rdp() {
        let _ = reg.clear_all();
    }
    #[cfg(windows)]
    let _ = app.run_on_main_thread(move || {
        with_main_hosts_mut(|map| {
            let had_any = !map.is_empty();
            for (_, mut host) in map.drain() {
                host.disconnect_and_destroy();
            }
            if had_any {
                malvision_protocols::rdp::trim_after_all_rdp_closed();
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
                    if in_window && !visible_set.contains(&sid) && host.hide() {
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
                    let _ = host.hide();
                }
            });
        });
    }
    #[cfg(not(windows))]
    let _ = app;
}
