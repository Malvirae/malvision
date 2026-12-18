use std::collections::HashMap;

use chrono::Utc;
use malvision_core::{Connection, ConnectionId, FolderId, Tag, TagId, VaultId};
use malvision_crypto::SecretString;

use crate::error::{VaultError, VaultResult};
use crate::manager::VaultManager;

struct ExtractedConnectionBundle {
    conn: Connection,
    inline_secret: Option<SecretString>,
    tags: Vec<(String, String)>,
}

impl VaultManager {
    /// Moves a connection (including encrypted inline secret & tags) to another unlocked writable vault.
    /// Keeps the same `ConnectionId` so personal overlays and recents remain attached.
    pub fn move_connection_to_vault(
        &mut self,
        connection_id: ConnectionId,
        target_vault_id: VaultId,
        target_folder_id: Option<FolderId>,
    ) -> VaultResult<Connection> {
        let source_vault_id = self.find_connection_vault(connection_id)?;
        if source_vault_id == target_vault_id {
            return self
                .store_mut(source_vault_id)?
                .move_connection(connection_id, target_folder_id);
        }

        {
            let src = self.store(source_vault_id)?;
            if !src.is_unlocked() {
                return Err(VaultError::VaultLocked(source_vault_id));
            }
            if src.is_read_only() {
                return Err(VaultError::VaultReadOnly(source_vault_id));
            }
            let dst = self.store(target_vault_id)?;
            if !dst.is_unlocked() {
                return Err(VaultError::VaultLocked(target_vault_id));
            }
            if dst.is_read_only() {
                return Err(VaultError::VaultReadOnly(target_vault_id));
            }
        }

        let bundle = self.extract_connection_bundle(source_vault_id, connection_id)?;

        let credential_id =
            self.filter_accessible_credential(bundle.conn.credential_id, target_vault_id)?;
        let target_store = self.store_mut(target_vault_id)?;
        let mapped_tags = ensure_target_tags(target_store, target_vault_id, &bundle.tags)?;

        let moved = Connection {
            id: connection_id,
            vault_id: target_vault_id,
            folder_id: target_folder_id,
            credential_id,
            tags: mapped_tags,
            updated_at: Utc::now(),
            ..bundle.conn
        };

        let created = target_store.create_connection(moved, bundle.inline_secret.as_ref())?;
        self.store_mut(source_vault_id)?
            .delete_connection(connection_id)?;
        Ok(created)
    }

    /// Duplicates a connection (with a fresh `ConnectionId`, re-encrypted inline secret & cloned tags)
    /// into another unlocked writable vault without removing the original.
    pub fn duplicate_connection_to_vault(
        &mut self,
        connection_id: ConnectionId,
        target_vault_id: VaultId,
        target_folder_id: Option<FolderId>,
    ) -> VaultResult<Connection> {
        let source_vault_id = self.find_connection_vault(connection_id)?;
        if source_vault_id == target_vault_id {
            let store = self.store_mut(source_vault_id)?;
            let mut copy = store.duplicate_connection(connection_id, None)?;
            if copy.folder_id != target_folder_id {
                copy = store.move_connection(copy.id, target_folder_id)?;
            }
            return Ok(copy);
        }

        {
            let src = self.store(source_vault_id)?;
            if !src.is_unlocked() {
                return Err(VaultError::VaultLocked(source_vault_id));
            }
            let dst = self.store(target_vault_id)?;
            if !dst.is_unlocked() {
                return Err(VaultError::VaultLocked(target_vault_id));
            }
            if dst.is_read_only() {
                return Err(VaultError::VaultReadOnly(target_vault_id));
            }
        }

        let bundle = self.extract_connection_bundle(source_vault_id, connection_id)?;
        let credential_id =
            self.filter_accessible_credential(bundle.conn.credential_id, target_vault_id)?;

        let target_store = self.store_mut(target_vault_id)?;
        let mapped_tags = ensure_target_tags(target_store, target_vault_id, &bundle.tags)?;

        let now = Utc::now();
        let duplicated = Connection {
            id: ConnectionId::new(),
            vault_id: target_vault_id,
            folder_id: target_folder_id,
            credential_id,
            tags: mapped_tags,
            created_at: now,
            updated_at: now,
            ..bundle.conn
        };

        target_store.create_connection(duplicated, bundle.inline_secret.as_ref())
    }

    fn extract_connection_bundle(
        &self,
        source_vault_id: VaultId,
        connection_id: ConnectionId,
    ) -> VaultResult<ExtractedConnectionBundle> {
        let src = self.store(source_vault_id)?;
        let conn = src
            .get_connection(connection_id)?
            .ok_or_else(|| VaultError::EntityNotFound(format!("connection {connection_id}")))?;
        let inline_secret = src.decrypt_inline_secret(connection_id)?;
        let tag_map: HashMap<TagId, (String, String)> = src
            .list_tags()?
            .into_iter()
            .map(|t| (t.id, (t.name, t.color)))
            .collect();
        let tags = conn
            .tags
            .iter()
            .filter_map(|id| tag_map.get(id).cloned())
            .collect();
        Ok(ExtractedConnectionBundle {
            conn,
            inline_secret,
            tags,
        })
    }

    fn filter_accessible_credential(
        &self,
        credential_id: Option<malvision_core::CredentialId>,
        target_vault_id: VaultId,
    ) -> VaultResult<Option<malvision_core::CredentialId>> {
        let Some(cid) = credential_id else {
            return Ok(None);
        };
        let owner = self.find_credential_vault(cid).ok();
        if owner == Some(target_vault_id)
            || (self.personal_vault_id.is_some() && owner == self.personal_vault_id)
        {
            Ok(Some(cid))
        } else {
            Ok(None)
        }
    }
}

fn ensure_target_tags(
    target_store: &mut crate::storage::VaultStore,
    target_vault_id: VaultId,
    source_tags: &[(String, String)],
) -> VaultResult<Vec<TagId>> {
    let existing = target_store.list_tags()?;
    let mut by_lower: HashMap<String, TagId> = existing
        .into_iter()
        .map(|t| (t.name.to_lowercase(), t.id))
        .collect();
    let mut out = Vec::with_capacity(source_tags.len());
    for (name, color) in source_tags {
        let key = name.to_lowercase();
        if let Some(&id) = by_lower.get(&key) {
            out.push(id);
        } else {
            let id = TagId::new();
            target_store.upsert_tag(Tag {
                id,
                vault_id: target_vault_id,
                name: name.clone(),
                color: color.clone(),
            })?;
            by_lower.insert(key, id);
            out.push(id);
        }
    }
    Ok(out)
}
