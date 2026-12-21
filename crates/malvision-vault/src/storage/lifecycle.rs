use std::fs;
use std::path::Path;

use malvision_core::{VaultKind, VaultProtection, validate_non_empty_name};
use malvision_crypto::{
    KdfParams, Key256, MIN_VAULT_PASSWORD_LEN, SecretString, VaultKeyHeader, hash_password_argon2id,
};
use rusqlite::Connection as SqlConnection;
use uuid::Uuid;

use crate::error::{VaultError, VaultResult};
use crate::fs_util::atomic_replace_file;
use crate::schema::MAX_ENTITY_NAME_LEN;
use crate::storage::{
    META_KEY_HEADER, META_REVISION, META_VAULT_NAME, UnlockedSession, VaultStore,
    query_data_version,
};

impl VaultStore {
    pub fn unlock_unprotected(&mut self) -> VaultResult<()> {
        let key = self.key_header.unlock_unprotected()?;
        self.unlocked = Some(UnlockedSession {
            vault_key: key,
            kek: None,
        });
        Ok(())
    }

    pub fn unlock_with_password(&mut self, password: &SecretString) -> VaultResult<()> {
        let unlocked = self.key_header.unlock_with_password(password)?;
        let (vault_key, kek) = unlocked.into_parts();
        self.unlocked = Some(UnlockedSession { vault_key, kek });
        Ok(())
    }

    pub fn unlock_with_cached_kek(&mut self, kek: &Key256) -> VaultResult<()> {
        let key = self.key_header.unlock_with_cached_kek(kek)?;
        self.unlocked = Some(UnlockedSession {
            vault_key: key,
            kek: Some(kek.clone()),
        });
        Ok(())
    }

    pub fn lock(&mut self) {
        self.unlocked = None;
        let _ = self.conn.execute_batch("PRAGMA shrink_memory;");
    }

    /// Enables master-password protection on an unlocked legacy unprotected vault (one-way upgrade).
    pub fn enable_password(
        &mut self,
        new_password: &SecretString,
        kdf_params: KdfParams,
    ) -> VaultResult<Key256> {
        self.require_writable()?;
        if new_password.expose_secret().chars().count() < MIN_VAULT_PASSWORD_LEN {
            return Err(VaultError::InvalidState(
                "Le mot de passe maître doit contenir au moins 8 caractères.".into(),
            ));
        }
        let current_key = self.require_unlocked()?.clone();
        let mut on_disk_header = self.read_header_from_disk()?;
        if on_disk_header.protection != VaultProtection::None {
            return Err(VaultError::InvalidState(
                "Ce coffre est déjà protégé par un mot de passe maître.".into(),
            ));
        }
        let new_kek = on_disk_header.enable_password(&current_key, new_password, kdf_params)?;
        self.persist_header_and_session(
            on_disk_header,
            UnlockedSession {
                vault_key: current_key,
                kek: Some(new_kek.clone()),
            },
        )?;
        Ok(new_kek)
    }

    /// Changes the master password after verifying `current_password` (and `admin_password` if guarded)
    /// directly against the on-disk `.mvault` header. Password removal is strictly forbidden.
    pub fn change_password(
        &mut self,
        current_password: &SecretString,
        new_password: &SecretString,
        admin_password: Option<&SecretString>,
        kdf_params: KdfParams,
    ) -> VaultResult<Key256> {
        self.require_writable()?;
        if new_password.expose_secret().chars().count() < MIN_VAULT_PASSWORD_LEN {
            return Err(VaultError::InvalidState(
                "Impossible de supprimer le mot de passe d'un coffre protégé (minimum 8 caractères requis).".into(),
            ));
        }
        let mut on_disk_header = self.read_header_from_disk()?;
        if on_disk_header.protection != VaultProtection::MasterPassword {
            return Err(VaultError::InvalidState(
                "Ce coffre n'a pas encore de mot de passe maître.".into(),
            ));
        }
        let verified = on_disk_header
            .unlock_with_password(current_password)
            .map_err(|_| VaultError::InvalidState("Mot de passe actuel incorrect.".into()))?;

        if on_disk_header.has_admin_guard() {
            let valid_admin = admin_password
                .map(|ap| on_disk_header.verify_admin_password(ap))
                .transpose()?
                .unwrap_or(false);
            if !valid_admin {
                return Err(VaultError::InvalidState(
                    "Mot de passe Administrateur requis ou incorrect.".into(),
                ));
            }
        }

        let new_kek = on_disk_header.change_password(current_password, new_password, kdf_params)?;
        self.persist_header_and_session(
            on_disk_header,
            UnlockedSession {
                vault_key: verified.vault_key().clone(),
                kek: Some(new_kek.clone()),
            },
        )?;
        Ok(new_kek)
    }

    /// Enables or rotates the Admin Guard password on a password-protected Shared vault.
    pub fn set_admin_guard(
        &mut self,
        current_master_password: &SecretString,
        current_admin_password: Option<&SecretString>,
        new_admin_password: &SecretString,
        kdf_params: KdfParams,
    ) -> VaultResult<()> {
        self.require_writable()?;
        if self.kind != VaultKind::Shared {
            return Err(VaultError::InvalidState(
                "Le verrou Administrateur est réservé aux coffres partagés.".into(),
            ));
        }
        if new_admin_password.expose_secret().chars().count() < MIN_VAULT_PASSWORD_LEN {
            return Err(VaultError::InvalidState(
                "Le mot de passe Administrateur doit contenir au moins 8 caractères.".into(),
            ));
        }
        let mut on_disk_header = self.read_header_from_disk()?;
        if on_disk_header.protection != VaultProtection::MasterPassword {
            return Err(VaultError::InvalidState(
                "Définissez d'abord un mot de passe maître sur ce coffre.".into(),
            ));
        }
        on_disk_header
            .unlock_with_password(current_master_password)
            .map_err(|_| {
                VaultError::InvalidState("Mot de passe maître actuel incorrect.".into())
            })?;

        if on_disk_header.has_admin_guard() {
            let valid_admin = current_admin_password
                .map(|cap| on_disk_header.verify_admin_password(cap))
                .transpose()?
                .unwrap_or(false);
            if !valid_admin {
                return Err(VaultError::InvalidState(
                    "Mot de passe Administrateur actuel requis ou incorrect.".into(),
                ));
            }
        }

        let hash = hash_password_argon2id(new_admin_password, kdf_params)?;
        on_disk_header.set_admin_password_hash(hash);
        let header_json = serde_json::to_string(&on_disk_header)?;
        let tx = self.conn.transaction()?;
        Self::write_meta(&tx, META_KEY_HEADER, &header_json)?;
        let rev = Self::bump_revision_tx(&tx)?;
        tx.commit()?;
        self.key_header = on_disk_header;
        self.record_local_revision(rev)?;
        Ok(())
    }

    /// Renames the vault in `vault_meta`.
    pub fn rename_vault(&mut self, new_name: &str) -> VaultResult<()> {
        self.require_writable()?;
        let clean = validate_non_empty_name("vault name", new_name, MAX_ENTITY_NAME_LEN)?;
        let tx = self.conn.transaction()?;
        Self::write_meta(&tx, META_VAULT_NAME, &clean)?;
        let rev = Self::bump_revision_tx(&tx)?;
        tx.commit()?;
        self.name = clean;
        self.record_local_revision(rev)?;
        Ok(())
    }

    /// Returns the persisted revision counter from `vault_meta`.
    pub fn current_revision(&self) -> VaultResult<u64> {
        let rev_str = Self::read_meta(&self.conn, META_REVISION)?;
        rev_str
            .parse::<u64>()
            .map_err(|e| VaultError::InvalidState(format!("invalid revision: {e}")))
    }

    /// Detects whether another handle or colleague modified the `.mvault` file.
    pub fn has_external_changes(&self) -> VaultResult<bool> {
        let data_version = query_data_version(&self.conn)?;
        let db_revision = self.current_revision()?;
        Ok(data_version != self.last_seen_data_version || db_revision != self.last_seen_revision)
    }

    /// Reloads cached revision, `data_version`, name, and key header from SQLite after external changes.
    pub fn refresh_from_disk(&mut self) -> VaultResult<()> {
        self.name = Self::read_meta(&self.conn, META_VAULT_NAME)?;
        self.key_header = self.read_header_from_disk()?;
        self.last_seen_revision = self.current_revision()?;
        self.last_seen_data_version = query_data_version(&self.conn)?;
        Ok(())
    }

    /// Forces a SQLite WAL truncate checkpoint / flush so on-disk bytes are fully consistent for backup.
    pub fn checkpoint_and_flush(&self) -> VaultResult<()> {
        let (busy, _log, _checkpointed): (i64, i64, i64) =
            self.conn
                .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| {
                    Ok((row.get(0)?, row.get(1)?, row.get(2)?))
                })?;
        if busy != 0 {
            return Err(VaultError::InvalidState(
                "checkpoint SQLite bloqué par un verrou actif".into(),
            ));
        }
        Ok(())
    }

    /// Creates a consistent atomic SQLite backup at `dest`.
    pub fn backup_to(&self, dest: impl AsRef<Path>) -> VaultResult<()> {
        let dest = dest.as_ref();
        let parent = dest.parent().ok_or_else(|| {
            VaultError::InvalidState(format!(
                "backup destination has no parent: {}",
                dest.display()
            ))
        })?;
        fs::create_dir_all(parent)?;

        let file_name = dest
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("backup.mvault");
        let tmp = parent.join(format!(".{file_name}.bak.{}", Uuid::now_v7()));

        let res = (|| -> VaultResult<()> {
            let mut dst_conn = SqlConnection::open(&tmp)?;
            {
                let backup = rusqlite::backup::Backup::new(&self.conn, &mut dst_conn)?;
                backup.run_to_completion(100, std::time::Duration::from_millis(5), None)?;
            }
            drop(dst_conn);
            atomic_replace_file(&tmp, dest)?;
            Ok(())
        })();

        if res.is_err() {
            let _ = fs::remove_file(&tmp);
        }
        res
    }

    fn read_header_from_disk(&self) -> VaultResult<VaultKeyHeader> {
        Ok(serde_json::from_str(&Self::read_meta(
            &self.conn,
            META_KEY_HEADER,
        )?)?)
    }

    fn persist_header_and_session(
        &mut self,
        header: VaultKeyHeader,
        session: UnlockedSession,
    ) -> VaultResult<()> {
        let header_json = serde_json::to_string(&header)?;
        let tx = self.conn.transaction()?;
        Self::write_meta(&tx, META_KEY_HEADER, &header_json)?;
        let rev = Self::bump_revision_tx(&tx)?;
        tx.commit()?;
        self.key_header = header;
        self.unlocked = Some(session);
        self.record_local_revision(rev)?;
        Ok(())
    }
}
