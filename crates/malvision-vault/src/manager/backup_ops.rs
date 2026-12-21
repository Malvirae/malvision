use std::fs;
use std::path::{Path, PathBuf};

use malvision_core::{VaultId, VaultProtection};
use malvision_crypto::{SecretString, sha256_file};
use uuid::Uuid;

use crate::backup::{
    PRE_IMPORT_BACKUP_KEEP_MIN, create_pre_import_v1_backup_in_dirs, strip_win32_verbatim_prefix,
    validate_authorized_backup_path,
};
use crate::error::{VaultError, VaultResult};
use crate::fs_util::atomic_replace_file;
use crate::manager::{VaultManager, VaultStatus};
use crate::storage::VaultStore;
use crate::v1_importer::{V1ImportReport, import_v1_database};

fn remove_sqlite_sidecars(db_path: &Path) {
    let base = db_path.as_os_str().to_string_lossy();
    let _ = fs::remove_file(PathBuf::from(format!("{base}-wal")));
    let _ = fs::remove_file(PathBuf::from(format!("{base}-shm")));
}

impl VaultManager {
    /// Imports a read-only Malvision v1 database into `target_vault_id` after creating a verified
    /// mandatory pre-import backup inside `<vault_dir>/backups` (or `<data_dir>/backups`).
    pub fn import_v1_into(
        &mut self,
        v1_db_path: &Path,
        target_vault_id: VaultId,
    ) -> VaultResult<V1ImportReport> {
        self.import_v1_into_with_backup_dirs(v1_db_path, target_vault_id, None, None)
    }

    /// Same as `import_v1_into` with overridable backup directories (used in integration tests).
    pub fn import_v1_into_with_backup_dirs(
        &mut self,
        v1_db_path: &Path,
        target_vault_id: VaultId,
        primary_backup_override: Option<&Path>,
        fallback_backup_override: Option<&Path>,
    ) -> VaultResult<V1ImportReport> {
        if !v1_db_path.exists() {
            return Err(VaultError::ImportError(format!(
                "v1 database does not exist: {}",
                v1_db_path.display()
            )));
        }

        let backup_path = {
            let target_store = self.store(target_vault_id)?;
            if !target_store.is_unlocked() {
                return Err(VaultError::VaultLocked(target_vault_id));
            }
            if target_store.is_read_only() {
                return Err(VaultError::VaultReadOnly(target_vault_id));
            }

            let default_primary = target_store
                .path()
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .map(|p| p.join("backups"));
            let default_fallback = self.registry.data_dir().join("backups");

            let primary_dir = primary_backup_override.or(default_primary.as_deref());
            let fallback_dir = fallback_backup_override.unwrap_or(default_fallback.as_path());
            create_pre_import_v1_backup_in_dirs(
                target_store,
                primary_dir,
                fallback_dir,
                PRE_IMPORT_BACKUP_KEEP_MIN,
            )?
        };

        let separate_personal_id = self
            .personal_vault_id
            .filter(|&pid| pid != target_vault_id)
            .filter(|pid| self.stores.get(pid).is_some_and(|s| s.is_unlocked()));

        let mut report = match separate_personal_id {
            None => {
                let target = self.store_mut(target_vault_id)?;
                import_v1_database(v1_db_path, target, None)?
            }
            Some(personal_id) => {
                let mut target = self
                    .stores
                    .remove(&target_vault_id)
                    .ok_or(VaultError::VaultNotFound(target_vault_id))?;
                let mut personal = match self.stores.remove(&personal_id) {
                    Some(p) => p,
                    None => {
                        self.stores.insert(target_vault_id, target);
                        return Err(VaultError::VaultNotFound(personal_id));
                    }
                };

                let result = import_v1_database(v1_db_path, &mut target, Some(&mut personal));
                self.stores.insert(target_vault_id, target);
                self.stores.insert(personal_id, personal);
                result?
            }
        };

        report.backup_path = Some(
            strip_win32_verbatim_prefix(&backup_path)
                .display()
                .to_string(),
        );
        Ok(report)
    }

    /// Safely restores an unlocked writable vault from an authorized `.mvault` backup file.
    pub fn restore_vault_from_backup(
        &mut self,
        vault_id: VaultId,
        backup_path: &Path,
        admin_password: Option<&SecretString>,
    ) -> VaultResult<()> {
        let (target_path, read_only, session, has_admin_guard) = {
            let store = self.store(vault_id)?;
            if !store.is_unlocked() {
                return Err(VaultError::VaultLocked(vault_id));
            }
            if store.is_read_only() {
                return Err(VaultError::VaultReadOnly(vault_id));
            }
            let session = store
                .clone_unlocked_session()
                .ok_or(VaultError::VaultLocked(vault_id))?;
            (
                store.path().to_path_buf(),
                store.is_read_only(),
                session,
                store.has_admin_guard(),
            )
        };

        if has_admin_guard {
            let store = self.store(vault_id)?;
            let valid = admin_password
                .map(|ap| store.key_header().verify_admin_password(ap))
                .transpose()?
                .unwrap_or(false);
            if !valid {
                return Err(VaultError::InvalidState(
                    "Mot de passe Administrateur requis ou incorrect pour restaurer ce coffre."
                        .into(),
                ));
            }
        }

        let canon_backup = validate_authorized_backup_path(
            backup_path,
            std::slice::from_ref(&target_path),
            self.registry.data_dir(),
        )?;

        {
            let mut probe = VaultStore::open(&canon_backup, true)?;
            if probe.vault_id() != vault_id {
                return Err(VaultError::InvalidState(
                    "Cette sauvegarde appartient à un autre coffre.".into(),
                ));
            }
            if probe.protection() == VaultProtection::MasterPassword
                && let Some(kek) = session.kek.as_ref()
            {
                probe.unlock_with_cached_kek(kek)?;
            } else if probe.protection() == VaultProtection::None {
                probe.unlock_unprotected()?;
            }
        }

        let backup_sha = sha256_file(&canon_backup)?;
        let parent = target_path.parent().ok_or_else(|| {
            VaultError::InvalidState("Le chemin du coffre cible n'a pas de dossier parent.".into())
        })?;
        let token = Uuid::now_v7();
        let safety_copy = parent.join(format!(".pre-restore-{token}.tmp"));
        let staging_copy = parent.join(format!(".restoring-{token}.tmp"));

        let live_store = self
            .stores
            .remove(&vault_id)
            .ok_or(VaultError::VaultNotFound(vault_id))?;
        let _ = live_store.checkpoint_and_flush();
        drop(live_store);

        let swap_result = (|| -> VaultResult<VaultStore> {
            fs::copy(&target_path, &safety_copy)?;
            remove_sqlite_sidecars(&target_path);
            fs::copy(&canon_backup, &staging_copy)?;
            let staged_sha = sha256_file(&staging_copy)?;
            if staged_sha != backup_sha {
                return Err(VaultError::InvalidState(
                    "Vérification SHA-256 échouée pendant la restauration.".into(),
                ));
            }
            atomic_replace_file(&staging_copy, &target_path)?;
            let mut reopened = VaultStore::open(&target_path, read_only)?;
            if reopened.protection() == VaultProtection::None {
                reopened.unlock_unprotected()?;
            } else if let Some(kek) = session.kek.as_ref()
                && reopened.unlock_with_cached_kek(kek).is_ok()
            {
            } else {
                reopened.restore_unlocked_session(session.clone());
            }
            Ok(reopened)
        })();

        match swap_result {
            Ok(reopened) => {
                let _ = fs::remove_file(&safety_copy);
                let _ = fs::remove_file(&staging_copy);
                self.stores.insert(vault_id, reopened);
                self.statuses.insert(vault_id, VaultStatus::Unlocked);
                Ok(())
            }
            Err(err) => {
                let _ = fs::remove_file(&staging_copy);
                if safety_copy.exists() {
                    remove_sqlite_sidecars(&target_path);
                    let _ = atomic_replace_file(&safety_copy, &target_path);
                }
                if let Ok(mut fallback_store) = VaultStore::open(&target_path, read_only) {
                    fallback_store.restore_unlocked_session(session);
                    self.stores.insert(vault_id, fallback_store);
                    self.statuses.insert(vault_id, VaultStatus::Unlocked);
                } else {
                    self.statuses
                        .insert(vault_id, VaultStatus::Error(err.to_string()));
                }
                Err(err)
            }
        }
    }
}
