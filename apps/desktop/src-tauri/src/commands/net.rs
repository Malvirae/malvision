use std::sync::Arc;

use chrono::Utc;
use malvision_core::ConnectionId;
use malvision_net::{
    COMMON_ADMIN_PORTS, CancelToken, DnsResult, HostProbeResult, PortCheckResult, ProbeState,
    extract_probe_target, probe_tcp, resolve_host, run_ping, run_traceroute, scan_ports,
    wake_and_wait,
};
use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

use crate::net_monitor::run_probe_all;
use crate::state::AppState;

#[derive(Debug, Clone, Serialize)]
pub struct DiagDoneDto {
    pub cancelled: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct WolOnlineDto {
    pub connection_id: ConnectionId,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub latency_ms: Option<u32>,
}

#[tauri::command]
pub fn net_get_probe_statuses(state: State<'_, AppState>) -> Result<Vec<HostProbeResult>, String> {
    Ok(state.lock_net()?.snapshot())
}

#[tauri::command]
pub async fn net_probe_all_now(app: AppHandle) -> Result<Vec<HostProbeResult>, String> {
    run_probe_all(&app).await
}

#[tauri::command]
pub async fn net_probe_connection(
    connection_id: ConnectionId,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<HostProbeResult, String> {
    let (target, timeout_ms) = {
        let mgr = state.lock_manager()?;
        let vault_id = mgr
            .find_connection_vault(connection_id)
            .map_err(|e| e.to_string())?;
        let conn = mgr
            .store(vault_id)
            .map_err(|e| e.to_string())?
            .get_connection(connection_id)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| format!("Connexion introuvable : {connection_id}"))?;
        let timeout_ms = state
            .lock_settings()
            .map(|s| s.status_probe_timeout_ms)
            .unwrap_or(1800);
        (extract_probe_target(&conn), timeout_ms)
    };

    let result = match target {
        Some((host, port)) => probe_tcp(connection_id, &host, port, timeout_ms).await,
        None => HostProbeResult {
            connection_id,
            state: ProbeState::NotApplicable,
            latency_ms: None,
            checked_at: Utc::now(),
            detail: None,
        },
    };

    if let Ok(mut net) = state.lock_net() {
        net.upsert_results(std::slice::from_ref(&result));
    }
    let _ = app.emit("net:probe-results", vec![result.clone()]);
    Ok(result)
}

#[tauri::command]
pub async fn net_diag_dns(host: String) -> Result<DnsResult, String> {
    resolve_host(&host, 4000).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn net_diag_ports(
    host: String,
    extra_ports: Vec<u16>,
) -> Result<Vec<PortCheckResult>, String> {
    let mut list: Vec<(u16, &str)> = COMMON_ADMIN_PORTS.to_vec();
    for p in extra_ports {
        if p > 0 && !list.iter().any(|(existing, _)| *existing == p) {
            list.push((p, "Cible / Custom"));
        }
    }
    scan_ports(&host, &list, 1500)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn net_diag_ping_start(
    diag_id: String,
    host: String,
    count: u16,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let token = CancelToken::new();
    state
        .lock_net()?
        .register_diag(diag_id.clone(), token.clone());

    let net_arc = Arc::clone(&state.net);
    let reply_event = format!("net:ping:{diag_id}");
    let done_event = format!("net:ping-done:{diag_id}");

    tauri::async_runtime::spawn(async move {
        let res = run_ping(&host, count, 1500, token.clone(), |reply| {
            let _ = app.emit(&reply_event, &reply);
        })
        .await;

        if let Ok(mut net) = net_arc.lock() {
            net.remove_diag(&diag_id);
        }

        let done = match res {
            Ok(_) => DiagDoneDto {
                cancelled: false,
                error: None,
            },
            Err(malvision_net::NetError::Cancelled) => DiagDoneDto {
                cancelled: true,
                error: None,
            },
            Err(err) => DiagDoneDto {
                cancelled: false,
                error: Some(err.to_string()),
            },
        };
        let _ = app.emit(&done_event, done);
    });

    Ok(())
}

#[tauri::command]
pub async fn net_diag_traceroute_start(
    diag_id: String,
    host: String,
    max_hops: u8,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let token = CancelToken::new();
    state
        .lock_net()?
        .register_diag(diag_id.clone(), token.clone());

    let net_arc = Arc::clone(&state.net);
    let hop_event = format!("net:trace:{diag_id}");
    let done_event = format!("net:trace-done:{diag_id}");

    tauri::async_runtime::spawn(async move {
        let res = run_traceroute(&host, max_hops, 1200, token.clone(), |hop| {
            let _ = app.emit(&hop_event, &hop);
        })
        .await;

        if let Ok(mut net) = net_arc.lock() {
            net.remove_diag(&diag_id);
        }

        let done = match res {
            Ok(_) => DiagDoneDto {
                cancelled: false,
                error: None,
            },
            Err(malvision_net::NetError::Cancelled) => DiagDoneDto {
                cancelled: true,
                error: None,
            },
            Err(err) => DiagDoneDto {
                cancelled: false,
                error: Some(err.to_string()),
            },
        };
        let _ = app.emit(&done_event, done);
    });

    Ok(())
}

#[tauri::command]
pub fn net_diag_cancel(diag_id: String, state: State<'_, AppState>) -> Result<bool, String> {
    Ok(state.lock_net()?.cancel_diag(&diag_id))
}

#[tauri::command]
pub async fn net_wol_wake_and_wait(
    connection_id: ConnectionId,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let (wol_config, probe_host, probe_port, conn_name) = {
        let mgr = state.lock_manager()?;
        let vault_id = mgr
            .find_connection_vault(connection_id)
            .map_err(|e| e.to_string())?;
        let conn = mgr
            .store(vault_id)
            .map_err(|e| e.to_string())?
            .get_connection(connection_id)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| format!("Connexion introuvable : {connection_id}"))?;
        let wol = conn.wol.clone().ok_or_else(|| {
            "Aucun paramètre Wake-on-LAN configuré sur cette connexion".to_string()
        })?;
        let (host, port) = extract_probe_target(&conn)
            .unwrap_or_else(|| (conn.host.clone(), conn.effective_port().unwrap_or(22)));
        (wol, host, port, conn.name)
    };

    let token = CancelToken::new();
    state.lock_net()?.register_wol(connection_id, token.clone());

    let net_arc = Arc::clone(&state.net);
    let progress_ev = format!("net:wol-progress:{connection_id}");
    let online_ev = format!("net:wol-online:{connection_id}");

    tauri::async_runtime::spawn(async move {
        let mut last_latency = None;
        let res = wake_and_wait(&wol_config, &probe_host, probe_port, 90, token, |tick| {
            last_latency = tick.latency_ms;
            let _ = app.emit(&progress_ev, &tick);
        })
        .await;

        if let Ok(mut net) = net_arc.lock() {
            net.remove_wol(connection_id);
        }

        match res {
            Ok(true) => {
                let probe_res = HostProbeResult {
                    connection_id,
                    state: ProbeState::Online,
                    latency_ms: last_latency,
                    checked_at: Utc::now(),
                    detail: Some("Réveillé via Wake-on-LAN".to_string()),
                };
                if let Ok(mut net) = net_arc.lock() {
                    net.upsert_results(std::slice::from_ref(&probe_res));
                }
                let _ = app.emit("net:probe-results", vec![probe_res]);
                let _ = app.emit(
                    &online_ev,
                    WolOnlineDto {
                        connection_id,
                        name: conn_name,
                        host: probe_host,
                        port: probe_port,
                        latency_ms: last_latency,
                    },
                );
            }
            Ok(false) => {
                let _ = app.emit(
                    &progress_ev,
                    malvision_net::WolWaitTick {
                        attempt: 0,
                        elapsed_secs: 90,
                        max_wait_secs: 90,
                        online: false,
                        latency_ms: None,
                        detail: Some("Délai de réveil dépassé (90 s)".to_string()),
                    },
                );
            }
            Err(malvision_net::NetError::Cancelled) => {
                let _ = app.emit(
                    &progress_ev,
                    malvision_net::WolWaitTick {
                        attempt: 0,
                        elapsed_secs: 0,
                        max_wait_secs: 90,
                        online: false,
                        latency_ms: None,
                        detail: Some("Suivi WoL annulé".to_string()),
                    },
                );
            }
            Err(err) => {
                let _ = app.emit(
                    &progress_ev,
                    malvision_net::WolWaitTick {
                        attempt: 0,
                        elapsed_secs: 0,
                        max_wait_secs: 90,
                        online: false,
                        latency_ms: None,
                        detail: Some(err.to_string()),
                    },
                );
            }
        }
    });

    Ok(())
}

#[tauri::command]
pub fn net_wol_cancel_wait(
    connection_id: ConnectionId,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    Ok(state.lock_net()?.cancel_wol(connection_id))
}
