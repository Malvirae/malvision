use malvision_core::{
    ConnectionId, CredentialId, CredentialKind, FolderId, Protocol, ProtocolConfig, SnippetId,
    TagId, VaultId, VaultKind, WolConfig,
};
use malvision_crypto::SecretString;
use malvision_vault::{FolderDeleteMode, SecretUpdate};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct CreateVaultRequest {
    pub path: String,
    pub name: String,
    pub kind: VaultKind,
    pub password: Option<String>,
    pub remember_on_this_pc: bool,
    pub color: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct OpenVaultRequest {
    pub path: String,
    pub read_only: bool,
    pub remember_on_this_pc: bool,
    pub color: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UnlockVaultRequest {
    pub vault_id: VaultId,
    pub password: String,
    pub remember_on_this_pc: bool,
}

#[derive(Debug, Deserialize)]
pub struct ChangeVaultSecurityRequest {
    pub vault_id: VaultId,
    pub mode: String,
    pub new_password: Option<String>,
    pub remember_on_this_pc: bool,
}

#[derive(Debug, Deserialize)]
pub struct ImportV1Request {
    pub v1_db_path: String,
    pub target_vault_id: Option<VaultId>,
}

#[derive(Debug, Deserialize)]
pub struct CreateFolderRequest {
    pub vault_id: VaultId,
    pub parent_id: Option<FolderId>,
    pub name: String,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub notes_markdown: String,
    pub sort_order: i32,
}

#[derive(Debug, Deserialize)]
pub struct UpdateFolderRequest {
    pub id: FolderId,
    pub parent_id: Option<FolderId>,
    pub name: String,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub notes_markdown: String,
    pub sort_order: i32,
}

#[derive(Debug, Deserialize)]
pub struct MoveFolderRequest {
    pub id: FolderId,
    pub new_parent_id: Option<FolderId>,
    pub sort_order: i32,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FolderDeleteModeDto {
    DeleteChildren,
    PromoteChildrenToParent,
}

impl From<FolderDeleteModeDto> for FolderDeleteMode {
    fn from(v: FolderDeleteModeDto) -> Self {
        match v {
            FolderDeleteModeDto::DeleteChildren => Self::DeleteChildren,
            FolderDeleteModeDto::PromoteChildrenToParent => Self::PromoteChildrenToParent,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct DeleteFolderRequest {
    pub id: FolderId,
    pub mode: FolderDeleteModeDto,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case")]
pub enum SecretPatchDto {
    Keep,
    Clear,
    Set { value: String },
}

impl From<SecretPatchDto> for SecretUpdate {
    fn from(v: SecretPatchDto) -> Self {
        match v {
            SecretPatchDto::Keep => Self::Keep,
            SecretPatchDto::Clear => Self::Clear,
            SecretPatchDto::Set { value } => Self::Set(SecretString::new(value)),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct CreateConnectionRequest {
    pub vault_id: VaultId,
    pub folder_id: Option<FolderId>,
    pub credential_id: Option<CredentialId>,
    pub name: String,
    pub protocol: Protocol,
    pub host: String,
    pub port: Option<u16>,
    pub username: Option<String>,
    pub inline_secret: Option<String>,
    pub protocol_config: ProtocolConfig,
    pub wol: Option<WolConfig>,
    pub tags: Vec<TagId>,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub notes_markdown: String,
    pub is_priority: bool,
}

#[derive(Debug, Deserialize)]
pub struct UpdateConnectionRequest {
    pub id: ConnectionId,
    pub folder_id: Option<FolderId>,
    pub credential_id: Option<CredentialId>,
    pub name: String,
    pub protocol: Protocol,
    pub host: String,
    pub port: Option<u16>,
    pub username: Option<String>,
    pub secret_patch: SecretPatchDto,
    pub protocol_config: ProtocolConfig,
    pub wol: Option<WolConfig>,
    pub tags: Vec<TagId>,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub notes_markdown: String,
    pub is_priority: bool,
}

#[derive(Debug, Deserialize)]
pub struct MoveConnectionRequest {
    pub id: ConnectionId,
    pub folder_id: Option<FolderId>,
}

#[derive(Debug, Deserialize)]
pub struct DuplicateConnectionRequest {
    pub id: ConnectionId,
    pub new_name: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct TransferConnectionToVaultRequest {
    pub id: ConnectionId,
    pub target_vault_id: VaultId,
    pub target_folder_id: Option<FolderId>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OverrideTargetKindDto {
    Connection,
    Folder,
}

#[derive(Debug, Deserialize)]
pub struct PersonalOverrideRequest {
    pub target_kind: OverrideTargetKindDto,
    pub target_id: String,
    pub is_favorite: bool,
    pub is_pinned: bool,
    pub override_credential_id: Option<CredentialId>,
    pub personal_notes_markdown: Option<String>,
    pub custom_color: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateCredentialRequest {
    pub vault_id: VaultId,
    pub name: String,
    pub kind: CredentialKind,
    pub username: String,
    pub domain: Option<String>,
    pub secret: Option<String>,
    pub description: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateCredentialRequest {
    pub id: CredentialId,
    pub name: String,
    pub kind: CredentialKind,
    pub username: String,
    pub domain: Option<String>,
    pub secret_patch: SecretPatchDto,
    pub description: String,
}

#[derive(Debug, Deserialize)]
pub struct UpsertTagRequest {
    pub id: Option<TagId>,
    pub vault_id: VaultId,
    pub name: String,
    pub color: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateSnippetRequest {
    pub vault_id: VaultId,
    pub name: String,
    pub description: String,
    pub command: String,
    pub protocol_filter: Option<Protocol>,
    pub tags: Vec<TagId>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateSnippetRequest {
    pub id: SnippetId,
    pub name: String,
    pub description: String,
    pub command: String,
    pub protocol_filter: Option<Protocol>,
    pub tags: Vec<TagId>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ClipboardTargetRequest {
    ConnectionSecret { connection_id: ConnectionId },
    CredentialSecret { credential_id: CredentialId },
}
