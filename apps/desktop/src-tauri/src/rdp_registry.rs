use std::collections::{HashMap, HashSet};

use serde::Serialize;
use uuid::Uuid;

use crate::sessions::SessionStatus;

#[derive(Debug, Clone, Serialize)]
pub struct RdpStatusEventDto {
    pub status: SessionStatus,
    pub detail: Option<String>,
    pub disconnect_code: Option<i32>,
    pub fullscreen: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct RdpSessionSnapshotDto {
    pub active: bool,
    pub status: SessionStatus,
    pub last_error: Option<String>,
    pub disconnect_code: Option<i32>,
    pub fullscreen: bool,
    pub window_label: String,
}

#[derive(Clone)]
struct RdpSessionMeta {
    status: SessionStatus,
    last_error: Option<String>,
    disconnect_code: Option<i32>,
    fullscreen: bool,
    window_label: String,
}

#[derive(Default)]
pub struct RdpStateRegistry {
    entries: HashMap<Uuid, RdpSessionMeta>,
    connecting_sessions: HashSet<Uuid>,
    display_gen: HashMap<Uuid, u64>,
}

impl RdpStateRegistry {
    pub fn try_begin_connecting(
        &mut self,
        session_id: Uuid,
        window_label: String,
    ) -> Result<(), ()> {
        if self.connecting_sessions.contains(&session_id) {
            return Err(());
        }
        self.connecting_sessions.insert(session_id);
        self.entries.insert(
            session_id,
            RdpSessionMeta {
                status: SessionStatus::Connecting,
                last_error: None,
                disconnect_code: None,
                fullscreen: false,
                window_label,
            },
        );
        Ok(())
    }

    pub fn clear_connecting(&mut self, session_id: Uuid) {
        self.connecting_sessions.remove(&session_id);
    }

    pub fn update_status(
        &mut self,
        session_id: Uuid,
        status: SessionStatus,
        detail: Option<String>,
        disconnect_code: Option<i32>,
    ) {
        if status != SessionStatus::Connecting {
            self.connecting_sessions.remove(&session_id);
        }
        if let Some(entry) = self.entries.get_mut(&session_id) {
            entry.status = status;
            entry.last_error =
                if matches!(status, SessionStatus::Error | SessionStatus::Disconnected) {
                    detail
                } else {
                    None
                };
            entry.disconnect_code = disconnect_code;
        }
    }

    pub fn set_fullscreen(&mut self, session_id: Uuid, fullscreen: bool) {
        if let Some(entry) = self.entries.get_mut(&session_id) {
            entry.fullscreen = fullscreen;
        }
    }

    pub fn set_window_label(&mut self, session_id: Uuid, window_label: String) {
        if let Some(entry) = self.entries.get_mut(&session_id) {
            entry.window_label = window_label;
        }
    }

    pub fn window_label(&self, session_id: Uuid) -> Option<String> {
        self.entries
            .get(&session_id)
            .map(|e| e.window_label.clone())
    }

    pub fn sessions_in_window(&self, window_label: &str) -> Vec<Uuid> {
        self.entries
            .iter()
            .filter_map(|(id, meta)| (meta.window_label == window_label).then_some(*id))
            .collect()
    }

    pub fn has_any_fullscreen(&self) -> bool {
        self.entries
            .values()
            .any(|e| e.fullscreen && e.status == SessionStatus::Connected)
    }

    pub fn bump_display_gen(&mut self, session_id: Uuid) -> u64 {
        let next = self
            .display_gen
            .get(&session_id)
            .copied()
            .unwrap_or(0)
            .saturating_add(1);
        self.display_gen.insert(session_id, next);
        next
    }

    pub fn is_display_gen_current(&self, session_id: Uuid, gen_val: u64) -> bool {
        self.display_gen.get(&session_id).copied() == Some(gen_val)
            && self
                .entries
                .get(&session_id)
                .is_some_and(|e| e.status == SessionStatus::Connected)
    }

    pub fn snapshot(&self, session_id: Uuid) -> Option<RdpSessionSnapshotDto> {
        self.entries
            .get(&session_id)
            .map(|e| RdpSessionSnapshotDto {
                active: matches!(
                    e.status,
                    SessionStatus::Connecting | SessionStatus::Connected
                ),
                status: e.status,
                last_error: e.last_error.clone(),
                disconnect_code: e.disconnect_code,
                fullscreen: e.fullscreen,
                window_label: e.window_label.clone(),
            })
    }

    pub fn remove_session(&mut self, session_id: Uuid) {
        self.connecting_sessions.remove(&session_id);
        self.display_gen.remove(&session_id);
        self.entries.remove(&session_id);
    }

    pub fn clear_all(&mut self) -> Vec<Uuid> {
        self.connecting_sessions.clear();
        self.display_gen.clear();
        self.entries.drain().map(|(id, _)| id).collect()
    }
}
