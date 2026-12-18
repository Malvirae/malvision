use std::collections::HashMap;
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

    let merged = mgr.merged_workspace().map_err(|e| e.to_string())?;
    let mut targets = Vec::new();
    let mut not_applicable = Vec::new();

    for mc in merged.connections {
        if let Some((host, port)) = extract_probe_target(&mc.connection) {
            targets.push(ProbeTarget {
                connection_id: mc.connection.id,
                host,
                port,
            });
        } else {
            not_applicable.push(mc.connection.id);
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

    if let Ok(mut net) = state.lock_net() {
        net.upsert_results(&results);
    }

    let _ = app.emit("net:probe-results", &results);
    Ok(results)
}

pub fn spawn_net_monitor_loop(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_millis(1500)).await;

        loop {
            let (enabled, interval_secs, notify) = {
                let state = app.state::<AppState>();
                let (en, secs) = state
                    .lock_settings()
                    .map(|s| (s.enable_status_probes, s.status_probe_interval_secs))
                    .unwrap_or((true, 60));
                (en, secs.clamp(15, 600), Arc::clone(&state.net_notify))
            };

            if enabled {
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
