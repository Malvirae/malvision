use std::path::PathBuf;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use malvision_core::{CredentialKind, OverrideTarget, Protocol, ProtocolConfig};
use malvision_crypto::SecretString;
use malvision_protocols::ssh::{
    SshAuth, SshConnectRequest, SshEvent, TunnelStatusInfo, parse_jump_host, spawn_ssh_session,
};
use tauri::{AppHandle, Emitter, Manager, State};
use uuid::Uuid;

use crate::sessions::SessionStatus;
use crate::ssh_manager::{SshSessionSnapshotDto, SshStatusEventDto};
use crate::state::AppState;

fn emit_sessions_changed(app: &AppHandle) {
    let state = app.state::<AppState>();
    let list = state.lock_sessions().ok().map(|reg| reg.list_sessions());
    if let Some(sessions) = list {
        let _ = app.emit("sessions:changed", sessions);
    }
}

fn update_session_status(
    app: &AppHandle,
    session_id: Uuid,
    status: SessionStatus,
    detail: Option<String>,
) {
    let state = app.state::<AppState>();
    if let Ok(mut reg) = state.lock_sessions() {
        let _ = reg.update_status(session_id, status, detail);
    }
    emit_sessions_changed(app);
}

fn build_ssh_request(
    session_id: Uuid,
    cols: u16,
    rows: u16,
    passphrase_override: Option<String>,
    state: &AppState,
) -> Result<SshConnectRequest, String> {
    let conn_id = {
        let reg = state.lock_sessions()?;
        reg.get(session_id)
            .map(|s| s.connection_id)
            .ok_or_else(|| "Session introuvable".to_string())?
    };

    let mgr = state.lock_manager()?;
    let vault_id = mgr
        .find_connection_vault(conn_id)
        .map_err(|e| e.to_string())?;
    let conn = mgr
        .store(vault_id)
        .map_err(|e| e.to_string())?
        .get_connection(conn_id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "Connexion introuvable".to_string())?;

    if conn.protocol != Protocol::Ssh {
        return Err("Cette session n'est pas de type SSH".to_string());
    }

    let ProtocolConfig::Ssh(ssh_cfg) = conn.protocol_config.clone() else {
        return Err("Configuration SSH invalide".to_string());
    };

    let override_cred_id = mgr
        .store(mgr.personal_vault_id())
        .ok()
        .and_then(|p| {
            p.get_personal_override(OverrideTarget::Connection(conn_id))
                .ok()
        })
        .flatten()
        .and_then(|ov| ov.override_credential_id);

    let linked_cred = override_cred_id.or(conn.credential_id).and_then(|cid| {
        let v_id = mgr.find_credential_vault(cid).ok()?;
        mgr.store(v_id).ok()?.get_credential(cid).ok().flatten()
    });

    let effective_secret = mgr
        .resolve_effective_secret(conn_id)
        .map_err(|e| e.to_string())?;

    let mut password: Option<SecretString> = None;
    let mut key_pem: Option<SecretString> = None;

    if let Some(eff) = effective_secret {
        let is_ssh_key_cred = match eff.source {
            malvision_vault::SecretSource::PersonalOverride(cid)
            | malvision_vault::SecretSource::ConnectionCredential(cid) => mgr
                .store(eff.source_vault_id)
                .ok()
                .and_then(|s| s.get_credential(cid).ok().flatten())
                .is_some_and(|c| c.kind == CredentialKind::SshKey),
            malvision_vault::SecretSource::ConnectionInline(_) => false,
        };
        if is_ssh_key_cred {
            key_pem = Some(eff.secret);
        } else {
            password = Some(eff.secret);
        }
    }

    if let Some(pk_cred_id) = ssh_cfg.private_key_credential_id
        && let Ok(Some((_, secret))) = mgr.decrypt_credential_secret(pk_cred_id)
    {
        key_pem = Some(secret);
    }

    let key_path = ssh_cfg
        .private_key_path
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from);

    let username = conn
        .username
        .clone()
        .filter(|u| !u.trim().is_empty())
        .or_else(|| {
            linked_cred
                .as_ref()
                .map(|c| c.username.trim().to_string())
                .filter(|u| !u.is_empty())
        })
        .unwrap_or_else(|| "root".to_string());

    let passphrase = passphrase_override
        .filter(|p| !p.is_empty())
        .map(SecretString::new);

    let auth = SshAuth::Auto {
        password,
        key_pem,
        key_path,
        passphrase,
    };

    let jump_host = match ssh_cfg
        .jump_host
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(spec) => {
            Some(parse_jump_host(spec, &username, auth.clone()).map_err(|e| e.to_string())?)
        }
        None => None,
    };

    Ok(SshConnectRequest {
        host: conn.host.clone(),
        port: conn.effective_port().unwrap_or(22),
        username,
        auth,
        jump_host,
        port_forwards: ssh_cfg.port_forwards,
        startup_command: ssh_cfg.startup_command,
        cols: cols.max(20),
        rows: rows.max(5),
        known_hosts_path: Some(state.data_dir.join("known_hosts.json")),
        connect_timeout_secs: 15,
    })
}

#[tauri::command]
pub async fn ssh_connect(
    session_id: Uuid,
    cols: u16,
    rows: u16,
    passphrase_override: Option<String>,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<SshSessionSnapshotDto, String> {
    if passphrase_override.is_none() {
        let existing_live = {
            let ssh = state.lock_ssh()?;
            if ssh.has_live_session(session_id) {
                ssh.snapshot(session_id)
            } else {
                None
            }
        };
        if let Some(snapshot) = existing_live {
            return Ok(snapshot);
        }
    }

    let req = build_ssh_request(session_id, cols, rows, passphrase_override, &state)?;
    let endpoint = format!("{}:{}", req.host, req.port);
    let (handle, mut events) = spawn_ssh_session(req);

    {
        let mut ssh = state.lock_ssh()?;
        ssh.register(session_id, handle);
    }
    update_session_status(
        &app,
        session_id,
        SessionStatus::Connecting,
        Some(format!("Connexion à {endpoint}…")),
    );

    let data_event = format!("ssh:data:{session_id}");
    let hostkey_event = format!("ssh:hostkey:{session_id}");
    let tunnels_event = format!("ssh:tunnels:{session_id}");
    let status_event = format!("ssh:status:{session_id}");

    let app_pump = app.clone();
    tauri::async_runtime::spawn(async move {
        while let Some(ev) = events.recv().await {
            let state_ref = app_pump.state::<AppState>();
            match ev {
                SshEvent::Connected => {
                    if let Ok(mut ssh) = state_ref.lock_ssh() {
                        ssh.set_status(session_id, SessionStatus::Connected, None, false);
                    }
                    update_session_status(
                        &app_pump,
                        session_id,
                        SessionStatus::Connected,
                        Some(format!("Connecté ({endpoint})")),
                    );
                    let _ = app_pump.emit(
                        &status_event,
                        SshStatusEventDto {
                            status: SessionStatus::Connected,
                            detail: Some(format!("Connecté ({endpoint})")),
                            needs_passphrase: false,
                        },
                    );
                }
                SshEvent::Data(bytes) => {
                    if let Ok(mut ssh) = state_ref.lock_ssh() {
                        ssh.push_output(session_id, &bytes);
                    }
                    let payload = STANDARD.encode(&bytes);
                    let _ = app_pump.emit(&data_event, payload);
                }
                SshEvent::HostKeyPrompt(prompt) => {
                    if let Ok(mut ssh) = state_ref.lock_ssh() {
                        ssh.set_pending_host_key(session_id, Some(prompt.clone()));
                    }
                    let _ = app_pump.emit(&hostkey_event, prompt);
                }
                SshEvent::TunnelStatus(tun) => {
                    let list = state_ref
                        .lock_ssh()
                        .map(|mut ssh| ssh.upsert_tunnel(session_id, tun))
                        .unwrap_or_default();
                    let _ = app_pump.emit(&tunnels_event, list);
                }
                SshEvent::Error(msg) => {
                    let needs_pp = msg.to_lowercase().contains("phrase secrète");
                    if let Ok(mut ssh) = state_ref.lock_ssh() {
                        ssh.set_status(
                            session_id,
                            SessionStatus::Error,
                            Some(msg.clone()),
                            needs_pp,
                        );
                    }
                    update_session_status(
                        &app_pump,
                        session_id,
                        SessionStatus::Error,
                        Some(msg.clone()),
                    );
                    let _ = app_pump.emit(
                        &status_event,
                        SshStatusEventDto {
                            status: SessionStatus::Error,
                            detail: Some(msg),
                            needs_passphrase: needs_pp,
                        },
                    );
                }
                SshEvent::Disconnected(reason) => {
                    let (final_status, needs_pp) = state_ref
                        .lock_ssh()
                        .ok()
                        .and_then(|ssh| ssh.snapshot(session_id))
                        .map(|s| {
                            let st = if s.status == SessionStatus::Error {
                                SessionStatus::Error
                            } else {
                                SessionStatus::Disconnected
                            };
                            (st, s.needs_passphrase)
                        })
                        .unwrap_or((SessionStatus::Disconnected, false));

                    if let Ok(mut ssh) = state_ref.lock_ssh() {
                        ssh.set_status(session_id, final_status, Some(reason.clone()), needs_pp);
                    }
                    update_session_status(
                        &app_pump,
                        session_id,
                        final_status,
                        Some(reason.clone()),
                    );
                    let _ = app_pump.emit(
                        &status_event,
                        SshStatusEventDto {
                            status: final_status,
                            detail: Some(reason),
                            needs_passphrase: needs_pp,
                        },
                    );
                    break;
                }
            }
        }
    });

    let snap = {
        let ssh = state.lock_ssh()?;
        ssh.snapshot(session_id)
    }
    .ok_or_else(|| "Impossible d'initialiser la session SSH".to_string())?;
    Ok(snap)
}

#[tauri::command]
pub fn ssh_send_input(
    session_id: Uuid,
    data_base64: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let bytes = STANDARD
        .decode(data_base64)
        .map_err(|e| format!("Encodage base64 invalide : {e}"))?;
    let ssh = state.lock_ssh()?;
    ssh.send_input(session_id, bytes)
}

#[tauri::command]
pub fn ssh_resize(
    session_id: Uuid,
    cols: u16,
    rows: u16,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let ssh = state.lock_ssh()?;
    ssh.resize(session_id, cols, rows)
}

#[tauri::command]
pub fn ssh_respond_host_key(
    session_id: Uuid,
    accept: bool,
    remember: bool,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let mut ssh = state.lock_ssh()?;
    ssh.respond_host_key(session_id, accept, remember)
}

#[tauri::command]
pub fn ssh_disconnect(
    session_id: Uuid,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    state.disconnect_ssh_session(session_id);
    update_session_status(
        &app,
        session_id,
        SessionStatus::Disconnected,
        Some("Déconnecté".into()),
    );
    Ok(())
}

#[tauri::command]
pub fn ssh_get_tunnels(
    session_id: Uuid,
    state: State<'_, AppState>,
) -> Result<Vec<TunnelStatusInfo>, String> {
    let ssh = state.lock_ssh()?;
    Ok(ssh.tunnels(session_id))
}
