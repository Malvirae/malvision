use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::error::{CoreError, CoreResult};
use crate::ids::{ConnectionId, CredentialId, FolderId, SnippetId, TagId, VaultId};
use crate::models::protocol::{Protocol, ProtocolConfig};
use crate::validation::{
    sanitize_remote_id, validate_host, validate_non_empty_name, validate_port, validate_web_url,
};
use crate::wol::WolConfig;

/// Mode de tri persistant appliqué récursivement à un dossier et à ses sous-dossiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FolderSortMode {
    NameAsc,
    NameDesc,
    ProtocolAsc,
    LastConnectedDesc,
}

impl FolderSortMode {
    /// Mode de tri appliqué par défaut lorsqu'aucun tri explicite n'est défini.
    #[must_use]
    pub const fn default_mode() -> Self {
        Self::NameAsc
    }

    /// Représentation SQL / JSON canonique (`snake_case`).
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::NameAsc => "name_asc",
            Self::NameDesc => "name_desc",
            Self::ProtocolAsc => "protocol_asc",
            Self::LastConnectedDesc => "last_connected_desc",
        }
    }

    /// Parse une chaîne `snake_case` en `FolderSortMode`.
    pub fn parse_str(raw: &str) -> CoreResult<Self> {
        match raw.trim() {
            "name_asc" => Ok(Self::NameAsc),
            "name_desc" => Ok(Self::NameDesc),
            "protocol_asc" => Ok(Self::ProtocolAsc),
            "last_connected_desc" => Ok(Self::LastConnectedDesc),
            other => Err(CoreError::validation(
                "folder.sort_mode",
                format!("mode de tri inconnu : '{other}'"),
            )),
        }
    }
}

impl std::fmt::Display for FolderSortMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl std::str::FromStr for FolderSortMode {
    type Err = CoreError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse_str(s)
    }
}

/// Dossier hiérarchique appartenant à un coffre.
///
/// Un dossier d'un coffre personnel peut définir un `parent_id` pointant vers un dossier
/// d'un coffre partagé afin d'étendre localement l'arborescence sans modifier le coffre partagé.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Folder {
    pub id: FolderId,
    pub vault_id: VaultId,
    pub parent_id: Option<FolderId>,
    pub name: String,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub notes_markdown: String,
    pub sort_order: i32,
    #[serde(default)]
    pub sort_mode: Option<FolderSortMode>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Folder {
    /// Valide les champs du dossier.
    pub fn validate(&self) -> CoreResult<()> {
        validate_non_empty_name("folder.name", &self.name, 120)?;
        if self.parent_id == Some(self.id) {
            return Err(CoreError::validation(
                "folder.parent_id",
                "un dossier ne peut pas être son propre parent",
            ));
        }
        Ok(())
    }
}

/// Fiche de connexion distante stockée dans un coffre (ne contient aucun secret en clair).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Connection {
    pub id: ConnectionId,
    pub vault_id: VaultId,
    pub folder_id: Option<FolderId>,
    pub credential_id: Option<CredentialId>,
    pub name: String,
    pub protocol: Protocol,
    pub host: String,
    pub port: Option<u16>,
    pub username: Option<String>,
    pub protocol_config: ProtocolConfig,
    pub wol: Option<WolConfig>,
    pub tags: Vec<TagId>,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub notes_markdown: String,
    pub is_priority: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Connection {
    /// Retourne le port configuré ou, à défaut, le port standard du protocole.
    #[must_use]
    pub const fn effective_port(&self) -> Option<u16> {
        match self.port {
            Some(p) => Some(p),
            None => self.protocol.default_port(),
        }
    }

    /// Valide l'intégralité de la fiche connexion et de sa configuration protocolaire.
    pub fn validate(&self) -> CoreResult<()> {
        validate_non_empty_name("connection.name", &self.name, 160)?;

        match self.protocol {
            Protocol::Rdp | Protocol::Ssh | Protocol::Sftp | Protocol::Ftps | Protocol::Ftp => {
                validate_host(&self.host)?;
            }
            Protocol::AnyDesk | Protocol::RustDesk => {
                sanitize_remote_id(&self.host)?;
            }
            Protocol::Web => {
                if let ProtocolConfig::Web(ref web) = self.protocol_config {
                    validate_web_url(&web.url)?;
                } else {
                    validate_host(&self.host)?;
                }
            }
        }

        if let Some(port) = self.port {
            validate_port(port)?;
        }

        self.protocol_config.validate(self.protocol)?;

        if let Some(ref wol) = self.wol {
            wol.validate()?;
        }

        Ok(())
    }
}

/// Nature d'un identifiant stocké dans un coffre.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CredentialKind {
    Password,
    SshKey,
    Token,
}

/// Métadonnées d'un identifiant réutilisable.
///
/// Ne porte jamais de secret en clair (`has_secret` indique uniquement la présence
/// d'un secret chiffré dans la couche coffre/crypto).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Credential {
    pub id: CredentialId,
    pub vault_id: VaultId,
    pub name: String,
    pub kind: CredentialKind,
    pub username: String,
    pub domain: Option<String>,
    pub has_secret: bool,
    pub description: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Credential {
    /// Valide les métadonnées de l'identifiant.
    pub fn validate(&self) -> CoreResult<()> {
        validate_non_empty_name("credential.name", &self.name, 120)?;
        Ok(())
    }
}

/// Tag transversal applicable aux connexions et snippets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tag {
    pub id: TagId,
    pub vault_id: VaultId,
    pub name: String,
    pub color: String,
}

impl Tag {
    /// Valide le nom et la couleur du tag.
    pub fn validate(&self) -> CoreResult<()> {
        validate_non_empty_name("tag.name", &self.name, 64)?;
        validate_non_empty_name("tag.color", &self.color, 32)?;
        Ok(())
    }
}

/// Snippet de commande réutilisable (ex: commandes SSH ou scripts rapides).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snippet {
    pub id: SnippetId,
    pub vault_id: VaultId,
    pub name: String,
    pub description: String,
    pub command: String,
    pub protocol_filter: Option<Protocol>,
    pub tags: Vec<TagId>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Snippet {
    /// Valide le nom et le contenu du snippet.
    pub fn validate(&self) -> CoreResult<()> {
        validate_non_empty_name("snippet.name", &self.name, 120)?;
        if self.command.trim().is_empty() {
            return Err(CoreError::validation(
                "snippet.command",
                "la commande du snippet ne peut pas être vide",
            ));
        }
        Ok(())
    }
}

/// Cible d'une surcouche locale personnelle (`Connection` ou `Folder` d'un autre coffre).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "target_kind", content = "target_id", rename_all = "snake_case")]
pub enum OverrideTarget {
    Connection(ConnectionId),
    Folder(FolderId),
}

/// Surcouche stockée dans le coffre personnel afin d'enrichir localement un élément
/// issu d'un coffre partagé sans jamais modifier ce dernier.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersonalOverride {
    pub target: OverrideTarget,
    pub source_vault_id: VaultId,
    pub is_favorite: bool,
    pub is_pinned: bool,
    pub override_credential_id: Option<CredentialId>,
    pub personal_notes_markdown: Option<String>,
    pub custom_color: Option<String>,
    pub last_connected_at: Option<DateTime<Utc>>,
    pub updated_at: DateTime<Utc>,
}
