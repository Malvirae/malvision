#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

pub mod error;
pub mod files;
pub mod ssh;

pub use error::{ProtocolError, ProtocolResult};
