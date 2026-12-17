use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, SystemTime};

use malvision_protocols::files::normalize_remote_path;
use tauri::{AppHandle, Emitter, State};
use tokio::sync::mpsc;
use uuid::Uuid;

use crate::file_manager::ExternalEditUploadedDto;
use crate::state::AppState;

const MAX_INLINE_TEXT_BYTES: usize = 5 * 1024 * 1024;
const MAX_EXTERNAL_EDIT_BYTES: usize = 32 * 1024 * 1024;

#[tauri::command]
pub async fn files_read_remote_text(
    session_id: Uuid,
    remote_path: String,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let backend = state.lock_files()?.get_backend(session_id)?;
    backend
        .read_text_file(&remote_path, MAX_INLINE_TEXT_BYTES)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn files_write_remote_text(
    session_id: Uuid,
    remote_path: String,
    content: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let backend = state.lock_files()?.get_backend(session_id)?;
    backend
        .write_text_file(&remote_path, &content)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn files_open_external_editor(
    session_id: Uuid,
    remote_path: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let norm = normalize_remote_path(&remote_path);
    let backend = state.lock_files()?.get_backend(session_id)?;

    if let Some(parent_end) = norm.rfind('/') {
        let parent_dir = if parent_end == 0 {
            "/"
        } else {
            &norm[..parent_end]
        };
        if let Ok(entries) = backend.list_dir(parent_dir).await
            && let Some(found) = entries.iter().find(|e| e.path == norm)
            && found.size as usize > MAX_EXTERNAL_EDIT_BYTES
        {
            return Err(format!(
                "Fichier trop volumineux pour l'édition externe ({} > 32 Mo)",
                found.size
            ));
        }
    }

    let (temp_dir, watch_cancel) = state.lock_files()?.prepare_temp_edit_dir(session_id)?;
    let raw_name = norm.rsplit('/').next().unwrap_or("fichier.txt");
    let safe_name: String = raw_name
        .chars()
        .map(|c| {
            if matches!(c, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|') {
                '_'
            } else {
                c
            }
        })
        .collect();
    let unique_prefix = Uuid::now_v7().simple().to_string();
    let local_temp = temp_dir.join(format!("{}_{}", &unique_prefix[..8], safe_name));

    let (dummy_tx, _dummy_rx) = mpsc::unbounded_channel();
    let dl_cancel = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let downloaded_bytes = backend
        .download_file(
            Uuid::now_v7().to_string(),
            &norm,
            &local_temp,
            dummy_tx,
            dl_cancel,
        )
        .await
        .map_err(|e| e.to_string())?;

    if downloaded_bytes as usize > MAX_EXTERNAL_EDIT_BYTES {
        let _ = std::fs::remove_file(&local_temp);
        return Err("Fichier supérieur à 32 Mo : ouverture externe annulée".to_string());
    }

    open_with_os_default(&local_temp)?;

    let initial_mtime = std::fs::metadata(&local_temp)
        .and_then(|m| m.modified())
        .unwrap_or(SystemTime::UNIX_EPOCH);
    let file_name = raw_name.to_string();
    let watch_remote = norm;
    let watch_path = local_temp.clone();

    tauri::async_runtime::spawn(async move {
        let mut last_uploaded_mtime = initial_mtime;
        while !watch_cancel.load(Ordering::Relaxed) {
            tokio::time::sleep(Duration::from_millis(250)).await;
            if watch_cancel.load(Ordering::Relaxed) {
                break;
            }
            let Ok(meta) = std::fs::metadata(&watch_path) else {
                continue;
            };
            let Ok(cur_mtime) = meta.modified() else {
                continue;
            };
            if cur_mtime <= last_uploaded_mtime {
                continue;
            }
            // Debounce 400 ms pour laisser l'éditeur finir son écriture/remplacement.
            tokio::time::sleep(Duration::from_millis(400)).await;
            let settled_mtime = std::fs::metadata(&watch_path)
                .and_then(|m| m.modified())
                .unwrap_or(cur_mtime);
            if settled_mtime > cur_mtime {
                continue;
            }
            let (tx, _rx) = mpsc::unbounded_channel();
            let up_cancel = Arc::new(std::sync::atomic::AtomicBool::new(false));
            if backend
                .upload_file(
                    Uuid::now_v7().to_string(),
                    &watch_path,
                    &watch_remote,
                    tx,
                    up_cancel,
                )
                .await
                .is_ok()
            {
                last_uploaded_mtime = settled_mtime;
                let _ = app.emit(
                    &format!("files:external-edit-uploaded:{session_id}"),
                    ExternalEditUploadedDto {
                        remote_path: watch_remote.clone(),
                        file_name: file_name.clone(),
                    },
                );
            }
        }
    });

    Ok(local_temp.to_string_lossy().to_string())
}

fn open_with_os_default(path: &Path) -> Result<(), String> {
    #[cfg(windows)]
    {
        std::process::Command::new("explorer.exe")
            .arg(path)
            .spawn()
            .map_err(|e| format!("Impossible d'ouvrir le fichier avec Windows : {e}"))?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        std::process::Command::new("xdg-open")
            .arg(path)
            .spawn()
            .map_err(|e| format!("Impossible d'ouvrir le fichier : {e}"))?;
        Ok(())
    }
}
