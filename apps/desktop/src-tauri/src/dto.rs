use std::collections::HashMap;

use chrono::{DateTime, Utc};
use malvision_core::{
    Connection, ConnectionId, Credential, CredentialId, Folder, Snippet, Tag, VaultId, VaultKind,
    VaultProtection,
};
use malvision_vault::{V1ImportReport, VaultManager, VaultStatus};
use serde::Serialize;

use crate::state::UiSettings;

#[derive(Debug, Clone, Serialize)]
pub struct VaultSummaryDto {
    pub id: VaultId,
    pub name: String,
    pub path: String,
    pub kind: VaultKind,
    pub protection: VaultProtection,
    pub status: String,
    pub status_error: Option<String>,
    pub remember_on_this_pc: bool,
    pub lock_on_pc_lock: bool,
    pub is_read_only: bool,
    pub color: Option<String>,
    pub is_personal: bool,
    pub has_password: bool,
    pub remembered_on_pc: bool,
    pub has_admin_guard: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct BootstrapStateDto {
    pub onboarding_completed: bool,
    pub is_app_locked: bool,
    pub personal_vault_id: Option<VaultId>,
    pub vaults: Vec<VaultSummaryDto>,
    pub ui_settings: UiSettings,
    pub data_dir: String,
    pub is_portable: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct MergedFolderDto {
    pub folder: Folder,
    pub source_vault_id: VaultId,
    pub vault_name: String,
    pub source_vault_kind: VaultKind,
    pub is_personal_in_shared: bool,
    pub is_orphaned_parent: bool,
    pub is_favorite: bool,
    pub is_pinned: bool,
    pub personal_notes_markdown: Option<String>,
    pub custom_color: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MergedConnectionDto {
    pub connection: Connection,
    pub source_vault_id: VaultId,
    pub vault_name: String,
    pub source_vault_kind: VaultKind,
    pub is_personal_in_shared: bool,
    pub is_orphaned_parent: bool,
    pub is_favorite: bool,
    pub is_pinned: bool,
    pub override_credential_id: Option<CredentialId>,
    pub personal_notes_markdown: Option<String>,
    pub custom_color: Option<String>,
    pub last_connected_at: Option<DateTime<Utc>>,
    pub tag_names: Vec<String>,
    pub credential_name: Option<String>,
    pub has_inline_secret: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct RecentEntryDto {
    pub connection_id: ConnectionId,
    pub connected_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct WorkspaceSnapshotDto {
    pub vaults: Vec<VaultSummaryDto>,
    pub folders: Vec<MergedFolderDto>,
    pub connections: Vec<MergedConnectionDto>,
    pub credentials: Vec<Credential>,
    pub tags: Vec<Tag>,
    pub snippets: Vec<Snippet>,
    pub recent_connections: Vec<RecentEntryDto>,
}

#[derive(Debug, Clone, Serialize)]
pub struct V1ImportReportDto {
    pub folders_imported: usize,
    pub credentials_imported: usize,
    pub connections_imported: usize,
    pub personal_overrides_created: usize,
    pub passwords_migrated: usize,
    pub passwords_skipped: Vec<String>,
    pub backup_path: String,
    pub target_vault_id: VaultId,
}

impl V1ImportReportDto {
    pub fn from_report(r: V1ImportReport, target_vault_id: VaultId) -> Self {
        Self {
            folders_imported: r.folders_imported,
            credentials_imported: r.credentials_imported,
            connections_imported: r.connections_imported,
            personal_overrides_created: r.personal_overrides_created,
            passwords_migrated: r.passwords_migrated,
            passwords_skipped: r.passwords_skipped,
            backup_path: r.backup_path.unwrap_or_default(),
            target_vault_id,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ClipboardCopyResultDto {
    pub clear_after_secs: u64,
}

pub fn build_vault_summaries(manager: &VaultManager) -> Vec<VaultSummaryDto> {
    let personal_id = manager.personal_vault_id();
    manager
        .registry()
        .vaults()
        .iter()
        .map(|desc| {
            let (status, status_error) = match manager.status(desc.id) {
                Some(VaultStatus::Unlocked) => ("unlocked".to_string(), None),
                Some(VaultStatus::Locked) => ("locked".to_string(), None),
                Some(VaultStatus::MissingFile) => ("missing_file".to_string(), None),
                Some(VaultStatus::Error(err)) => ("error".to_string(), Some(err.clone())),
                None => ("locked".to_string(), None),
            };
            let is_personal = personal_id == Some(desc.id);
            let display_name = if is_personal && desc.name == "Personal" {
                "Personnel".to_string()
            } else {
                desc.name.clone()
            };
            let has_password = desc.protection == VaultProtection::MasterPassword;
            let remembered_on_pc = manager.is_remembered_on_pc(desc.id);
            let has_admin_guard = manager.has_admin_guard(desc.id);
            VaultSummaryDto {
                id: desc.id,
                name: display_name,
                path: desc.path.display().to_string(),
                kind: desc.kind,
                protection: desc.protection,
                status,
                status_error,
                remember_on_this_pc: remembered_on_pc,
                lock_on_pc_lock: desc.lock_on_pc_lock,
                is_read_only: desc.is_read_only,
                color: desc.color.clone(),
                is_personal,
                has_password,
                remembered_on_pc,
                has_admin_guard,
            }
        })
        .collect()
}

pub fn build_bootstrap_state(
    manager: &VaultManager,
    settings: &UiSettings,
    data_dir: &str,
    is_portable: bool,
    is_app_locked: bool,
) -> BootstrapStateDto {
    BootstrapStateDto {
        onboarding_completed: manager.registry().onboarding_completed(),
        is_app_locked,
        personal_vault_id: manager.personal_vault_id(),
        vaults: build_vault_summaries(manager),
        ui_settings: settings.clone(),
        data_dir: data_dir.to_string(),
        is_portable,
    }
}

pub fn build_workspace_snapshot(manager: &VaultManager) -> Result<WorkspaceSnapshotDto, String> {
    let ws = manager.merged_workspace().map_err(|e| e.to_string())?;
    let vaults = build_vault_summaries(manager);
    let vault_names: HashMap<VaultId, String> =
        vaults.iter().map(|v| (v.id, v.name.clone())).collect();

    let folders = ws
        .folders
        .into_iter()
        .map(|f| {
            let vault_name = vault_names
                .get(&f.source_vault_id)
                .cloned()
                .unwrap_or_else(|| "Coffre".to_string());
            MergedFolderDto {
                folder: f.folder,
                source_vault_id: f.source_vault_id,
                vault_name,
                source_vault_kind: f.source_vault_kind,
                is_personal_in_shared: f.is_personal_in_shared,
                is_orphaned_parent: f.is_orphaned_parent,
                is_favorite: f.is_favorite,
                is_pinned: f.is_pinned,
                personal_notes_markdown: f.personal_notes_markdown,
                custom_color: f.custom_color,
            }
        })
        .collect();

    let connections = ws
        .connections
        .into_iter()
        .map(|c| {
            let vault_name = vault_names
                .get(&c.source_vault_id)
                .cloned()
                .unwrap_or_else(|| "Coffre".to_string());
            let has_inline_secret = manager
                .store(c.source_vault_id)
                .and_then(|s| s.has_inline_secret(c.connection.id))
                .unwrap_or(false);
            MergedConnectionDto {
                connection: c.connection,
                source_vault_id: c.source_vault_id,
                vault_name,
                source_vault_kind: c.source_vault_kind,
                is_personal_in_shared: c.is_personal_in_shared,
                is_orphaned_parent: c.is_orphaned_parent,
                is_favorite: c.is_favorite,
                is_pinned: c.is_pinned,
                override_credential_id: c.override_credential_id,
                personal_notes_markdown: c.personal_notes_markdown,
                custom_color: c.custom_color,
                last_connected_at: c.last_connected_at,
                tag_names: c.tag_names,
                credential_name: c.credential_name,
                has_inline_secret,
            }
        })
        .collect();

    let recent_connections = ws
        .recent_connections
        .into_iter()
        .map(|r| RecentEntryDto {
            connection_id: r.connection_id,
            connected_at: r.connected_at,
        })
        .collect();

    Ok(WorkspaceSnapshotDto {
        vaults,
        folders,
        connections,
        credentials: ws.credentials,
        tags: ws.tags,
        snippets: ws.snippets,
        recent_connections,
    })
}
