use std::path::PathBuf;

use malvision_protocols::files::{
    TransferDirection, TransferProgressEvent, TransferStatus, collect_local_upload_plan,
    join_remote_path, normalize_remote_path,
};
use serde::Deserialize;
use tauri::{AppHandle, Emitter, State};
use tokio::sync::mpsc;
use uuid::Uuid;

use crate::state::AppState;

#[derive(Debug, Clone, Deserialize)]
pub struct RemoteDownloadEntryDto {
    pub path: String,
    pub is_dir: bool,
}

fn emit_progress(app: &AppHandle, session_id: Uuid, ev: TransferProgressEvent) {
    let _ = app.emit(&format!("files:progress:{session_id}"), ev);
}

#[tauri::command]
pub async fn files_upload(
    session_id: Uuid,
    local_paths: Vec<String>,
    remote_dir: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let backend = state.lock_files()?.get_backend(session_id)?;
    let items = collect_local_upload_plan(local_paths)
        .await
        .map_err(|e| e.to_string())?;
    let base_remote = normalize_remote_path(&remote_dir);

    for dir_item in items.iter().filter(|i| i.is_dir) {
        let target = join_remote_path(&base_remote, &dir_item.remote_rel_path);
        let _ = backend.mkdir(&target).await;
    }

    for file_item in items.into_iter().filter(|i| !i.is_dir) {
        let remote_target = join_remote_path(&base_remote, &file_item.remote_rel_path);
        let file_name = file_item
            .local_path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| file_item.remote_rel_path.clone());
        let transfer_id = Uuid::now_v7().to_string();

        emit_progress(
            &app,
            session_id,
            TransferProgressEvent {
                transfer_id: transfer_id.clone(),
                file_name: file_name.clone(),
                direction: TransferDirection::Upload,
                transferred_bytes: 0,
                total_bytes: Some(file_item.size),
                bytes_per_sec: 0,
                status: TransferStatus::Queued,
                error: None,
            },
        );

        let cancel = state
            .lock_files()?
            .register_transfer_cancel(session_id, transfer_id.clone());
        let (prog_tx, mut prog_rx) = mpsc::unbounded_channel();
        let prog_app = app.clone();
        let fwd = tauri::async_runtime::spawn(async move {
            while let Some(ev) = prog_rx.recv().await {
                emit_progress(&prog_app, session_id, ev);
            }
        });

        let res = backend
            .upload_file(
                transfer_id.clone(),
                &file_item.local_path,
                &remote_target,
                prog_tx,
                cancel,
            )
            .await;

        state
            .lock_files()?
            .finish_transfer_cancel(session_id, &transfer_id);
        let _ = fwd.await;

        match res {
            Ok(bytes) => {
                emit_progress(
                    &app,
                    session_id,
                    TransferProgressEvent {
                        transfer_id,
                        file_name,
                        direction: TransferDirection::Upload,
                        transferred_bytes: bytes,
                        total_bytes: Some(file_item.size),
                        bytes_per_sec: 0,
                        status: TransferStatus::Completed,
                        error: None,
                    },
                );
            }
            Err(err) => {
                let cancelled = matches!(err, malvision_protocols::ProtocolError::Cancelled);
                emit_progress(
                    &app,
                    session_id,
                    TransferProgressEvent {
                        transfer_id,
                        file_name,
                        direction: TransferDirection::Upload,
                        transferred_bytes: 0,
                        total_bytes: Some(file_item.size),
                        bytes_per_sec: 0,
                        status: if cancelled {
                            TransferStatus::Cancelled
                        } else {
                            TransferStatus::Failed
                        },
                        error: if cancelled {
                            None
                        } else {
                            Some(err.to_string())
                        },
                    },
                );
                if !cancelled {
                    return Err(err.to_string());
                }
            }
        }
    }

    Ok(())
}

#[tauri::command]
pub async fn files_download(
    session_id: Uuid,
    remote_entries: Vec<RemoteDownloadEntryDto>,
    local_dir: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let backend = state.lock_files()?.get_backend(session_id)?;
    let base_local = PathBuf::from(&local_dir);
    let mut file_jobs: Vec<(String, PathBuf, Option<u64>)> = Vec::new();
    let mut dir_stack: Vec<(String, PathBuf)> = Vec::new();

    for entry in remote_entries {
        let norm = normalize_remote_path(&entry.path);
        let name = norm
            .rsplit('/')
            .next()
            .filter(|s| !s.is_empty())
            .unwrap_or("fichier");
        let dst = base_local.join(name);
        if entry.is_dir {
            tokio::fs::create_dir_all(&dst)
                .await
                .map_err(|e| e.to_string())?;
            dir_stack.push((norm, dst));
        } else {
            file_jobs.push((norm, dst, None));
        }
    }

    while let Some((remote_dir, local_parent)) = dir_stack.pop() {
        let children = backend
            .list_dir(&remote_dir)
            .await
            .map_err(|e| e.to_string())?;
        for child in children {
            let child_local = local_parent.join(&child.name);
            if child.is_dir && !child.is_symlink {
                tokio::fs::create_dir_all(&child_local)
                    .await
                    .map_err(|e| e.to_string())?;
                dir_stack.push((child.path, child_local));
            } else {
                file_jobs.push((child.path, child_local, Some(child.size)));
            }
        }
    }

    for (remote_path, local_path, known_size) in file_jobs {
        if let Some(parent) = local_path.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|e| e.to_string())?;
        }
        let file_name = local_path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| remote_path.clone());
        let transfer_id = Uuid::now_v7().to_string();

        emit_progress(
            &app,
            session_id,
            TransferProgressEvent {
                transfer_id: transfer_id.clone(),
                file_name: file_name.clone(),
                direction: TransferDirection::Download,
                transferred_bytes: 0,
                total_bytes: known_size,
                bytes_per_sec: 0,
                status: TransferStatus::Queued,
                error: None,
            },
        );

        let cancel = state
            .lock_files()?
            .register_transfer_cancel(session_id, transfer_id.clone());
        let (prog_tx, mut prog_rx) = mpsc::unbounded_channel();
        let prog_app = app.clone();
        let fwd = tauri::async_runtime::spawn(async move {
            while let Some(ev) = prog_rx.recv().await {
                emit_progress(&prog_app, session_id, ev);
            }
        });

        let res = backend
            .download_file(
                transfer_id.clone(),
                &remote_path,
                &local_path,
                prog_tx,
                cancel,
            )
            .await;

        state
            .lock_files()?
            .finish_transfer_cancel(session_id, &transfer_id);
        let _ = fwd.await;

        match res {
            Ok(bytes) => {
                emit_progress(
                    &app,
                    session_id,
                    TransferProgressEvent {
                        transfer_id,
                        file_name,
                        direction: TransferDirection::Download,
                        transferred_bytes: bytes,
                        total_bytes: known_size.or(Some(bytes)),
                        bytes_per_sec: 0,
                        status: TransferStatus::Completed,
                        error: None,
                    },
                );
            }
            Err(err) => {
                let cancelled = matches!(err, malvision_protocols::ProtocolError::Cancelled);
                emit_progress(
                    &app,
                    session_id,
                    TransferProgressEvent {
                        transfer_id,
                        file_name,
                        direction: TransferDirection::Download,
                        transferred_bytes: 0,
                        total_bytes: known_size,
                        bytes_per_sec: 0,
                        status: if cancelled {
                            TransferStatus::Cancelled
                        } else {
                            TransferStatus::Failed
                        },
                        error: if cancelled {
                            None
                        } else {
                            Some(err.to_string())
                        },
                    },
                );
                if !cancelled {
                    return Err(err.to_string());
                }
            }
        }
    }

    Ok(())
}

#[tauri::command]
pub fn files_cancel_transfer(
    session_id: Uuid,
    transfer_id: String,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    Ok(state
        .lock_files()?
        .cancel_transfer(session_id, &transfer_id))
}
