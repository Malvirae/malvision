use chrono::{DateTime, Utc};
use malvision_core::ConnectionId;
use serde::{Deserialize, Serialize};
use tokio::sync::watch;

/// Jeton léger d'annulation coopérative sans dépendance additionnelle.
#[derive(Debug, Clone)]
pub struct CancelToken {
    tx: watch::Sender<bool>,
}

impl Default for CancelToken {
    fn default() -> Self {
        Self::new()
    }
}

impl CancelToken {
    #[must_use]
    pub fn new() -> Self {
        let (tx, _rx) = watch::channel(false);
        Self { tx }
    }

    pub fn cancel(&self) {
        let _ = self.tx.send(true);
    }

    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        *self.tx.borrow()
    }

    pub async fn cancelled(&self) {
        let mut rx = self.tx.subscribe();
        if *rx.borrow() {
            return;
        }
        while rx.changed().await.is_ok() {
            if *rx.borrow() {
                return;
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProbeTarget {
    pub connection_id: ConnectionId,
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProbeState {
    Online,
    Offline,
    Checking,
    NotApplicable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostProbeResult {
    pub connection_id: ConnectionId,
    pub state: ProbeState,
    pub latency_ms: Option<u32>,
    pub checked_at: DateTime<Utc>,
    pub detail: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DnsResult {
    pub host: String,
    pub addresses: Vec<String>,
    pub latency_ms: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PortCheckResult {
    pub port: u16,
    pub label: String,
    pub open: bool,
    pub latency_ms: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PingReply {
    pub seq: u16,
    pub success: bool,
    pub addr: Option<String>,
    pub rtt_ms: Option<u32>,
    pub ttl: Option<u8>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TracerouteHop {
    pub hop: u8,
    pub addr: Option<String>,
    pub rtt_ms: Option<u32>,
    pub reached_target: bool,
    pub timed_out: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WolWaitTick {
    pub attempt: u32,
    pub elapsed_secs: u64,
    pub max_wait_secs: u64,
    pub online: bool,
    pub latency_ms: Option<u32>,
    pub detail: Option<String>,
}
