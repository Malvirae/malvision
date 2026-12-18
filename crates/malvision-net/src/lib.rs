#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

pub mod dns;
pub mod error;
pub mod icmp;
pub mod tcp_probe;
pub mod types;
pub mod wol_async;

pub use dns::{resolve_first_ipv4, resolve_host};
pub use error::{NetError, NetResult};
pub use icmp::{ping_once, run_ping, run_traceroute};
pub use tcp_probe::{COMMON_ADMIN_PORTS, extract_probe_target, probe_batch, probe_tcp, scan_ports};
pub use types::{
    CancelToken, DnsResult, HostProbeResult, PingReply, PortCheckResult, ProbeState, ProbeTarget,
    TracerouteHop, WolWaitTick,
};
pub use wol_async::{send_magic_packet_async, wake_and_wait};
