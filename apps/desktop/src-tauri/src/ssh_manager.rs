use std::collections::{HashMap, VecDeque};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use malvision_protocols::ssh::{HostKeyPromptInfo, SshSessionHandle, TunnelStatusInfo};
use serde::Serialize;
use uuid::Uuid;

use crate::sessions::SessionStatus;

const MAX_RING_BYTES: usize = 64 * 1024;

#[derive(Debug, Clone, Serialize)]
pub struct SshStatusEventDto {
    pub status: SessionStatus,
    pub detail: Option<String>,
    pub needs_passphrase: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct SshSessionSnapshotDto {
    pub connected: bool,
    pub status: SessionStatus,
    pub last_error: Option<String>,
    pub needs_passphrase: bool,
    pub output_base64: String,
    pub tunnels: Vec<TunnelStatusInfo>,
    pub pending_host_key: Option<HostKeyPromptInfo>,
}

struct ActiveSshEntry {
    handle: Option<SshSessionHandle>,
    status: SessionStatus,
    last_error: Option<String>,
    needs_passphrase: bool,
    output_ring: VecDeque<u8>,
    tunnels: Vec<TunnelStatusInfo>,
    pending_host_key: Option<HostKeyPromptInfo>,
}

impl ActiveSshEntry {
    fn new(handle: SshSessionHandle) -> Self {
        Self {
            handle: Some(handle),
            status: SessionStatus::Connecting,
            last_error: None,
            needs_passphrase: false,
            output_ring: VecDeque::with_capacity(8192),
            tunnels: Vec::new(),
            pending_host_key: None,
        }
    }

    fn push_output(&mut self, data: &[u8]) {
        if data.len() >= MAX_RING_BYTES {
            self.output_ring.clear();
            let start = data.len() - MAX_RING_BYTES;
            self.output_ring.extend(&data[start..]);
            return;
        }
        let overflow = (self.output_ring.len() + data.len()).saturating_sub(MAX_RING_BYTES);
        for _ in 0..overflow {
            self.output_ring.pop_front();
        }
        self.output_ring.extend(data);
    }

    fn output_base64(&self) -> String {
        let slices = self.output_ring.as_slices();
        let mut combined = Vec::with_capacity(self.output_ring.len());
        combined.extend_from_slice(slices.0);
        combined.extend_from_slice(slices.1);
        STANDARD.encode(combined)
    }

    fn snapshot(&self) -> SshSessionSnapshotDto {
        SshSessionSnapshotDto {
            connected: self.handle.is_some() && self.status == SessionStatus::Connected,
            status: self.status,
            last_error: self.last_error.clone(),
            needs_passphrase: self.needs_passphrase,
            output_base64: self.output_base64(),
            tunnels: self.tunnels.clone(),
            pending_host_key: self.pending_host_key.clone(),
        }
    }
}

#[derive(Default)]
pub struct SshSessionManager {
    entries: HashMap<Uuid, ActiveSshEntry>,
}

impl SshSessionManager {
    pub fn has_live_session(&self, session_id: Uuid) -> bool {
        self.entries.get(&session_id).is_some_and(|e| {
            e.handle.is_some()
                && matches!(
                    e.status,
                    SessionStatus::Connecting | SessionStatus::Connected
                )
        })
    }

    pub fn snapshot(&self, session_id: Uuid) -> Option<SshSessionSnapshotDto> {
        self.entries.get(&session_id).map(ActiveSshEntry::snapshot)
    }

    pub fn register(&mut self, session_id: Uuid, handle: SshSessionHandle) {
        if let Some(prev) = self.entries.insert(session_id, ActiveSshEntry::new(handle))
            && let Some(h) = prev.handle
        {
            h.disconnect();
        }
    }

    pub fn push_output(&mut self, session_id: Uuid, data: &[u8]) {
        if let Some(entry) = self.entries.get_mut(&session_id) {
            entry.push_output(data);
        }
    }

    pub fn set_pending_host_key(&mut self, session_id: Uuid, prompt: Option<HostKeyPromptInfo>) {
        if let Some(entry) = self.entries.get_mut(&session_id) {
            entry.pending_host_key = prompt;
        }
    }

    pub fn upsert_tunnel(
        &mut self,
        session_id: Uuid,
        info: TunnelStatusInfo,
    ) -> Vec<TunnelStatusInfo> {
        let Some(entry) = self.entries.get_mut(&session_id) else {
            return Vec::new();
        };
        if let Some(existing) = entry.tunnels.iter_mut().find(|t| t.id == info.id) {
            *existing = info;
        } else {
            entry.tunnels.push(info);
        }
        entry.tunnels.clone()
    }

    pub fn set_status(
        &mut self,
        session_id: Uuid,
        status: SessionStatus,
        error: Option<String>,
        needs_passphrase: bool,
    ) {
        if let Some(entry) = self.entries.get_mut(&session_id) {
            entry.status = status;
            if status == SessionStatus::Connected {
                entry.last_error = None;
                entry.needs_passphrase = false;
                entry.pending_host_key = None;
            } else {
                if error.is_some() {
                    entry.last_error = error;
                }
                entry.needs_passphrase = needs_passphrase;
            }
            if matches!(status, SessionStatus::Disconnected | SessionStatus::Error) {
                entry.handle = None;
                entry.pending_host_key = None;
            }
        }
    }

    pub fn send_input(&self, session_id: Uuid, data: Vec<u8>) -> Result<(), String> {
        let entry = self
            .entries
            .get(&session_id)
            .ok_or_else(|| "Session SSH inactive".to_string())?;
        let handle = entry
            .handle
            .as_ref()
            .ok_or_else(|| "Session SSH déconnectée".to_string())?;
        handle.write_bytes(data).map_err(|e| e.to_string())
    }

    pub fn resize(&self, session_id: Uuid, cols: u16, rows: u16) -> Result<(), String> {
        let Some(entry) = self.entries.get(&session_id) else {
            return Ok(());
        };
        if let Some(handle) = entry.handle.as_ref() {
            handle.resize(cols, rows).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    pub fn respond_host_key(
        &mut self,
        session_id: Uuid,
        accept: bool,
        remember: bool,
    ) -> Result<(), String> {
        let entry = self
            .entries
            .get_mut(&session_id)
            .ok_or_else(|| "Session SSH inactive".to_string())?;
        entry.pending_host_key = None;
        let handle = entry
            .handle
            .as_ref()
            .ok_or_else(|| "Session SSH déconnectée".to_string())?;
        handle
            .respond_host_key(accept, remember)
            .map_err(|e| e.to_string())
    }

    pub fn tunnels(&self, session_id: Uuid) -> Vec<TunnelStatusInfo> {
        self.entries
            .get(&session_id)
            .map(|e| e.tunnels.clone())
            .unwrap_or_default()
    }

    pub fn disconnect_session(&mut self, session_id: Uuid) {
        if let Some(mut entry) = self.entries.remove(&session_id)
            && let Some(h) = entry.handle.take()
        {
            h.disconnect();
        }
    }

    pub fn disconnect_all(&mut self) {
        let keys: Vec<Uuid> = self.entries.keys().copied().collect();
        for id in keys {
            self.disconnect_session(id);
        }
    }
}
