use std::sync::{Arc, Mutex};
use std::time::Duration;

use malvision_core::{Protocol, ProtocolConfig};
use malvision_crypto::SecretString;
use malvision_protocols::ProtocolError;
use malvision_protocols::files::types::FileAuth;
use malvision_protocols::files::{
    FileConnectRequest, FileEntry, FileLogEntry, FileTransferProtocol, FtpBackend,
    RemoteFileBackend, SftpBackend, list_local_dir, list_local_drives, local_delete, local_mkdir,
    local_rename,
};
use malvision_protocols::ssh::SshAuth;
use malvision_protocols::ssh::SshEvent;
use malvision_protocols::ssh::handler::PendingHostKeySlot;
use tauri::{AppHandle, Emitter, State};
use tokio::sync::{Mutex as AsyncMutex, mpsc, watch};
use uuid::Uuid;

use crate::commands::cred_resolver::{resolve_session_connection, update_session_status};
use crate::file_manager::{FileConnectResultDto, FileSessionSnapshotDto, FileStatusEventDto};
use crate::sessions::SessionStatus;
use crate::state::AppState;

fn emit_file_status(app: &AppHandle, session_id: Uuid, dto: FileStatusEventDto) {
    let _ = app.emit(&format!("files:status:{session_id}"), dto);
}

fn build_file_request(
    session_id: Uuid,
    passphrase_override: Option<String>,
    password_override: Option<String>,
    state: &AppState,
) -> Result<FileConnectRequest, String> {
    let (resolved, _) = resolve_session_connection(session_id, "", state)?;
    let conn = resolved.connection;
    let proto = match conn.protocol {
        Protocol::Sftp => FileTransferProtocol::Sftp,
        Protocol::Ftps => FileTransferProtocol::Ftps,
        Protocol::Ftp => FileTransferProtocol::Ftp,
        _ => return Err("Cette session n'est pas de type transfert de fichiers".to_string()),
    };

    let ft_cfg = match conn.protocol_config.clone() {
        ProtocolConfig::FileTransfer(cfg) => cfg,
        _ => Default::default(),
    };

    let username = if resolved.username.trim().is_empty() {
        if proto == FileTransferProtocol::Sftp {
            "root".to_string()
        } else {
            "anonymous".to_string()
        }
    } else {
        resolved.username
    };

    let password = password_override
        .filter(|s| !s.is_empty())
        .map(SecretString::new)
        .or(resolved.password);

    let auth = match proto {
        FileTransferProtocol::Sftp => FileAuth::Ssh(SshAuth::Auto {
            password,
            key_pem: resolved.key_pem,
            key_path: None,
            passphrase: passphrase_override
                .filter(|s| !s.is_empty())
                .map(SecretString::new),
        }),
        FileTransferProtocol::Ftps | FileTransferProtocol::Ftp => FileAuth::Password(password),
    };

    Ok(FileConnectRequest {
        protocol: proto,
        host: conn.host.clone(),
        port: conn
            .effective_port()
            .unwrap_or_else(|| conn.protocol.default_port().unwrap_or(21)),
        username,
        auth,
        initial_remote_path: ft_cfg.initial_remote_path,
        passive_mode: ft_cfg.passive_mode,
        accept_invalid_certs: ft_cfg.accept_invalid_certs,
        timeout_secs: u64::from(ft_cfg.timeout_secs.max(5)),
        jump_host: None,
        known_hosts_path: Some(state.data_dir.join("known_hosts.json")),
    })
}

struct ConnectingGuard {
    files: Arc<Mutex<crate::file_manager::FileSessionManager>>,
    session_id: Uuid,
}

impl Drop for ConnectingGuard {
    fn drop(&mut self) {
        if let Ok(mut files) = self.files.lock() {
            files.clear_connecting(self.session_id);
        }
    }
}

#[tauri::command]
pub async fn files_connect(
    session_id: Uuid,
    passphrase_override: Option<String>,
    password_override: Option<String>,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<FileConnectResultDto, String> {
    if passphrase_override.is_none()
        && password_override.is_none()
        && let Some(snap) = state.lock_files()?.snapshot(session_id)
        && snap.connected
    {
        return Ok(FileConnectResultDto {
            initial_remote_path: snap.initial_remote_path,
            initial_local_path: snap.initial_local_path,
            is_encrypted: snap.is_encrypted,
            protocol: snap.protocol,
        });
    }

    let req = build_file_request(session_id, passphrase_override, password_override, &state)?;
    let endpoint = format!("{}:{}", req.host, req.port);
    let (cancel_tx, cancel_rx) = watch::channel(false);

    let prev_backend = {
        let mut files = state.lock_files()?;
        files
            .try_begin_connecting(session_id, req.protocol, cancel_tx)
            .map_err(|()| "Connexion déjà en cours pour cette session".to_string())?
    };
    let _connecting_guard = ConnectingGuard {
        files: Arc::clone(&state.files),
        session_id,
    };

    if let Some(prev) = prev_backend {
        let _ = tokio::time::timeout(Duration::from_secs(2), prev.disconnect()).await;
        drop(prev);
    }

    let detail = Some(format!("Connexion à {endpoint}…"));
    update_session_status(&app, session_id, SessionStatus::Connecting, detail.clone());
    emit_file_status(
        &app,
        session_id,
        FileStatusEventDto {
            status: SessionStatus::Connecting,
            detail,
            needs_passphrase: false,
            needs_password: false,
        },
    );

    let (log_tx, mut log_rx) = mpsc::unbounded_channel::<FileLogEntry>();
    let log_app = app.clone();
    let log_files = Arc::clone(&state.files);
    tauri::async_runtime::spawn(async move {
        while let Some(entry) = log_rx.recv().await {
            if let Ok(mut f) = log_files.lock() {
                f.push_log(session_id, entry.clone());
            }
            let _ = log_app.emit(&format!("files:log:{session_id}"), entry);
        }
    });

    let connect_res: Result<Arc<dyn RemoteFileBackend>, ProtocolError> = match req.protocol {
        FileTransferProtocol::Sftp => {
            let (ssh_tx, mut ssh_rx) = mpsc::unbounded_channel::<SshEvent>();
            let pending_slot: PendingHostKeySlot = Arc::new(AsyncMutex::new(None));
            let hk_slot = Arc::clone(&pending_slot);
            let hk_files = Arc::clone(&state.files);
            let hk_app = app.clone();
            tauri::async_runtime::spawn(async move {
                while let Some(ev) = ssh_rx.recv().await {
                    if let SshEvent::HostKeyPrompt(info) = ev {
                        if let Ok(mut f) = hk_files.lock() {
                            f.set_pending_host_key(session_id, info.clone(), Arc::clone(&hk_slot));
                        }
                        let _ = hk_app.emit(&format!("files:hostkey:{session_id}"), info);
                    }
                }
            });
            SftpBackend::connect(&req, ssh_tx, pending_slot, cancel_rx, log_tx.clone())
                .await
                .map(|b| Arc::new(b) as Arc<dyn RemoteFileBackend>)
        }
        FileTransferProtocol::Ftps | FileTransferProtocol::Ftp => {
            FtpBackend::connect(&req, log_tx.clone())
                .await
                .map(|b| Arc::new(b) as Arc<dyn RemoteFileBackend>)
        }
    };

    match connect_res {
        Ok(backend) => {
            let initial_remote_path = backend.pwd().await.unwrap_or_else(|_| "/".to_string());
            let is_encrypted = backend.is_encrypted();
            let result = {
                let mut files = state.lock_files()?;
                files
                    .set_connected(session_id, backend, initial_remote_path, is_encrypted)
                    .ok_or_else(|| "Session fermée pendant la connexion".to_string())?
            };
            let ok_detail = Some(format!("Connecté · {endpoint}"));
            update_session_status(
                &app,
                session_id,
                SessionStatus::Connected,
                ok_detail.clone(),
            );
            emit_file_status(
                &app,
                session_id,
                FileStatusEventDto {
                    status: SessionStatus::Connected,
                    detail: ok_detail,
                    needs_passphrase: false,
                    needs_password: false,
                },
            );
            Ok(result)
        }
        Err(err) => {
            let msg = err.to_string();
            let lower = msg.to_lowercase();
            let needs_passphrase = req.protocol == FileTransferProtocol::Sftp
                && (lower.contains("passphrase") || lower.contains("chiffrée"));
            let needs_password = !needs_passphrase && matches!(err, ProtocolError::AuthFailed(_));
            let err_entry = FileLogEntry::error(&msg);
            if let Ok(mut files) = state.lock_files() {
                files.set_failed(session_id, msg.clone(), needs_passphrase, needs_password);
                files.push_log(session_id, err_entry.clone());
            }
            let _ = app.emit(&format!("files:log:{session_id}"), err_entry);
            update_session_status(&app, session_id, SessionStatus::Error, Some(msg.clone()));
            emit_file_status(
                &app,
                session_id,
                FileStatusEventDto {
                    status: SessionStatus::Error,
                    detail: Some(msg.clone()),
                    needs_passphrase,
                    needs_password,
                },
            );
            Err(msg)
        }
    }
}

#[tauri::command]
pub fn files_get_snapshot(
    session_id: Uuid,
    state: State<'_, AppState>,
) -> Result<Option<FileSessionSnapshotDto>, String> {
    Ok(state.lock_files()?.snapshot(session_id))
}

#[tauri::command]
pub async fn files_respond_host_key(
    session_id: Uuid,
    accept: bool,
    remember: bool,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    let slot = state.lock_files()?.take_host_key_slot(session_id);
    let Some(slot) = slot else {
        return Ok(false);
    };
    if let Some(tx) = slot.lock().await.take() {
        return Ok(tx.send((accept, remember)).is_ok());
    }
    Ok(false)
}

#[tauri::command]
pub fn files_disconnect(
    session_id: Uuid,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    state.disconnect_file_session(session_id);
    update_session_status(
        &app,
        session_id,
        SessionStatus::Disconnected,
        Some("Déconnecté".to_string()),
    );
    Ok(())
}

#[tauri::command]
pub fn files_get_logs(
    session_id: Uuid,
    state: State<'_, AppState>,
) -> Result<Vec<FileLogEntry>, String> {
    Ok(state.lock_files()?.get_logs(session_id))
}

#[tauri::command]
pub async fn files_list_local_drives() -> Result<Vec<String>, String> {
    list_local_drives().await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn files_list_local(path: String) -> Result<Vec<FileEntry>, String> {
    list_local_dir(path).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn files_local_mkdir(parent: String, name: String) -> Result<(), String> {
    local_mkdir(parent, name)
        .await
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn files_local_rename(from: String, new_name: String) -> Result<(), String> {
    local_rename(from, new_name)
        .await
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn files_local_delete(paths: Vec<String>) -> Result<(), String> {
    local_delete(paths).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn files_list_remote(
    session_id: Uuid,
    path: String,
    state: State<'_, AppState>,
) -> Result<Vec<FileEntry>, String> {
    let backend = state.lock_files()?.get_backend(session_id)?;
    backend.list_dir(&path).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn files_remote_mkdir(
    session_id: Uuid,
    path: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let backend = state.lock_files()?.get_backend(session_id)?;
    backend.mkdir(&path).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn files_remote_rename(
    session_id: Uuid,
    from: String,
    to: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let backend = state.lock_files()?.get_backend(session_id)?;
    backend.rename(&from, &to).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn files_remote_delete(
    session_id: Uuid,
    path: String,
    is_dir: bool,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let backend = state.lock_files()?.get_backend(session_id)?;
    if is_dir {
        backend
            .delete_dir_recursive(&path)
            .await
            .map_err(|e| e.to_string())
    } else {
        backend.delete_file(&path).await.map_err(|e| e.to_string())
    }
}
