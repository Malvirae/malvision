#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

//! Multi-vault SQLite storage, personal overlay, registry and v1 importer for Malvision 2.0.

pub mod backup;
pub mod error;
pub mod fs_util;
pub mod manager;
pub mod merger;
pub mod registry;
pub mod schema;
pub mod storage;
pub mod v1_importer;

pub use backup::{
    PRE_IMPORT_BACKUP_KEEP_MIN, create_pre_import_v1_backup, create_pre_import_v1_backup_in_dirs,
    strip_win32_verbatim_prefix, validate_authorized_backup_path,
};
pub use error::{SecretUpdate, VaultError, VaultResult};
pub use manager::{EffectiveSecret, SecretSource, VaultManager, VaultSecurityChange, VaultStatus};
pub use merger::{
    MergedConnection, MergedFolder, MergedWorkspace, SearchFilter, build_merged_workspace,
    filter_merged_workspace,
};
pub use registry::AppVaultRegistry;
pub use storage::VaultStore;
pub use storage::folder_sort::FolderSortSummary;
pub use storage::folders::FolderDeleteMode;
pub use v1_importer::{V1ImportReport, import_v1_database};
