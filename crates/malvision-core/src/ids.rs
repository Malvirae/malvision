use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::{CoreError, CoreResult};

macro_rules! define_uuid_id {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(Uuid);

        impl $name {
            /// Génère un nouvel identifiant UUIDv7 ordonné chronologiquement.
            #[must_use]
            pub fn new() -> Self {
                Self(Uuid::now_v7())
            }

            /// Encapsule un `Uuid` existant.
            #[must_use]
            pub const fn from_uuid(uuid: Uuid) -> Self {
                Self(uuid)
            }

            /// Retourne l'`Uuid` sous-jacent.
            #[must_use]
            pub const fn as_uuid(&self) -> Uuid {
                self.0
            }

            /// Analyse un UUID textuel en identifiant fortement typé.
            pub fn parse(input: &str) -> CoreResult<Self> {
                let trimmed = input.trim();
                Uuid::parse_str(trimmed).map(Self).map_err(|err| CoreError::InvalidUuid {
                    input: input.to_string(),
                    reason: err.to_string(),
                })
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(f)
            }
        }

        impl From<Uuid> for $name {
            fn from(value: Uuid) -> Self {
                Self(value)
            }
        }

        impl From<$name> for Uuid {
            fn from(value: $name) -> Self {
                value.0
            }
        }

        impl FromStr for $name {
            type Err = CoreError;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                Self::parse(s)
            }
        }
    };
}

define_uuid_id!(
    /// Identifiant unique d'un coffre (`Vault`).
    VaultId
);

define_uuid_id!(
    /// Identifiant unique d'un dossier (`Folder`).
    FolderId
);

define_uuid_id!(
    /// Identifiant unique d'une connexion (`Connection`).
    ConnectionId
);

define_uuid_id!(
    /// Identifiant unique d'un identifiant partagé ou personnel (`Credential`).
    CredentialId
);

define_uuid_id!(
    /// Identifiant unique d'un tag (`Tag`).
    TagId
);

define_uuid_id!(
    /// Identifiant unique d'un snippet (`Snippet`).
    SnippetId
);
