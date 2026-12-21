use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::error::{CoreError, CoreResult};
use crate::ids::VaultId;
use crate::validation::validate_non_empty_name;

/// Nature d'un coffre Malvision 2.0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VaultKind {
    /// Coffre personnel de l'utilisateur (modifiable localement, héberge aussi les surcouches).
    Personal,
    /// Coffre partagé (équipe/client, éventuellement en lecture seule).
    Shared,
}

/// Méthode de protection cryptographique du coffre portable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VaultProtection {
    /// Aucun mot de passe maître requis (peut rester protégé localement par DPAPI selon configuration).
    None,
    /// Protégé par mot de passe maître (dérivation Argon2id + AEAD).
    MasterPassword,
}

const fn default_true() -> bool {
    true
}

/// Métadonnées descriptives d'un coffre monté dans l'application.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultDescriptor {
    pub id: VaultId,
    pub name: String,
    pub path: PathBuf,
    pub kind: VaultKind,
    pub protection: VaultProtection,
    pub remember_on_this_pc: bool,
    #[serde(default = "default_true")]
    pub lock_on_pc_lock: bool,
    pub is_read_only: bool,
    pub color: Option<String>,
}

impl VaultDescriptor {
    /// Valide la cohérence minimale du descripteur de coffre.
    pub fn validate(&self) -> CoreResult<()> {
        validate_non_empty_name("vault.name", &self.name, 120)?;
        if self.path.as_os_str().is_empty() {
            return Err(CoreError::validation(
                "vault.path",
                "le chemin du coffre ne peut pas être vide",
            ));
        }
        Ok(())
    }
}
