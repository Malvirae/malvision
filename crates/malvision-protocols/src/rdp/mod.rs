pub mod actions;
pub mod bounds;
pub mod config;
pub mod events;
pub mod host;
pub mod mstsc_native;
pub mod vtable;
pub(crate) mod win32_layer;

pub use bounds::RdpBoundsTracker;
pub use config::{
    LogonErrorClassification, RdpDisconnectInfo, RdpHostBounds, RdpHostEvent, RdpIdentitySource,
    RdpSessionConfig, classify_disconnect_reason, classify_logon_error, fallback_disconnect_reason,
    is_normal_disconnect_code, resolve_rdp_connection_identity, resolve_rdp_identity,
};
pub use host::RdpNativeHost;
pub use mstsc_native::{NativeMstscLaunch, build_rdp_file_content, launch_native_mstsc_multimon};
pub use win32_layer::{install_parent_cursor_guard_raw, trim_after_all_rdp_closed};
