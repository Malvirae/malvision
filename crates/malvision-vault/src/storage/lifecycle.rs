use std::fs;
use std::path::Path;

use malvision_core::validate_non_empty_name;
use malvision_crypto::{KdfParams, Key256, SecretString, VaultKeyHeader};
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
    }

    /// Enables master-password protection on an unlocked unprotected vault and returns the new KEK.
    pub fn enable_password(
        &mut self,
        new_password: &SecretString,
        kdf_params: KdfParams,
    ) -> VaultResult<Key256> {
        self.require_writable()?;
        let current_key = self.require_unlocked()?.clone();
        let mut updated_header = self.key_header.clone();
        let new_kek = updated_header.enable_password(&current_key, new_password, kdf_params)?;
        self.persist_header_and_session(
            updated_header,
            UnlockedSession {
                vault_key: current_key,
                kek: Some(new_kek.clone()),
            },
        )?;
        Ok(new_kek)
    }

    /// Changes the master password without re-encrypting stored secrets, returning the new KEK.
    pub fn change_password(
        &mut self,
        new_password: &SecretString,
        kdf_params: KdfParams,
    ) -> VaultResult<Key256> {
        self.require_writable()?;
        let current_key = self.require_unlocked()?.clone();
        let mut updated_header = self.key_header.clone();
        let new_kek = updated_header.change_password(&current_key, new_password, kdf_params)?;
        self.persist_header_and_session(
            updated_header,
            UnlockedSession {
                vault_key: current_key,
                kek: Some(new_kek.clone()),
            },
        )?;
        Ok(new_kek)
    }

    /// Removes master-password protection on an unlocked vault.
    pub fn remove_password(&mut self) -> VaultResult<()> {
        self.require_writable()?;
        let current_key = self.require_unlocked()?.clone();
        let mut updated_header = self.key_header.clone();
        updated_header.remove_password(&current_key)?;
        self.persist_header_and_session(
            updated_header,
            UnlockedSession {
                vault_key: current_key,
                kek: None,
            },
        )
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
        self.key_header = serde_json::from_str(&Self::read_meta(&self.conn, META_KEY_HEADER)?)?;
        self.last_seen_revision = self.current_revision()?;
        self.last_seen_data_version = query_data_version(&self.conn)?;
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
