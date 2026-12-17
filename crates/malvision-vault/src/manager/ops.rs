use chrono::{DateTime, Utc};
use malvision_core::{
    Connection, ConnectionId, Credential, CredentialId, Folder, OverrideTarget, PersonalOverride,
    VaultId, VaultKind,
};
use malvision_crypto::SecretString;

use crate::error::{VaultError, VaultResult};
use crate::manager::{EffectiveSecret, SecretSource, VaultManager};
use crate::merger::{
    MergedConnection, MergedWorkspace, SearchFilter, build_merged_workspace,
    filter_merged_workspace,
};

impl VaultManager {
    pub fn create_folder(
        &mut self,
        target_vault_id: VaultId,
        folder: Folder,
    ) -> VaultResult<Folder> {
        self.store_mut(target_vault_id)?.create_folder(folder)
    }

    pub fn create_connection(
        &mut self,
        target_vault_id: VaultId,
        conn: Connection,
        inline_secret: Option<&SecretString>,
    ) -> VaultResult<Connection> {
        self.store_mut(target_vault_id)?
            .create_connection(conn, inline_secret)
    }

    pub fn create_credential(
        &mut self,
        target_vault_id: VaultId,
        cred: Credential,
        secret: Option<&SecretString>,
    ) -> VaultResult<Credential> {
        self.store_mut(target_vault_id)?
            .create_credential(cred, secret)
    }

    /// Writes a `PersonalOverride` strictly into the local Personal vault (never touches Shared vaults).
    pub fn upsert_personal_override(
        &mut self,
        mut ov: PersonalOverride,
    ) -> VaultResult<PersonalOverride> {
        ov.source_vault_id = self.personal_vault_id;
        self.store_mut(self.personal_vault_id)?
            .upsert_personal_override(ov)
    }

    /// Records usage history and `last_connected_at` strictly in the local Personal vault.
    pub fn record_connection_used(
        &mut self,
        conn_id: ConnectionId,
        connected_at: DateTime<Utc>,
    ) -> VaultResult<()> {
        let personal_id = self.personal_vault_id;
        let personal = self.store_mut(personal_id)?;
        personal.record_recent_connection(conn_id, connected_at)?;

        let target = OverrideTarget::Connection(conn_id);
        let mut ov = personal
            .get_personal_override(target)?
            .unwrap_or(PersonalOverride {
                target,
                source_vault_id: personal_id,
                is_favorite: false,
                is_pinned: false,
                override_credential_id: None,
                personal_notes_markdown: None,
                custom_color: None,
                last_connected_at: None,
                updated_at: connected_at,
            });
        ov.last_connected_at = Some(connected_at);
        personal.upsert_personal_override(ov)?;
        Ok(())
    }

    /// Resolves the effective secret following: PersonalOverride > inline secret > shared Credential.
    pub fn resolve_effective_secret(
        &self,
        conn_id: ConnectionId,
    ) -> VaultResult<Option<EffectiveSecret>> {
        let (owner_vault_id, conn_item) = self.find_connection_across_unlocked(conn_id)?;
        let personal = self.store(self.personal_vault_id)?;

        if let Some(ov) = personal.get_personal_override(OverrideTarget::Connection(conn_id))?
            && let Some(override_cred_id) = ov.override_credential_id
            && let Some((cred_vault_id, secret)) =
                self.decrypt_credential_anywhere(override_cred_id)?
        {
            return Ok(Some(EffectiveSecret {
                secret,
                source: SecretSource::PersonalOverride(override_cred_id),
                source_vault_id: cred_vault_id,
            }));
        }

        let owner_store = self.store(owner_vault_id)?;
        if let Some(inline) = owner_store.decrypt_inline_secret(conn_id)? {
            return Ok(Some(EffectiveSecret {
                secret: inline,
                source: SecretSource::ConnectionInline(conn_id),
                source_vault_id: owner_vault_id,
            }));
        }

        if let Some(cred_id) = conn_item.credential_id
            && let Some((cred_vault_id, secret)) = self.decrypt_credential_anywhere(cred_id)?
        {
            return Ok(Some(EffectiveSecret {
                secret,
                source: SecretSource::ConnectionCredential(cred_id),
                source_vault_id: cred_vault_id,
            }));
        }

        Ok(None)
    }

    /// Builds the unified multi-vault workspace snapshot across all unlocked vaults.
    pub fn merged_workspace(&self) -> VaultResult<MergedWorkspace> {
        let unlocked: Vec<&_> = self.stores.values().filter(|s| s.is_unlocked()).collect();
        build_merged_workspace(&unlocked)
    }

    /// Executes an in-memory multi-criteria search across the merged workspace.
    pub fn search(&self, filter: &SearchFilter) -> VaultResult<Vec<MergedConnection>> {
        let ws = self.merged_workspace()?;
        Ok(filter_merged_workspace(&ws, filter)
            .into_iter()
            .cloned()
            .collect())
    }

    /// Polls unlocked Shared vaults for external modifications (colleagues editing SMB `.mvault`).
    pub fn poll_shared_vaults_for_changes(&mut self) -> VaultResult<Vec<VaultId>> {
        let mut changed = Vec::new();
        for (&id, store) in &mut self.stores {
            if store.kind() == VaultKind::Shared && store.has_external_changes()? {
                store.refresh_from_disk()?;
                changed.push(id);
            }
        }
        Ok(changed)
    }

    fn find_connection_across_unlocked(
        &self,
        conn_id: ConnectionId,
    ) -> VaultResult<(VaultId, Connection)> {
        for (&vault_id, store) in &self.stores {
            if !store.is_unlocked() {
                continue;
            }
            if let Some(conn) = store.get_connection(conn_id)? {
                return Ok((vault_id, conn));
            }
        }
        Err(VaultError::EntityNotFound(format!("connection {conn_id}")))
    }

    fn decrypt_credential_anywhere(
        &self,
        cred_id: CredentialId,
    ) -> VaultResult<Option<(VaultId, SecretString)>> {
        for (&vault_id, store) in &self.stores {
            if !store.is_unlocked() {
                continue;
            }
            if store.get_credential(cred_id)?.is_some() {
                let secret = store.decrypt_credential_secret(cred_id)?;
                return Ok(secret.map(|s| (vault_id, s)));
            }
        }
        Ok(None)
    }
}
