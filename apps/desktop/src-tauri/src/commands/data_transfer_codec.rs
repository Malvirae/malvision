use std::path::Path;

use chrono::Utc;
use malvision_core::{FolderSortMode, Protocol, ProtocolConfig, VaultId, WolConfig};
use malvision_vault::VaultManager;
use malvision_vault::fs_util::atomic_write_file;
use serde::{Deserialize, Serialize};

pub const CATALOG_FORMAT: &str = "malvision-catalog-v2";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportedFolderDto {
    pub id: String,
    pub parent_id: Option<String>,
    pub name: String,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub notes_markdown: String,
    pub sort_order: i32,
    #[serde(default)]
    pub sort_mode: Option<FolderSortMode>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportedConnectionDto {
    pub id: String,
    pub folder_id: Option<String>,
    pub name: String,
    pub protocol: Protocol,
    pub host: String,
    pub port: Option<u16>,
    pub username: Option<String>,
    pub protocol_config: ProtocolConfig,
    pub wol: Option<WolConfig>,
    pub tags: Vec<String>,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub notes_markdown: String,
    pub is_priority: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogExportV2 {
    pub format: String,
    pub version: String,
    pub exported_at: String,
    pub folders: Vec<ExportedFolderDto>,
    pub connections: Vec<ExportedConnectionDto>,
}

#[derive(Debug, Clone, Serialize)]
pub struct JsonExportReportDto {
    pub folders_exported: usize,
    pub connections_exported: usize,
    pub path: String,
}

pub fn export_catalog_to_path(
    mgr: &VaultManager,
    vault_id: Option<VaultId>,
    destination: &Path,
) -> Result<JsonExportReportDto, String> {
    let ws = mgr.merged_workspace().map_err(|e| e.to_string())?;
    let folders: Vec<ExportedFolderDto> = ws
        .folders
        .into_iter()
        .filter(|f| vault_id.is_none_or(|id| f.source_vault_id == id))
        .map(|f| ExportedFolderDto {
            id: f.folder.id.to_string(),
            parent_id: f.folder.parent_id.map(|id| id.to_string()),
            name: f.folder.name,
            icon: f.folder.icon,
            color: f.folder.color,
            notes_markdown: f.folder.notes_markdown,
            sort_order: f.folder.sort_order,
            sort_mode: f.folder.sort_mode,
        })
        .collect();

    let connections: Vec<ExportedConnectionDto> = ws
        .connections
        .into_iter()
        .filter(|c| vault_id.is_none_or(|id| c.source_vault_id == id))
        .map(|c| ExportedConnectionDto {
            id: c.connection.id.to_string(),
            folder_id: c.connection.folder_id.map(|id| id.to_string()),
            name: c.connection.name,
            protocol: c.connection.protocol,
            host: c.connection.host,
            port: c.connection.port,
            username: c.connection.username,
            protocol_config: c.connection.protocol_config,
            wol: c.connection.wol,
            tags: c.tag_names,
            icon: c.connection.icon,
            color: c.connection.color,
            notes_markdown: c.connection.notes_markdown,
            is_priority: c.connection.is_priority,
        })
        .collect();

    let catalog = CatalogExportV2 {
        format: CATALOG_FORMAT.to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        exported_at: Utc::now().to_rfc3339(),
        folders,
        connections,
    };

    let bytes = serde_json::to_vec_pretty(&catalog).map_err(|e| e.to_string())?;
    atomic_write_file(destination, &bytes).map_err(|e| e.to_string())?;

    Ok(JsonExportReportDto {
        folders_exported: catalog.folders.len(),
        connections_exported: catalog.connections.len(),
        path: destination.display().to_string(),
    })
}
