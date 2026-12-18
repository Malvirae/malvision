use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use malvision_protocols::files::{
    FileLogEntry, FileTransferProtocol, RemoteFileBackend, default_local_dir,
};
use malvision_protocols::ssh::HostKeyPromptInfo;
use malvision_protocols::ssh::handler::PendingHostKeySlot;
use serde::Serialize;
use tokio::sync::watch;
use uuid::Uuid;

use crate::sessions::SessionStatus;

const MAX_LOG_ENTRIES: usize = 500;

#[derive(Debug, Clone, Serialize)]
pub struct FileConnectResultDto {
    pub initial_remote_path: String,
    pub initial_local_path: String,
    pub is_encrypted: bool,
    pub protocol: FileTransferProtocol,
}

#[derive(Debug, Clone, Serialize)]
pub struct FileStatusEventDto {
    pub status: SessionStatus,
    pub detail: Option<String>,
    pub needs_passphrase: bool,
    pub needs_password: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ExternalEditUploadedDto {
    pub remote_path: String,
    pub file_name: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct FileSessionSnapshotDto {
    pub connected: bool,
    pub status: SessionStatus,
    pub last_error: Option<String>,
    pub needs_passphrase: bool,
    pub needs_password: bool,
    pub is_encrypted: bool,
    pub protocol: FileTransferProtocol,
    pub initial_remote_path: String,
    pub initial_local_path: String,
    pub pending_host_key: Option<HostKeyPromptInfo>,
    pub logs: Vec<FileLogEntry>,
}

struct ActiveFileEntry {
    backend: Option<Arc<dyn RemoteFileBackend>>,
    status: SessionStatus,
    last_error: Option<String>,
    needs_passphrase: bool,
    needs_password: bool,
    is_encrypted: bool,
    protocol: FileTransferProtocol,
    initial_remote_path: String,
    initial_local_path: String,
    pending_host_key: Option<(HostKeyPromptInfo, PendingHostKeySlot)>,
    cancel_tx: Option<watch::Sender<bool>>,
    logs: VecDeque<FileLogEntry>,
    transfer_cancels: HashMap<String, Arc<AtomicBool>>,
    watcher_cancels: Vec<Arc<AtomicBool>>,
    temp_edit_dir: PathBuf,
}

impl ActiveFileEntry {
    fn new(session_id: Uuid, protocol: FileTransferProtocol) -> Self {
        Self {
            backend: None,
            status: SessionStatus::Connecting,
            last_error: None,
            needs_passphrase: false,
            needs_password: false,
            is_encrypted: protocol != FileTransferProtocol::Ftp,
            protocol,
            initial_remote_path: "/".to_string(),
            initial_local_path: default_local_dir(),
            pending_host_key: None,
            cancel_tx: None,
            logs: VecDeque::with_capacity(128),
            transfer_cancels: HashMap::new(),
            watcher_cancels: Vec::new(),
            temp_edit_dir: std::env::temp_dir().join(format!("malvision_v2_edit_{session_id}")),
        }
    }

    fn push_log(&mut self, entry: FileLogEntry) {
        if self.logs.len() >= MAX_LOG_ENTRIES {
            self.logs.pop_front();
        }
        self.logs.push_back(entry);
    }

    fn snapshot(&self) -> FileSessionSnapshotDto {
        FileSessionSnapshotDto {
            connected: self.backend.is_some() && self.status == SessionStatus::Connected,
            status: self.status,
            last_error: self.last_error.clone(),
            needs_passphrase: self.needs_passphrase,
            needs_password: self.needs_password,
            is_encrypted: self.is_encrypted,
            protocol: self.protocol,
            initial_remote_path: self.initial_remote_path.clone(),
            initial_local_path: self.initial_local_path.clone(),
            pending_host_key: self.pending_host_key.as_ref().map(|(info, _)| info.clone()),
            logs: self.logs.iter().cloned().collect(),
        }
    }

    fn stop_non_backend_tasks(&mut self) {
        if let Some(cancel) = self.cancel_tx.take() {
            let _ = cancel.send(true);
        }
        if let Some((_, slot)) = self.pending_host_key.take() {
            tauri::async_runtime::spawn(async move {
                if let Some(tx) = slot.lock().await.take() {
                    let _ = tx.send((false, false));
                }
            });
        }
        for flag in self.transfer_cancels.values() {
            flag.store(true, Ordering::Relaxed);
        }
        self.transfer_cancels.clear();
        for flag in &self.watcher_cancels {
            flag.store(true, Ordering::Relaxed);
        }
        self.watcher_cancels.clear();
        let _ = std::fs::remove_dir_all(&self.temp_edit_dir);
    }

    fn stop_all_tasks(&mut self) {
        self.stop_non_backend_tasks();
        if let Some(b) = self.backend.take() {
            tauri::async_runtime::spawn(async move {
                let _ = b.disconnect().await;
            });
        }
    }
}

#[derive(Default)]
pub struct FileSessionManager {
    entries: HashMap<Uuid, ActiveFileEntry>,
    connecting_sessions: HashSet<Uuid>,
}

impl FileSessionManager {
    pub fn try_begin_connecting(
        &mut self,
        session_id: Uuid,
        protocol: FileTransferProtocol,
        cancel_tx: watch::Sender<bool>,
    ) -> Result<Option<Arc<dyn RemoteFileBackend>>, ()> {
        if self.connecting_sessions.contains(&session_id) {
            return Err(());
        }
        self.connecting_sessions.insert(session_id);
        let prev_backend = if let Some(mut prev) = self.entries.remove(&session_id) {
            prev.stop_non_backend_tasks();
            prev.backend.take()
        } else {
            None
        };
        let mut entry = ActiveFileEntry::new(session_id, protocol);
        entry.cancel_tx = Some(cancel_tx);
        self.entries.insert(session_id, entry);
        Ok(prev_backend)
    }

    pub fn clear_connecting(&mut self, session_id: Uuid) {
        self.connecting_sessions.remove(&session_id);
    }

    pub fn set_connected(
        &mut self,
        session_id: Uuid,
        backend: Arc<dyn RemoteFileBackend>,
        initial_remote_path: String,
        is_encrypted: bool,
    ) -> Option<FileConnectResultDto> {
        self.connecting_sessions.remove(&session_id);
        let entry = self.entries.get_mut(&session_id)?;
        entry.backend = Some(backend);
        entry.status = SessionStatus::Connected;
        entry.last_error = None;
        entry.needs_passphrase = false;
        entry.needs_password = false;
        entry.is_encrypted = is_encrypted;
        entry.initial_remote_path = initial_remote_path.clone();
        entry.pending_host_key = None;
        Some(FileConnectResultDto {
            initial_remote_path,
            initial_local_path: entry.initial_local_path.clone(),
            is_encrypted,
            protocol: entry.protocol,
        })
    }

    pub fn set_failed(
        &mut self,
        session_id: Uuid,
        error: String,
        needs_passphrase: bool,
        needs_password: bool,
    ) {
        self.connecting_sessions.remove(&session_id);
        if let Some(entry) = self.entries.get_mut(&session_id) {
            entry.backend = None;
            entry.status = SessionStatus::Error;
            entry.last_error = Some(error);
            entry.needs_passphrase = needs_passphrase;
            entry.needs_password = needs_password;
            entry.pending_host_key = None;
        }
    }

    pub fn push_log(&mut self, session_id: Uuid, log: FileLogEntry) {
        if let Some(entry) = self.entries.get_mut(&session_id) {
            entry.push_log(log);
        }
    }

    pub fn get_logs(&self, session_id: Uuid) -> Vec<FileLogEntry> {
        self.entries
            .get(&session_id)
            .map(|e| e.logs.iter().cloned().collect())
            .unwrap_or_default()
    }

    pub fn get_backend(&self, session_id: Uuid) -> Result<Arc<dyn RemoteFileBackend>, String> {
        self.entries
            .get(&session_id)
            .and_then(|e| e.backend.clone())
            .ok_or_else(|| "Session de transfert non connectée".to_string())
    }

    pub fn snapshot(&self, session_id: Uuid) -> Option<FileSessionSnapshotDto> {
        self.entries.get(&session_id).map(ActiveFileEntry::snapshot)
    }

    pub fn set_pending_host_key(
        &mut self,
        session_id: Uuid,
        info: HostKeyPromptInfo,
        slot: PendingHostKeySlot,
    ) {
        if let Some(entry) = self.entries.get_mut(&session_id) {
            entry.pending_host_key = Some((info, slot));
        }
    }

    pub fn take_host_key_slot(&mut self, session_id: Uuid) -> Option<PendingHostKeySlot> {
        let entry = self.entries.get_mut(&session_id)?;
        entry.pending_host_key.take().map(|(_, slot)| slot)
    }

    pub fn register_transfer_cancel(
        &mut self,
        session_id: Uuid,
        transfer_id: String,
    ) -> Arc<AtomicBool> {
        let flag = Arc::new(AtomicBool::new(false));
        if let Some(entry) = self.entries.get_mut(&session_id) {
            entry
                .transfer_cancels
                .insert(transfer_id, Arc::clone(&flag));
        }
        flag
    }

    pub fn finish_transfer_cancel(&mut self, session_id: Uuid, transfer_id: &str) {
        if let Some(entry) = self.entries.get_mut(&session_id) {
            entry.transfer_cancels.remove(transfer_id);
        }
    }

    pub fn cancel_transfer(&mut self, session_id: Uuid, transfer_id: &str) -> bool {
        if let Some(entry) = self.entries.get(&session_id)
            && let Some(flag) = entry.transfer_cancels.get(transfer_id)
        {
            flag.store(true, Ordering::Relaxed);
            return true;
        }
        false
    }

    pub fn prepare_temp_edit_dir(
        &mut self,
        session_id: Uuid,
    ) -> Result<(PathBuf, Arc<AtomicBool>), String> {
        let entry = self
            .entries
            .get_mut(&session_id)
            .ok_or_else(|| "Session de transfert introuvable".to_string())?;
        std::fs::create_dir_all(&entry.temp_edit_dir).map_err(|e| e.to_string())?;
        let cancel = Arc::new(AtomicBool::new(false));
        entry.watcher_cancels.push(Arc::clone(&cancel));
        Ok((entry.temp_edit_dir.clone(), cancel))
    }

    pub fn disconnect_session(&mut self, session_id: Uuid) {
        self.connecting_sessions.remove(&session_id);
        if let Some(mut entry) = self.entries.remove(&session_id) {
            entry.stop_all_tasks();
        }
    }

    pub fn disconnect_all(&mut self) {
        self.connecting_sessions.clear();
        let keys: Vec<Uuid> = self.entries.keys().copied().collect();
        for id in keys {
            self.disconnect_session(id);
        }
    }
}
