use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use chrono::Utc;
use malvision_core::ConnectionId;
use malvision_net::{
    CancelToken, HostProbeResult, ProbeState, ProbeTarget, extract_probe_target, probe_batch,
};
use malvision_vault::VaultStatus;
use tauri::{AppHandle, Emitter, Manager};

use crate::state::AppState;

#[derive(Default)]
pub struct NetMonitorState {
    statuses: HashMap<ConnectionId, HostProbeResult>,
    scanning: bool,
    diag_tokens: HashMap<String, CancelToken>,
    wol_tokens: HashMap<ConnectionId, CancelToken>,
}

impl NetMonitorState {
    pub fn snapshot(&self) -> Vec<HostProbeResult> {
        self.statuses.values().cloned().collect()
    }

    pub fn upsert_results(&mut self, results: &[HostProbeResult]) {
        for r in results {
            self.statuses.insert(r.connection_id, r.clone());
        }
    }

    /// Inserts probe results and returns only entries whose `(state, latency_ms, detail)` changed.
    pub fn upsert_results_changed(&mut self, results: &[HostProbeResult]) -> Vec<HostProbeResult> {
        let mut changed = Vec::new();
        for r in results {
            let is_changed = self.statuses.get(&r.connection_id).is_none_or(|prev| {
                prev.state != r.state || prev.latency_ms != r.latency_ms || prev.detail != r.detail
            });
            self.statuses.insert(r.connection_id, r.clone());
            if is_changed {
                changed.push(r.clone());
            }
        }
        changed
    }

    /// Removes probe statuses for connections that no longer exist in unlocked vaults.
    pub fn prune_stale(&mut self, active_ids: &HashSet<ConnectionId>) {
        self.statuses.retain(|id, _| active_ids.contains(id));
    }

    pub fn register_diag(&mut self, diag_id: String, token: CancelToken) {
        if let Some(prev) = self.diag_tokens.insert(diag_id, token) {
            prev.cancel();
        }
    }

    pub fn cancel_diag(&mut self, diag_id: &str) -> bool {
        if let Some(tok) = self.diag_tokens.remove(diag_id) {
            tok.cancel();
            true
        } else {
            false
        }
    }

    pub fn remove_diag(&mut self, diag_id: &str) {
        self.diag_tokens.remove(diag_id);
    }

    pub fn register_wol(&mut self, conn_id: ConnectionId, token: CancelToken) {
        if let Some(prev) = self.wol_tokens.insert(conn_id, token) {
            prev.cancel();
        }
    }

    pub fn cancel_wol(&mut self, conn_id: ConnectionId) -> bool {
        if let Some(tok) = self.wol_tokens.remove(&conn_id) {
            tok.cancel();
            true
        } else {
            false
        }
    }

    pub fn remove_wol(&mut self, conn_id: ConnectionId) {
        self.wol_tokens.remove(&conn_id);
    }

    pub fn cancel_all(&mut self) {
        for (_id, tok) in self.diag_tokens.drain() {
            tok.cancel();
        }
        for (_id, tok) in self.wol_tokens.drain() {
            tok.cancel();
        }
    }

    pub fn try_begin_scan(&mut self) -> bool {
        if self.scanning {
            false
        } else {
            self.scanning = true;
            true
        }
    }

    pub fn end_scan(&mut self) {
        self.scanning = false;
    }
}

struct ScanGuard {
    net: Arc<Mutex<NetMonitorState>>,
}

impl Drop for ScanGuard {
    fn drop(&mut self) {
        if let Ok(mut guard) = self.net.lock() {
            guard.end_scan();
        }
    }
}

pub(crate) fn collect_probe_targets(
    state: &AppState,
) -> Result<(bool, Vec<ProbeTarget>, Vec<ConnectionId>), String> {
    let mgr = state.lock_manager()?;
    let has_unlocked = mgr
        .registry()
        .vaults()
        .iter()
        .any(|v| mgr.status(v.id) == Some(&VaultStatus::Unlocked));
    if !has_unlocked {
        return Ok((false, Vec::new(), Vec::new()));
    }

    let connections = mgr.list_unlocked_connections().map_err(|e| e.to_string())?;
    let mut targets = Vec::new();
    let mut not_applicable = Vec::new();

    for conn in connections {
        if let Some((host, port)) = extract_probe_target(&conn) {
            targets.push(ProbeTarget {
                connection_id: conn.id,
                host,
                port,
            });
        } else {
            not_applicable.push(conn.id);
        }
    }

    Ok((true, targets, not_applicable))
}

pub async fn run_probe_all(app: &AppHandle) -> Result<Vec<HostProbeResult>, String> {
    let state = app.state::<AppState>();
    {
        let mut net = state.lock_net()?;
        if !net.try_begin_scan() {
            return Ok(net.snapshot());
        }
    }
    let _guard = ScanGuard {
        net: Arc::clone(&state.net),
    };

    let (has_unlocked, targets, not_applicable) = collect_probe_targets(&state)?;
    if !has_unlocked {
        return Ok(Vec::new());
    }

    let timeout_ms = state
        .lock_settings()
        .map(|s| s.status_probe_timeout_ms)
        .unwrap_or(1800);

    let mut results = probe_batch(targets, timeout_ms, 20).await;
    let now = Utc::now();
    for conn_id in not_applicable {
        results.push(HostProbeResult {
            connection_id: conn_id,
            state: ProbeState::NotApplicable,
            latency_ms: None,
            checked_at: now,
            detail: None,
        });
    }

    let active_ids: HashSet<ConnectionId> = results.iter().map(|r| r.connection_id).collect();
    let changed = if let Ok(mut net) = state.lock_net() {
        net.prune_stale(&active_ids);
        net.upsert_results_changed(&results)
    } else {
        Vec::new()
    };

    if !changed.is_empty() {
        let _ = app.emit("net:probe-results", &changed);
    }
    Ok(results)
}

/// Pauses automatic network probing when the window is hidden/minimized or an RDP session is fullscreen.
#[must_use]
pub const fn should_pause_probing(
    window_minimized: bool,
    window_hidden: bool,
    any_rdp_fullscreen: bool,
) -> bool {
    window_minimized || window_hidden || any_rdp_fullscreen
}

pub fn spawn_net_monitor_loop(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_millis(1500)).await;

        loop {
            let (enabled, interval_secs, notify, any_rdp_fs) = {
                let state = app.state::<AppState>();
                let (en, secs) = state
                    .lock_settings()
                    .map(|s| (s.enable_status_probes, s.status_probe_interval_secs))
                    .unwrap_or((true, 60));
                let rdp_fs = state
                    .lock_rdp()
                    .map(|r| r.has_any_fullscreen())
                    .unwrap_or(false);
                (
                    en,
                    secs.clamp(30, 600),
                    Arc::clone(&state.net_notify),
                    rdp_fs,
                )
            };

            let (minimized, hidden) = app
                .get_window("main")
                .map(|w| {
                    (
                        w.is_minimized().unwrap_or(false),
                        !w.is_visible().unwrap_or(true),
                    )
                })
                .unwrap_or((false, false));

            if enabled && !should_pause_probing(minimized, hidden, any_rdp_fs) {
                let _ = run_probe_all(&app).await;
            }

            tokio::select! {
                () = notify.notified() => {
                    tokio::time::sleep(Duration::from_millis(200)).await;
                }
                () = tokio::time::sleep(Duration::from_secs(interval_secs)) => {}
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn probe(id: ConnectionId, state: ProbeState, latency_ms: Option<u32>) -> HostProbeResult {
        HostProbeResult {
            connection_id: id,
            state,
            latency_ms,
            checked_at: Utc::now(),
            detail: None,
        }
    }

    #[test]
    fn upsert_results_changed_filters_unchanged_probes() {
        let mut monitor = NetMonitorState::default();
        let id_a = ConnectionId::new();
        let id_b = ConnectionId::new();

        let first = vec![
            probe(id_a, ProbeState::Online, Some(12)),
            probe(id_b, ProbeState::Offline, None),
        ];
        assert_eq!(monitor.upsert_results_changed(&first).len(), 2);

        // Only checked_at changed -> 0 emitted diffs
        let identical = vec![
            probe(id_a, ProbeState::Online, Some(12)),
            probe(id_b, ProbeState::Offline, None),
        ];
        assert!(monitor.upsert_results_changed(&identical).is_empty());

        // Latency change on A only -> 1 emitted diff
        let latency_changed = vec![
            probe(id_a, ProbeState::Online, Some(18)),
            probe(id_b, ProbeState::Offline, None),
        ];
        let diff = monitor.upsert_results_changed(&latency_changed);
        assert_eq!(diff.len(), 1);
        assert_eq!(diff[0].connection_id, id_a);
        assert_eq!(diff[0].latency_ms, Some(18));
    }

    #[test]
    fn should_pause_probing_and_prune_stale_entries() {
        assert!(!should_pause_probing(false, false, false));
        assert!(should_pause_probing(true, false, false));
        assert!(should_pause_probing(false, true, false));
        assert!(should_pause_probing(false, false, true));

        let mut monitor = NetMonitorState::default();
        let id_keep = ConnectionId::new();
        let id_drop = ConnectionId::new();
        monitor.upsert_results(&[
            probe(id_keep, ProbeState::Online, Some(5)),
            probe(id_drop, ProbeState::Offline, None),
        ]);
        let active: HashSet<ConnectionId> = [id_keep].into_iter().collect();
        monitor.prune_stale(&active);
        let snap = monitor.snapshot();
        assert_eq!(snap.len(), 1);
        assert_eq!(snap[0].connection_id, id_keep);
    }
}
