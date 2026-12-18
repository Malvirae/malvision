#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

pub mod error;
pub mod external;
pub mod files;
#[cfg(windows)]
pub mod rdp;
pub mod ssh;

pub use error::{ProtocolError, ProtocolResult};
