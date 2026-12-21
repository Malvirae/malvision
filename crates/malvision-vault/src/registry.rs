use std::fs;
use std::path::{Path, PathBuf};

use malvision_core::{VaultDescriptor, VaultId};
use malvision_crypto::{Key256, LocalKeySealer};
use serde::{Deserialize, Serialize};

use crate::error::{VaultError, VaultResult};
use crate::fs_util::{atomic_write_file, default_v2_data_dir};

const REGISTRY_FILE_NAME: &str = "vaults.json";
const SEALED_KEYS_DIR: &str = "sealed_keys";
const PERSONAL_VAULT_FILE: &str = "personal.mvault";

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct RegistryData {
    active_vault_id: Option<VaultId>,
    onboarding_completed: bool,
    vaults: Vec<VaultDescriptor>,
}

/// Persistent local registry of known vaults and locally sealed KEKs under `%LOCALAPPDATA%\MalvisionV2\`.
pub struct AppVaultRegistry {
    data_dir: PathBuf,
    data: RegistryData,
}

impl AppVaultRegistry {
    /// Loads or initializes the registry in the default `%LOCALAPPDATA%\MalvisionV2\` directory.
    pub fn load_or_init_default() -> VaultResult<Self> {
        let dir = default_v2_data_dir()?;
        Self::load_or_init_in(dir)
    }

    /// Loads or initializes the registry in a specific directory (useful for isolated tests).
    pub fn load_or_init_in(data_dir: impl AsRef<Path>) -> VaultResult<Self> {
        let dir = data_dir.as_ref().to_path_buf();
        fs::create_dir_all(&dir)?;

        let reg_path = dir.join(REGISTRY_FILE_NAME);
        let data = if reg_path.exists() {
            let raw = fs::read(&reg_path)?;
            serde_json::from_slice(&raw)?
        } else {
            let empty = RegistryData::default();
            let serialized = serde_json::to_vec_pretty(&empty)?;
            atomic_write_file(&reg_path, &serialized)?;
            empty
        };

        Ok(Self {
            data_dir: dir,
            data,
        })
    }

    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    pub fn default_personal_vault_path(&self) -> PathBuf {
        self.data_dir.join(PERSONAL_VAULT_FILE)
    }

    pub fn vaults(&self) -> &[VaultDescriptor] {
        &self.data.vaults
    }

    pub fn find_vault(&self, id: VaultId) -> Option<&VaultDescriptor> {
        self.data.vaults.iter().find(|v| v.id == id)
    }

    pub fn active_vault_id(&self) -> Option<VaultId> {
        self.data.active_vault_id
    }

    pub fn onboarding_completed(&self) -> bool {
        self.data.onboarding_completed
    }

    pub fn set_onboarding_completed(&mut self, completed: bool) -> VaultResult<()> {
        self.data.onboarding_completed = completed;
        self.save()
    }

    pub fn set_active_vault_id(&mut self, id: Option<VaultId>) -> VaultResult<()> {
        if let Some(target) = id
            && self.find_vault(target).is_none()
        {
            return Err(VaultError::VaultNotFound(target));
        }
        self.data.active_vault_id = id;
        self.save()
    }

    /// Adds or updates a vault descriptor and persists `vaults.json` atomically.
    pub fn upsert_vault(&mut self, descriptor: VaultDescriptor) -> VaultResult<()> {
        if let Some(existing) = self.data.vaults.iter_mut().find(|v| v.id == descriptor.id) {
            *existing = descriptor;
        } else {
            self.data.vaults.push(descriptor);
        }
        self.save()
    }

    /// Removes a vault descriptor and deletes any locally sealed KEK for it.
    pub fn remove_vault(&mut self, id: VaultId) -> VaultResult<()> {
        let before = self.data.vaults.len();
        self.data.vaults.retain(|v| v.id != id);
        if self.data.vaults.len() == before {
            return Err(VaultError::VaultNotFound(id));
        }
        if self.data.active_vault_id == Some(id) {
            self.data.active_vault_id = self.data.vaults.first().map(|v| v.id);
        }
        self.delete_sealed_kek(id)?;
        self.save()
    }

    /// Updates `remember_on_this_pc` and seals or erases the local KEK accordingly.
    pub fn set_remember_on_this_pc(
        &mut self,
        id: VaultId,
        remember: bool,
        kek: Option<&Key256>,
        sealer: &dyn LocalKeySealer,
    ) -> VaultResult<()> {
        {
            let desc = self
                .data
                .vaults
                .iter_mut()
                .find(|v| v.id == id)
                .ok_or(VaultError::VaultNotFound(id))?;
            desc.remember_on_this_pc = remember;
        }

        if remember {
            if let Some(k) = kek {
                self.store_sealed_kek(id, k, sealer)?;
            }
        } else {
            self.delete_sealed_kek(id)?;
        }

        self.save()
    }

    /// Updates local preference controlling whether this vault locks on Windows session lock (`Win+L`).
    pub fn set_lock_on_pc_lock(&mut self, id: VaultId, enabled: bool) -> VaultResult<()> {
        let desc = self
            .data
            .vaults
            .iter_mut()
            .find(|v| v.id == id)
            .ok_or(VaultError::VaultNotFound(id))?;
        desc.lock_on_pc_lock = enabled;
        self.save()
    }

    /// Seals and persists a vault's KEK under `sealed_keys/<vault_id>.seal`.
    pub fn store_sealed_kek(
        &self,
        vault_id: VaultId,
        kek: &Key256,
        sealer: &dyn LocalKeySealer,
    ) -> VaultResult<()> {
        let sealed = sealer.seal(kek.as_bytes(), vault_id.as_uuid().as_bytes())?;
        atomic_write_file(&self.sealed_key_path(vault_id), &sealed)
    }

    /// Loads and unseals a previously cached KEK if one exists on disk.
    pub fn load_sealed_kek(
        &self,
        vault_id: VaultId,
        sealer: &dyn LocalKeySealer,
    ) -> VaultResult<Option<Key256>> {
        let path = self.sealed_key_path(vault_id);
        if !path.exists() {
            return Ok(None);
        }
        let blob = fs::read(&path)?;
        let secret = sealer.unseal(&blob, vault_id.as_uuid().as_bytes())?;
        let kek = Key256::try_from_slice(secret.as_bytes())?;
        Ok(Some(kek))
    }

    /// Returns `true` if a sealed KEK file currently exists locally for `vault_id`.
    pub fn has_sealed_kek(&self, vault_id: VaultId) -> bool {
        self.sealed_key_path(vault_id).exists()
    }

    /// Deletes any cached sealed KEK for `vault_id`.
    pub fn delete_sealed_kek(&self, vault_id: VaultId) -> VaultResult<()> {
        let path = self.sealed_key_path(vault_id);
        if path.exists() {
            fs::remove_file(path)?;
        }
        Ok(())
    }

    pub fn save(&self) -> VaultResult<()> {
        let bytes = serde_json::to_vec_pretty(&self.data)?;
        atomic_write_file(&self.data_dir.join(REGISTRY_FILE_NAME), &bytes)
    }

    fn sealed_key_path(&self, vault_id: VaultId) -> PathBuf {
        self.data_dir
            .join(SEALED_KEYS_DIR)
            .join(format!("{vault_id}.seal"))
    }
}
