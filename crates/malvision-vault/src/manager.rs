use std::collections::HashMap;
use std::path::Path;

use malvision_core::{VaultDescriptor, VaultId, VaultKind, VaultProtection};
use malvision_crypto::{KdfParams, LocalKeySealer, SecretString};

use crate::error::{VaultError, VaultResult};
use crate::registry::AppVaultRegistry;
use crate::storage::VaultStore;

mod backup_ops;
mod ops;
mod security;
mod transfer;

pub use security::VaultSecurityChange;

/// Runtime open/lock status of a registered vault.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VaultStatus {
    Unlocked,
    Locked,
    MissingFile,
    Error(String),
}

/// Origin of a resolved effective connection secret.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecretSource {
    PersonalOverride(malvision_core::CredentialId),
    ConnectionInline(malvision_core::ConnectionId),
    ConnectionCredential(malvision_core::CredentialId),
}

/// Decrypted secret ready for protocol injection together with its provenance.
#[derive(Debug)]
pub struct EffectiveSecret {
    pub secret: SecretString,
    pub source: SecretSource,
    pub source_vault_id: VaultId,
}

/// Multi-vault coordinator managing Personal + Shared vaults, overlays, and secret resolution.
pub struct VaultManager {
    pub(crate) registry: AppVaultRegistry,
    pub(crate) stores: HashMap<VaultId, VaultStore>,
    pub(crate) statuses: HashMap<VaultId, VaultStatus>,
    pub(crate) personal_vault_id: Option<VaultId>,
}

impl VaultManager {
    /// Loads the registry from `data_dir`, ensures a local Personal vault exists, and auto-unlocks vaults.
    pub fn initialize(
        data_dir: impl AsRef<Path>,
        sealer: &dyn LocalKeySealer,
    ) -> VaultResult<Self> {
        Self::initialize_with_options(data_dir, sealer, true)
    }

    /// Loads the registry for the desktop shell without auto-creating a Personal vault on a fresh install.
    pub fn initialize_desktop(
        data_dir: impl AsRef<Path>,
        sealer: &dyn LocalKeySealer,
    ) -> VaultResult<Self> {
        Self::initialize_with_options(data_dir, sealer, false)
    }

    fn initialize_with_options(
        data_dir: impl AsRef<Path>,
        sealer: &dyn LocalKeySealer,
        auto_create_personal: bool,
    ) -> VaultResult<Self> {
        let mut registry = AppVaultRegistry::load_or_init_in(data_dir)?;
        let mut stores = HashMap::new();
        let mut statuses = HashMap::new();

        let existing_personal_id = registry
            .vaults()
            .iter()
            .find(|v| v.kind == VaultKind::Personal)
            .map(|v| v.id);

        let personal_vault_id = match existing_personal_id {
            Some(id) => Some(id),
            None if auto_create_personal => {
                let personal_path = registry.default_personal_vault_path();
                let store = if personal_path.exists() {
                    VaultStore::open(&personal_path, false)?
                } else {
                    VaultStore::create_unprotected(
                        &personal_path,
                        "Personnel",
                        VaultKind::Personal,
                    )?
                };
                let desc = VaultDescriptor {
                    id: store.vault_id(),
                    name: store.name().to_string(),
                    path: personal_path,
                    kind: VaultKind::Personal,
                    protection: store.protection(),
                    remember_on_this_pc: false,
                    lock_on_pc_lock: true,
                    is_read_only: false,
                    color: None,
                };
                let id = desc.id;
                registry.upsert_vault(desc)?;
                if registry.active_vault_id().is_none() {
                    registry.set_active_vault_id(Some(id))?;
                }
                stores.insert(id, store);
                statuses.insert(id, VaultStatus::Unlocked);
                Some(id)
            }
            None => None,
        };

        let descriptors = registry.vaults().to_vec();
        for desc in descriptors {
            if stores.contains_key(&desc.id) {
                continue;
            }
            if !desc.path.exists() {
                statuses.insert(desc.id, VaultStatus::MissingFile);
                continue;
            }
            match VaultStore::open(&desc.path, desc.is_read_only) {
                Ok(mut store) => {
                    let status = auto_unlock_store(&mut store, &desc, &registry, sealer);
                    stores.insert(desc.id, store);
                    statuses.insert(desc.id, status);
                }
                Err(e) => {
                    statuses.insert(desc.id, VaultStatus::Error(e.to_string()));
                }
            }
        }

        if let Some(pid) = personal_vault_id
            && let Some(p_store) = stores.get_mut(&pid)
            && !p_store.is_unlocked()
            && p_store.protection() == VaultProtection::None
            && p_store.unlock_unprotected().is_ok()
        {
            statuses.insert(pid, VaultStatus::Unlocked);
        }

        Ok(Self {
            registry,
            stores,
            statuses,
            personal_vault_id,
        })
    }

    pub fn personal_vault_id(&self) -> Option<VaultId> {
        self.personal_vault_id
    }

    pub fn registry(&self) -> &AppVaultRegistry {
        &self.registry
    }

    pub fn status(&self, id: VaultId) -> Option<&VaultStatus> {
        self.statuses.get(&id)
    }

    pub fn statuses(&self) -> &HashMap<VaultId, VaultStatus> {
        &self.statuses
    }

    pub fn store(&self, id: VaultId) -> VaultResult<&VaultStore> {
        self.stores.get(&id).ok_or(VaultError::VaultNotFound(id))
    }

    pub fn store_mut(&mut self, id: VaultId) -> VaultResult<&mut VaultStore> {
        self.stores
            .get_mut(&id)
            .ok_or(VaultError::VaultNotFound(id))
    }

    /// Creates and registers a new vault file (Shared or additional vault), sealing its KEK if requested.
    #[allow(clippy::too_many_arguments)]
    pub fn register_and_create_vault(
        &mut self,
        path: impl AsRef<Path>,
        name: impl Into<String>,
        kind: VaultKind,
        password: Option<&SecretString>,
        kdf_params: KdfParams,
        remember_on_this_pc: bool,
        color: Option<String>,
        sealer: &dyn LocalKeySealer,
    ) -> VaultResult<VaultId> {
        self.register_and_create_vault_with_admin(
            path,
            name,
            kind,
            password,
            None,
            kdf_params,
            remember_on_this_pc,
            color,
            sealer,
        )
    }

    /// Creates and registers a new vault with an optional Argon2id Admin Guard password (Shared vaults).
    #[allow(clippy::too_many_arguments)]
    pub fn register_and_create_vault_with_admin(
        &mut self,
        path: impl AsRef<Path>,
        name: impl Into<String>,
        kind: VaultKind,
        password: Option<&SecretString>,
        admin_password: Option<&SecretString>,
        kdf_params: KdfParams,
        remember_on_this_pc: bool,
        color: Option<String>,
        sealer: &dyn LocalKeySealer,
    ) -> VaultResult<VaultId> {
        let path_ref = path.as_ref();
        let store = match password {
            Some(pw) => {
                let admin_hash = match admin_password {
                    Some(ap) if !ap.is_empty() => {
                        if kind != VaultKind::Shared {
                            return Err(VaultError::InvalidState(
                                "Le verrou Administrateur est réservé aux coffres partagés.".into(),
                            ));
                        }
                        if ap.expose_secret().chars().count()
                            < malvision_crypto::MIN_VAULT_PASSWORD_LEN
                        {
                            return Err(VaultError::InvalidState(
                                "Le mot de passe Administrateur doit contenir au moins 8 caractères.".into(),
                            ));
                        }
                        Some(malvision_crypto::hash_password_argon2id(ap, kdf_params)?)
                    }
                    _ => None,
                };
                VaultStore::create_with_password_and_admin(
                    path_ref, name, kind, pw, admin_hash, kdf_params,
                )?
            }
            None => VaultStore::create_unprotected(path_ref, name, kind)?,
        };
        let id = store.vault_id();
        let desc = VaultDescriptor {
            id,
            name: store.name().to_string(),
            path: path_ref.to_path_buf(),
            kind,
            protection: store.protection(),
            remember_on_this_pc: password.is_some() && remember_on_this_pc,
            lock_on_pc_lock: true,
            is_read_only: false,
            color,
        };
        self.registry.upsert_vault(desc)?;
        if remember_on_this_pc && let Some(kek) = store.cached_kek() {
            self.registry.store_sealed_kek(id, kek, sealer)?;
        }
        if kind == VaultKind::Personal && self.personal_vault_id.is_none() {
            self.personal_vault_id = Some(id);
        }
        self.stores.insert(id, store);
        self.statuses.insert(id, VaultStatus::Unlocked);
        Ok(id)
    }

    /// Registers an existing `.mvault` file and attempts auto-unlock if unprotected or sealed.
    pub fn register_existing_vault(
        &mut self,
        path: impl AsRef<Path>,
        read_only: bool,
        remember_on_this_pc: bool,
        color: Option<String>,
        sealer: &dyn LocalKeySealer,
    ) -> VaultResult<VaultId> {
        let path_ref = path.as_ref();
        let mut store = VaultStore::open(path_ref, read_only)?;
        let id = store.vault_id();
        let kind = store.kind();
        let desc = VaultDescriptor {
            id,
            name: store.name().to_string(),
            path: path_ref.to_path_buf(),
            kind,
            protection: store.protection(),
            remember_on_this_pc,
            lock_on_pc_lock: true,
            is_read_only: read_only,
            color,
        };
        let status = auto_unlock_store(&mut store, &desc, &self.registry, sealer);
        self.registry.upsert_vault(desc)?;
        if kind == VaultKind::Personal && self.personal_vault_id.is_none() {
            self.personal_vault_id = Some(id);
        }
        self.stores.insert(id, store);
        self.statuses.insert(id, status);
        Ok(id)
    }

    /// Unlocks a locked vault using its master password and optionally caches its KEK via DPAPI.
    pub fn unlock_vault_with_password(
        &mut self,
        id: VaultId,
        password: &SecretString,
        remember_on_this_pc: bool,
        sealer: &dyn LocalKeySealer,
    ) -> VaultResult<()> {
        let store = self
            .stores
            .get_mut(&id)
            .ok_or(VaultError::VaultNotFound(id))?;
        store.unlock_with_password(password)?;
        let kek = store.cached_kek().cloned();
        self.registry
            .set_remember_on_this_pc(id, remember_on_this_pc, kek.as_ref(), sealer)?;
        self.statuses.insert(id, VaultStatus::Unlocked);
        Ok(())
    }

    /// Locks a mounted vault in memory.
    pub fn lock_vault(&mut self, id: VaultId) -> VaultResult<()> {
        let store = self
            .stores
            .get_mut(&id)
            .ok_or(VaultError::VaultNotFound(id))?;
        store.lock();
        self.statuses.insert(id, VaultStatus::Locked);
        Ok(())
    }

    /// Unregisters a vault and deletes any cached KEK.
    pub fn remove_vault(&mut self, id: VaultId) -> VaultResult<()> {
        self.registry.remove_vault(id)?;
        self.stores.remove(&id);
        self.statuses.remove(&id);
        if self.personal_vault_id == Some(id) {
            self.personal_vault_id = self
                .registry
                .vaults()
                .iter()
                .find(|v| v.kind == VaultKind::Personal)
                .map(|v| v.id);
        }
        Ok(())
    }
}

pub(crate) fn auto_unlock_store(
    store: &mut VaultStore,
    desc: &VaultDescriptor,
    registry: &AppVaultRegistry,
    sealer: &dyn LocalKeySealer,
) -> VaultStatus {
    match store.protection() {
        VaultProtection::None => match store.unlock_unprotected() {
            Ok(()) => VaultStatus::Unlocked,
            Err(e) => VaultStatus::Error(e.to_string()),
        },
        VaultProtection::MasterPassword => {
            if !desc.remember_on_this_pc {
                return VaultStatus::Locked;
            }
            match registry.load_sealed_kek(desc.id, sealer) {
                Ok(Some(kek)) => {
                    if store.unlock_with_cached_kek(&kek).is_ok() {
                        VaultStatus::Unlocked
                    } else {
                        let _ = registry.delete_sealed_kek(desc.id);
                        VaultStatus::Locked
                    }
                }
                Ok(None) => VaultStatus::Locked,
                Err(_) => {
                    let _ = registry.delete_sealed_kek(desc.id);
                    VaultStatus::Locked
                }
            }
        }
    }
}
