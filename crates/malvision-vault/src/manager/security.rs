use malvision_core::{VaultId, VaultProtection};
use malvision_crypto::{KdfParams, LocalKeySealer, SecretString};

use crate::error::{VaultError, VaultResult};
use crate::manager::{VaultManager, VaultStatus, auto_unlock_store};

/// Password/protection transition requested for a vault (removal is permanently forbidden).
#[derive(Debug)]
pub enum VaultSecurityChange {
    Enable {
        new_password: SecretString,
    },
    Change {
        current_password: SecretString,
        new_password: SecretString,
        admin_password: Option<SecretString>,
    },
}

impl VaultManager {
    /// Locks all mounted vaults in memory (both protected and unprotected).
    pub fn lock_all_vaults(&mut self) -> usize {
        let mut locked = 0usize;
        for (&id, store) in &mut self.stores {
            if store.is_unlocked() {
                store.lock();
                self.statuses.insert(id, VaultStatus::Locked);
                locked += 1;
            }
        }
        locked
    }

    /// Locks only unlocked vaults whose local `lock_on_pc_lock` flag is enabled (`Win+L`).
    /// Returns `(locked_count, remaining_unlocked_count)`.
    pub fn lock_vaults_on_pc_lock(&mut self) -> (usize, usize) {
        let targets: Vec<VaultId> = self
            .registry
            .vaults()
            .iter()
            .filter(|v| v.lock_on_pc_lock)
            .map(|v| v.id)
            .collect();
        let mut locked = 0usize;
        for id in targets {
            if let Some(store) = self.stores.get_mut(&id)
                && store.is_unlocked()
            {
                store.lock();
                self.statuses.insert(id, VaultStatus::Locked);
                locked += 1;
            }
        }
        (locked, self.unlocked_vault_count())
    }

    /// Updates the local `lock_on_pc_lock` preference for a registered vault.
    pub fn set_vault_lock_on_pc_lock(&mut self, id: VaultId, enabled: bool) -> VaultResult<()> {
        self.registry.set_lock_on_pc_lock(id, enabled)
    }

    /// Re-opens all locked vaults that are unprotected or have a valid remembered local KEK.
    /// Intended ONLY for startup / initial session restoration — never for post-lock bypass.
    pub fn unlock_all_auto_unlockable(&mut self, sealer: &dyn LocalKeySealer) -> usize {
        let mut unlocked = 0usize;
        let descriptors = self.registry.vaults().to_vec();
        for desc in descriptors {
            if let Some(store) = self.stores.get_mut(&desc.id)
                && !store.is_unlocked()
            {
                let status = auto_unlock_store(store, &desc, &self.registry, sealer);
                if status == VaultStatus::Unlocked {
                    unlocked += 1;
                }
                self.statuses.insert(desc.id, status);
            }
        }
        unlocked
    }

    /// Unlocks ONLY legacy unprotected vaults (`VaultProtection::None`).
    /// Never uses DPAPI to bypass the lock screen for password-protected vaults.
    pub fn unlock_unprotected_vaults(&mut self) -> usize {
        let mut unlocked = 0usize;
        let descriptors = self.registry.vaults().to_vec();
        for desc in descriptors {
            if desc.protection == VaultProtection::None
                && let Some(store) = self.stores.get_mut(&desc.id)
                && !store.is_unlocked()
                && store.unlock_unprotected().is_ok()
            {
                self.statuses.insert(desc.id, VaultStatus::Unlocked);
                unlocked += 1;
            }
        }
        unlocked
    }

    pub fn unlocked_vault_count(&self) -> usize {
        self.statuses
            .values()
            .filter(|s| **s == VaultStatus::Unlocked)
            .count()
    }

    pub fn can_auto_unlock(&self, id: VaultId) -> bool {
        let Some(desc) = self.registry.find_vault(id) else {
            return false;
        };
        if matches!(
            self.statuses.get(&id),
            Some(VaultStatus::MissingFile | VaultStatus::Error(_))
        ) {
            return false;
        }
        desc.protection == VaultProtection::None || self.is_remembered_on_pc(id)
    }

    pub fn is_remembered_on_pc(&self, id: VaultId) -> bool {
        let Some(desc) = self.registry.find_vault(id) else {
            return false;
        };
        desc.protection == VaultProtection::MasterPassword
            && desc.remember_on_this_pc
            && self.registry.has_sealed_kek(id)
    }

    pub fn has_admin_guard(&self, id: VaultId) -> bool {
        self.stores.get(&id).is_some_and(|s| s.has_admin_guard())
    }

    pub fn first_writable_vault_id(&self) -> Option<VaultId> {
        self.registry
            .vaults()
            .iter()
            .find(|v| !v.is_read_only && self.statuses.get(&v.id) == Some(&VaultStatus::Unlocked))
            .map(|v| v.id)
    }

    /// Updates master password protection, enforces cryptographic verification, and updates DPAPI KEK sealing.
    pub fn update_vault_security(
        &mut self,
        id: VaultId,
        change: VaultSecurityChange,
        kdf_params: KdfParams,
        remember_on_this_pc: bool,
        sealer: &dyn LocalKeySealer,
    ) -> VaultResult<()> {
        let store = self
            .stores
            .get_mut(&id)
            .ok_or(VaultError::VaultNotFound(id))?;
        let new_kek = match &change {
            VaultSecurityChange::Enable { new_password } => {
                store.enable_password(new_password, kdf_params)?
            }
            VaultSecurityChange::Change {
                current_password,
                new_password,
                admin_password,
            } => store.change_password(
                current_password,
                new_password,
                admin_password.as_ref(),
                kdf_params,
            )?,
        };
        let next_protection = store.protection();

        let mut desc = self
            .registry
            .find_vault(id)
            .cloned()
            .ok_or(VaultError::VaultNotFound(id))?;
        desc.protection = next_protection;
        desc.remember_on_this_pc = remember_on_this_pc;
        self.registry.upsert_vault(desc)?;

        if remember_on_this_pc {
            self.registry.store_sealed_kek(id, &new_kek, sealer)?;
        } else {
            self.registry.delete_sealed_kek(id)?;
        }
        Ok(())
    }

    /// Independently toggles DPAPI local remembrance for a password-protected vault without changing its password.
    pub fn set_vault_remember_on_pc(
        &mut self,
        id: VaultId,
        remember: bool,
        password: Option<&SecretString>,
        sealer: &dyn LocalKeySealer,
    ) -> VaultResult<()> {
        let store = self.stores.get(&id).ok_or(VaultError::VaultNotFound(id))?;
        if store.protection() != VaultProtection::MasterPassword {
            return Err(VaultError::InvalidState(
                "Définissez d'abord un mot de passe maître sur ce coffre.".into(),
            ));
        }

        if !remember {
            return self
                .registry
                .set_remember_on_this_pc(id, false, None, sealer);
        }

        let kek = if let Some(cached) = store.cached_kek() {
            cached.clone()
        } else if let Some(pw) = password {
            let unlocked = store.key_header().unlock_with_password(pw)?;
            unlocked
                .kek()
                .cloned()
                .ok_or_else(|| VaultError::InvalidState("Clé dérivée indisponible.".into()))?
        } else {
            return Err(VaultError::VaultLocked(id));
        };

        self.registry
            .set_remember_on_this_pc(id, true, Some(&kek), sealer)
    }

    /// Activates or rotates the Admin Guard password on a Shared vault.
    pub fn set_vault_admin_guard(
        &mut self,
        id: VaultId,
        current_master_password: &SecretString,
        current_admin_password: Option<&SecretString>,
        new_admin_password: &SecretString,
        kdf_params: KdfParams,
    ) -> VaultResult<()> {
        let store = self
            .stores
            .get_mut(&id)
            .ok_or(VaultError::VaultNotFound(id))?;
        store.set_admin_guard(
            current_master_password,
            current_admin_password,
            new_admin_password,
            kdf_params,
        )
    }
}
