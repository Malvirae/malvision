use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use chrono::Utc;
use malvision_core::{
    Credential, CredentialId, Snippet, SnippetId, Tag, TagId, WolConfig, send_magic_packet,
};
use malvision_crypto::SecretString;
use malvision_vault::SecretUpdate;
use tauri::State;

use crate::dto::{
    ClipboardCopyResultDto, WolResultDto, WorkspaceSnapshotDto, build_workspace_snapshot,
};
use crate::dto_requests::{
    ClipboardTargetRequest, CreateCredentialRequest, CreateSnippetRequest, UpdateCredentialRequest,
    UpdateSnippetRequest, UpsertTagRequest,
};
use crate::state::AppState;

#[tauri::command]
pub fn create_credential(
    req: CreateCredentialRequest,
    state: State<'_, AppState>,
) -> Result<WorkspaceSnapshotDto, String> {
    let mut mgr = state.lock_manager()?;
    let now = Utc::now();
    let secret = req.secret.filter(|s| !s.is_empty()).map(SecretString::new);
    let cred = Credential {
        id: CredentialId::new(),
        vault_id: req.vault_id,
        name: req.name,
        kind: req.kind,
        username: req.username,
        domain: req.domain.filter(|s| !s.is_empty()),
        has_secret: secret.is_some(),
        description: req.description,
        created_at: now,
        updated_at: now,
    };
    mgr.create_credential(req.vault_id, cred, secret.as_ref())
        .map_err(|e| e.to_string())?;
    build_workspace_snapshot(&mgr)
}

#[tauri::command]
pub fn update_credential(
    req: UpdateCredentialRequest,
    state: State<'_, AppState>,
) -> Result<WorkspaceSnapshotDto, String> {
    let mut mgr = state.lock_manager()?;
    let vault_id = mgr
        .find_credential_vault(req.id)
        .map_err(|e| e.to_string())?;
    let store = mgr.store_mut(vault_id).map_err(|e| e.to_string())?;
    let mut existing = store
        .get_credential(req.id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("identifiant introuvable: {}", req.id))?;
    existing.name = req.name;
    existing.kind = req.kind;
    existing.username = req.username;
    existing.domain = req.domain.filter(|s| !s.is_empty());
    existing.description = req.description;
    let patch: SecretUpdate = req.secret_patch.into();
    store
        .update_credential(existing, patch)
        .map_err(|e| e.to_string())?;
    build_workspace_snapshot(&mgr)
}

#[tauri::command]
pub fn delete_credential(
    id: CredentialId,
    state: State<'_, AppState>,
) -> Result<WorkspaceSnapshotDto, String> {
    let mut mgr = state.lock_manager()?;
    let vault_id = mgr.find_credential_vault(id).map_err(|e| e.to_string())?;
    mgr.store_mut(vault_id)
        .map_err(|e| e.to_string())?
        .delete_credential(id)
        .map_err(|e| e.to_string())?;
    build_workspace_snapshot(&mgr)
}

#[tauri::command]
pub fn upsert_tag(
    req: UpsertTagRequest,
    state: State<'_, AppState>,
) -> Result<WorkspaceSnapshotDto, String> {
    let mut mgr = state.lock_manager()?;
    let tag = Tag {
        id: req.id.unwrap_or_default(),
        vault_id: req.vault_id,
        name: req.name,
        color: req.color,
    };
    mgr.store_mut(req.vault_id)
        .map_err(|e| e.to_string())?
        .upsert_tag(tag)
        .map_err(|e| e.to_string())?;
    build_workspace_snapshot(&mgr)
}

#[tauri::command]
pub fn delete_tag(id: TagId, state: State<'_, AppState>) -> Result<WorkspaceSnapshotDto, String> {
    let mut mgr = state.lock_manager()?;
    let vault_id = mgr.find_tag_vault(id).map_err(|e| e.to_string())?;
    mgr.store_mut(vault_id)
        .map_err(|e| e.to_string())?
        .delete_tag(id)
        .map_err(|e| e.to_string())?;
    build_workspace_snapshot(&mgr)
}

#[tauri::command]
pub fn create_snippet(
    req: CreateSnippetRequest,
    state: State<'_, AppState>,
) -> Result<WorkspaceSnapshotDto, String> {
    let mut mgr = state.lock_manager()?;
    let now = Utc::now();
    let snippet = Snippet {
        id: SnippetId::new(),
        vault_id: req.vault_id,
        name: req.name,
        description: req.description,
        command: req.command,
        protocol_filter: req.protocol_filter,
        tags: req.tags,
        created_at: now,
        updated_at: now,
    };
    mgr.store_mut(req.vault_id)
        .map_err(|e| e.to_string())?
        .create_snippet(snippet)
        .map_err(|e| e.to_string())?;
    build_workspace_snapshot(&mgr)
}

#[tauri::command]
pub fn update_snippet(
    req: UpdateSnippetRequest,
    state: State<'_, AppState>,
) -> Result<WorkspaceSnapshotDto, String> {
    let mut mgr = state.lock_manager()?;
    let vault_id = mgr.find_snippet_vault(req.id).map_err(|e| e.to_string())?;
    let store = mgr.store_mut(vault_id).map_err(|e| e.to_string())?;
    let mut existing = store
        .get_snippet(req.id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("snippet introuvable: {}", req.id))?;
    existing.name = req.name;
    existing.description = req.description;
    existing.command = req.command;
    existing.protocol_filter = req.protocol_filter;
    existing.tags = req.tags;
    store.update_snippet(existing).map_err(|e| e.to_string())?;
    build_workspace_snapshot(&mgr)
}

#[tauri::command]
pub fn delete_snippet(
    id: SnippetId,
    state: State<'_, AppState>,
) -> Result<WorkspaceSnapshotDto, String> {
    let mut mgr = state.lock_manager()?;
    let vault_id = mgr.find_snippet_vault(id).map_err(|e| e.to_string())?;
    mgr.store_mut(vault_id)
        .map_err(|e| e.to_string())?
        .delete_snippet(id)
        .map_err(|e| e.to_string())?;
    build_workspace_snapshot(&mgr)
}

#[tauri::command]
pub async fn copy_secret_to_clipboard(
    req: ClipboardTargetRequest,
    state: State<'_, AppState>,
) -> Result<ClipboardCopyResultDto, String> {
    let (secret, clear_secs, gen_counter, last_copied) = {
        let mgr = state.lock_manager()?;
        let secret = match req {
            ClipboardTargetRequest::ConnectionSecret { connection_id } => mgr
                .resolve_effective_secret(connection_id)
                .map_err(|e| e.to_string())?
                .map(|eff| eff.secret),
            ClipboardTargetRequest::CredentialSecret { credential_id } => mgr
                .decrypt_credential_secret(credential_id)
                .map_err(|e| e.to_string())?
                .map(|(_, s)| s),
        }
        .ok_or_else(|| "aucun secret enregistré pour cet élément".to_string())?;

        let clear_secs = state.lock_settings()?.clipboard_clear_secs;
        (
            secret,
            clear_secs,
            state.clipboard_gen.clone(),
            state.last_copied_secret.clone(),
        )
    };

    copy_secret_with_clear(secret, clear_secs, gen_counter, last_copied).await?;

    Ok(ClipboardCopyResultDto {
        clear_after_secs: clear_secs,
    })
}

pub(crate) async fn copy_secret_with_clear(
    secret: malvision_crypto::SecretString,
    clear_secs: u64,
    gen_counter: Arc<AtomicU64>,
    last_copied: Arc<std::sync::Mutex<Option<SecretString>>>,
) -> Result<(), String> {
    let generation = gen_counter.fetch_add(1, Ordering::SeqCst).saturating_add(1);
    if let Ok(mut guard) = last_copied.lock() {
        *guard = Some(secret.clone());
    }
    let secret_clone = secret.clone();
    tokio::task::spawn_blocking(move || -> Result<(), String> {
        let mut clipboard = arboard::Clipboard::new().map_err(|e| e.to_string())?;
        clipboard
            .set_text(secret_clone.expose_secret())
            .map_err(|e| e.to_string())?;
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())??;

    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_secs(clear_secs)).await;
        if gen_counter.load(Ordering::SeqCst) != generation {
            return;
        }
        if let Ok(mut guard) = last_copied.lock() {
            *guard = None;
        }
        let _ = tokio::task::spawn_blocking(move || {
            if let Ok(mut clipboard) = arboard::Clipboard::new()
                && let Ok(current) = clipboard.get_text()
                && current == secret.expose_secret()
            {
                let _ = clipboard.clear();
            }
        })
        .await;
    });
    Ok(())
}

#[tauri::command]
pub async fn send_wake_on_lan(config: WolConfig) -> Result<WolResultDto, String> {
    let sent = tokio::task::spawn_blocking(move || send_magic_packet(&config))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;
    Ok(WolResultDto {
        targets: sent.into_iter().map(|addr| addr.to_string()).collect(),
    })
}
