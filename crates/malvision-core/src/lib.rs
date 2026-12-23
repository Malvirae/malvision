//! `malvision-core` — Modèles métier purs, identifiants UUIDv7, validation sécurité
//! et construction Wake-on-LAN pour Malvision 2.0.
//!
//! Ce crate est strictement indépendant de toute couche UI, Win32 ou SQLite.

#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

pub mod error;
pub mod ids;
pub mod models;
pub mod sort;
pub mod validation;
pub mod wol;

pub use error::{CoreError, CoreResult};
pub use ids::{ConnectionId, CredentialId, FolderId, SnippetId, TagId, VaultId};
pub use models::{
    Connection, Credential, CredentialKind, ExternalAppConfig, FileTransferConfig, Folder,
    FolderSortMode, KeyboardHookMode, OverrideTarget, PersonalOverride, PortForward,
    PortForwardKind, Protocol, ProtocolConfig, RdpConfig, Snippet, SshConfig, Tag, VaultDescriptor,
    VaultKind, VaultProtection, WebConfig,
};
pub use sort::compare_display_names;
pub use validation::{
    format_mac_address, normalize_and_parse_web_url, parse_mac_address, sanitize_remote_id,
    validate_host, validate_non_empty_name, validate_port, validate_web_url,
};
pub use wol::{
    DEFAULT_WOL_PORT, MAGIC_PACKET_LEN, WolConfig, build_magic_packet, send_magic_packet,
};
