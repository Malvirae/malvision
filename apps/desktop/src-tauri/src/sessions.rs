use std::collections::HashMap;

use chrono::{DateTime, Utc};
use malvision_core::{Connection, ConnectionId, Protocol, VaultId};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionStatus {
    Connecting,
    Connected,
    Disconnected,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionTabDto {
    pub session_id: Uuid,
    pub connection_id: ConnectionId,
    pub vault_id: VaultId,
    pub title: String,
    pub protocol: Protocol,
    pub host: String,
    pub port: Option<u16>,
    pub username: Option<String>,
    pub status: SessionStatus,
    pub status_detail: Option<String>,
    pub window_label: String,
    pub opened_at: DateTime<Utc>,
}

#[derive(Debug, Default)]
pub struct SessionRegistry {
    order: Vec<Uuid>,
    sessions: HashMap<Uuid, SessionTabDto>,
}

impl SessionRegistry {
    pub fn open_session(&mut self, connection: &Connection, window_label: &str) -> SessionTabDto {
        let session_id = Uuid::now_v7();
        let effective_port = connection.effective_port();
        let endpoint = match effective_port {
            Some(p) => format!("{}:{p}", connection.host),
            None => connection.host.clone(),
        };
        let live_connect = matches!(
            connection.protocol,
            Protocol::Ssh
                | Protocol::Sftp
                | Protocol::Ftps
                | Protocol::Ftp
                | Protocol::Rdp
                | Protocol::Web
        );
        let initial_status = if live_connect {
            SessionStatus::Connecting
        } else {
            SessionStatus::Connected
        };
        let detail = if live_connect {
            format!("Connexion à {endpoint}…")
        } else {
            format!(
                "Session prête ({} · {})",
                connection.protocol.display_name(),
                endpoint
            )
        };
        let dto = SessionTabDto {
            session_id,
            connection_id: connection.id,
            vault_id: connection.vault_id,
            title: connection.name.clone(),
            protocol: connection.protocol,
            host: connection.host.clone(),
            port: effective_port,
            username: connection.username.clone(),
            status: initial_status,
            status_detail: Some(detail),
            window_label: window_label.to_string(),
            opened_at: Utc::now(),
        };
        self.order.push(session_id);
        self.sessions.insert(session_id, dto.clone());
        dto
    }

    pub fn list_sessions(&self) -> Vec<SessionTabDto> {
        self.order
            .iter()
            .filter_map(|id| self.sessions.get(id).cloned())
            .collect()
    }

    pub fn get(&self, session_id: Uuid) -> Option<&SessionTabDto> {
        self.sessions.get(&session_id)
    }

    pub fn update_status(
        &mut self,
        session_id: Uuid,
        status: SessionStatus,
        detail: Option<String>,
    ) -> Option<SessionTabDto> {
        let entry = self.sessions.get_mut(&session_id)?;
        entry.status = status;
        entry.status_detail = detail;
        Some(entry.clone())
    }

    pub fn set_window_label(&mut self, session_id: Uuid, label: &str) -> Option<SessionTabDto> {
        let entry = self.sessions.get_mut(&session_id)?;
        entry.window_label = label.to_string();
        Some(entry.clone())
    }

    pub fn close_session(&mut self, session_id: Uuid) -> Option<SessionTabDto> {
        self.order.retain(|id| *id != session_id);
        self.sessions.remove(&session_id)
    }

    pub fn close_by_window_label(&mut self, label: &str) -> Vec<SessionTabDto> {
        let matching_ids: Vec<Uuid> = self
            .order
            .iter()
            .copied()
            .filter(|id| {
                self.sessions
                    .get(id)
                    .is_some_and(|s| s.window_label == label)
            })
            .collect();
        let mut removed = Vec::with_capacity(matching_ids.len());
        for id in matching_ids {
            if let Some(session) = self.close_session(id) {
                removed.push(session);
            }
        }
        removed
    }

    pub fn active_session_count(&self) -> usize {
        self.sessions
            .values()
            .filter(|s| {
                matches!(
                    s.status,
                    SessionStatus::Connecting | SessionStatus::Connected
                )
            })
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use malvision_core::{Protocol, VaultId};

    fn sample_connection(name: &str) -> Connection {
        let now = Utc::now();
        Connection {
            id: ConnectionId::new(),
            vault_id: VaultId::new(),
            folder_id: None,
            credential_id: None,
            name: name.to_string(),
            protocol: Protocol::Ssh,
            host: "10.0.0.42".to_string(),
            port: Some(22),
            username: Some("admin".to_string()),
            protocol_config: Protocol::Ssh.default_config(),
            wol: None,
            tags: Vec::new(),
            icon: None,
            color: None,
            notes_markdown: String::new(),
            is_priority: false,
            created_at: now,
            updated_at: now,
        }
    }

    #[test]
    fn session_lifecycle_open_update_detach_close() {
        let mut reg = SessionRegistry::default();
        let conn = sample_connection("Prod API");

        let s1 = reg.open_session(&conn, "main");
        assert_eq!(reg.active_session_count(), 1);
        assert_eq!(reg.list_sessions().len(), 1);
        assert_eq!(s1.window_label, "main");
        assert_eq!(s1.status, SessionStatus::Connecting);

        let updated = reg
            .update_status(s1.session_id, SessionStatus::Disconnected, None)
            .expect("session exists");
        assert_eq!(updated.status, SessionStatus::Disconnected);
        assert_eq!(reg.active_session_count(), 0);

        let reconnected = reg
            .update_status(
                s1.session_id,
                SessionStatus::Connected,
                Some("Reconnecté".to_string()),
            )
            .expect("session exists");
        assert_eq!(reconnected.status, SessionStatus::Connected);
        assert_eq!(reg.active_session_count(), 1);

        let detached = reg
            .set_window_label(s1.session_id, "detached-abc")
            .expect("session exists");
        assert_eq!(detached.window_label, "detached-abc");

        let closed = reg.close_by_window_label("detached-abc");
        assert_eq!(closed.len(), 1);
        assert!(reg.list_sessions().is_empty());
        assert_eq!(reg.active_session_count(), 0);
    }

    #[test]
    fn registry_preserves_insertion_order() {
        let mut reg = SessionRegistry::default();
        let c1 = sample_connection("First");
        let c2 = sample_connection("Second");
        let s1 = reg.open_session(&c1, "main");
        let s2 = reg.open_session(&c2, "main");

        let listed = reg.list_sessions();
        assert_eq!(listed.len(), 2);
        assert_eq!(listed[0].session_id, s1.session_id);
        assert_eq!(listed[1].session_id, s2.session_id);

        assert!(reg.close_session(s1.session_id).is_some());
        let listed_after = reg.list_sessions();
        assert_eq!(listed_after.len(), 1);
        assert_eq!(listed_after[0].session_id, s2.session_id);
    }
}
