use std::collections::HashSet;

use chrono::Utc;
use malvision_core::{Folder, FolderId, FolderSortMode, validate_non_empty_name};
use rusqlite::{OptionalExtension, Row, params};

use crate::error::{VaultError, VaultResult};
use crate::schema::MAX_ENTITY_NAME_LEN;
use crate::storage::{VaultStore, parse_dt, parse_uuid};

/// Behavior when deleting a folder that still contains child folders or connections.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FolderDeleteMode {
    /// Recursively delete all descendant folders and connections inside this vault.
    DeleteChildren,
    /// Move direct child folders and connections up to the deleted folder's parent.
    PromoteChildrenToParent,
}

impl VaultStore {
    /// Inserts a new folder into this vault.
    pub fn create_folder(&mut self, mut folder: Folder) -> VaultResult<Folder> {
        self.require_writable()?;
        self.require_unlocked()?;
        if folder.vault_id != self.vault_id {
            return Err(VaultError::InvalidState(
                "folder vault_id does not match target store".into(),
            ));
        }
        folder.name = validate_non_empty_name("folder name", &folder.name, MAX_ENTITY_NAME_LEN)?;
        if self.would_create_cycle(folder.id, folder.parent_id)? {
            return Err(VaultError::FolderCycleDetected);
        }

        let parent_str = folder.parent_id.map(|id| id.to_string());
        let sort_mode_str = folder.sort_mode.map(|m| m.as_str());
        let created_str = folder.created_at.to_rfc3339();
        let updated_str = folder.updated_at.to_rfc3339();

        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO folders (id, parent_id, name, icon, color, notes_markdown, sort_order, sort_mode, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                folder.id.to_string(),
                parent_str,
                folder.name,
                folder.icon,
                folder.color,
                folder.notes_markdown,
                folder.sort_order,
                sort_mode_str,
                created_str,
                updated_str,
            ],
        )?;
        let rev = Self::bump_revision_tx(&tx)?;
        tx.commit()?;
        self.record_local_revision(rev)?;
        Ok(folder)
    }

    /// Fetches a single folder by ID within this vault.
    pub fn get_folder(&self, id: FolderId) -> VaultResult<Option<Folder>> {
        self.require_unlocked()?;
        let vault_id = self.vault_id;
        let sort_col = if self.has_folder_sort_mode_col {
            "sort_mode"
        } else {
            "NULL AS sort_mode"
        };
        let sql = format!(
            "SELECT id, parent_id, name, icon, color, notes_markdown, sort_order, {sort_col}, created_at, updated_at
             FROM folders WHERE id = ?1"
        );
        self.conn
            .query_row(&sql, params![id.to_string()], |row| {
                Ok(map_folder_row(row, vault_id))
            })
            .optional()?
            .transpose()
    }

    /// Lists all folders in this vault ordered by `sort_order`, then `name`.
    pub fn list_folders(&self) -> VaultResult<Vec<Folder>> {
        self.require_unlocked()?;
        let vault_id = self.vault_id;
        let sort_col = if self.has_folder_sort_mode_col {
            "sort_mode"
        } else {
            "NULL AS sort_mode"
        };
        let sql = format!(
            "SELECT id, parent_id, name, icon, color, notes_markdown, sort_order, {sort_col}, created_at, updated_at
             FROM folders ORDER BY sort_order ASC, name COLLATE NOCASE ASC"
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map([], |row| Ok(map_folder_row(row, vault_id)))?;
        let mut out = Vec::new();
        for item in rows {
            out.push(item??);
        }
        Ok(out)
    }

    /// Updates an existing folder's metadata or parent (preventing cycles).
    pub fn update_folder(&mut self, mut folder: Folder) -> VaultResult<Folder> {
        self.require_writable()?;
        self.require_unlocked()?;
        if folder.vault_id != self.vault_id {
            return Err(VaultError::InvalidState(
                "folder vault_id does not match target store".into(),
            ));
        }
        folder.name = validate_non_empty_name("folder name", &folder.name, MAX_ENTITY_NAME_LEN)?;
        if self.would_create_cycle(folder.id, folder.parent_id)? {
            return Err(VaultError::FolderCycleDetected);
        }
        folder.updated_at = Utc::now();

        let parent_str = folder.parent_id.map(|id| id.to_string());
        let sort_mode_str = folder.sort_mode.map(|m| m.as_str());
        let updated_str = folder.updated_at.to_rfc3339();

        let tx = self.conn.transaction()?;
        let changed = tx.execute(
            "UPDATE folders SET parent_id = ?2, name = ?3, icon = ?4, color = ?5,
             notes_markdown = ?6, sort_order = ?7, sort_mode = ?8, updated_at = ?9 WHERE id = ?1",
            params![
                folder.id.to_string(),
                parent_str,
                folder.name,
                folder.icon,
                folder.color,
                folder.notes_markdown,
                folder.sort_order,
                sort_mode_str,
                updated_str,
            ],
        )?;
        if changed == 0 {
            return Err(VaultError::EntityNotFound(format!("folder {}", folder.id)));
        }
        let rev = Self::bump_revision_tx(&tx)?;
        tx.commit()?;
        self.record_local_revision(rev)?;
        Ok(folder)
    }

    /// Moves a folder to a new parent and sort order while enforcing cycle safety.
    pub fn move_folder(
        &mut self,
        id: FolderId,
        new_parent_id: Option<FolderId>,
        sort_order: i32,
    ) -> VaultResult<Folder> {
        let mut folder = self
            .get_folder(id)?
            .ok_or_else(|| VaultError::EntityNotFound(format!("folder {id}")))?;
        folder.parent_id = new_parent_id;
        folder.sort_order = sort_order;
        self.update_folder(folder)
    }

    /// Checks whether setting `candidate_parent` on `folder_id` would create a cycle in this vault.
    pub fn would_create_cycle(
        &self,
        folder_id: FolderId,
        candidate_parent: Option<FolderId>,
    ) -> VaultResult<bool> {
        let mut cursor = candidate_parent;
        let mut visited = HashSet::new();
        while let Some(curr) = cursor {
            if curr == folder_id {
                return Ok(true);
            }
            if !visited.insert(curr) {
                return Ok(true);
            }
            let next_raw: Option<Option<String>> = self
                .conn
                .query_row(
                    "SELECT parent_id FROM folders WHERE id = ?1",
                    params![curr.to_string()],
                    |row| row.get(0),
                )
                .optional()?;
            cursor = match next_raw {
                Some(Some(parent_str)) => Some(FolderId::from_uuid(parse_uuid(&parent_str)?)),
                Some(None) | None => None,
            };
        }
        Ok(false)
    }

    /// Deletes a folder either recursively or by promoting its children.
    pub fn delete_folder(&mut self, id: FolderId, mode: FolderDeleteMode) -> VaultResult<()> {
        self.require_writable()?;
        self.require_unlocked()?;
        let target = self
            .get_folder(id)?
            .ok_or_else(|| VaultError::EntityNotFound(format!("folder {id}")))?;

        match mode {
            FolderDeleteMode::PromoteChildrenToParent => {
                let parent_str = target.parent_id.map(|p| p.to_string());
                let now = Utc::now().to_rfc3339();
                let id_str = id.to_string();
                let tx = self.conn.transaction()?;
                tx.execute(
                    "UPDATE folders SET parent_id = ?2, updated_at = ?3 WHERE parent_id = ?1",
                    params![id_str, parent_str, now],
                )?;
                tx.execute(
                    "UPDATE connections SET folder_id = ?2, updated_at = ?3 WHERE folder_id = ?1",
                    params![id_str, parent_str, now],
                )?;
                tx.execute("DELETE FROM folders WHERE id = ?1", params![id_str])?;
                let rev = Self::bump_revision_tx(&tx)?;
                tx.commit()?;
                self.record_local_revision(rev)?;
            }
            FolderDeleteMode::DeleteChildren => {
                let folder_ids = self.collect_subtree_folder_ids(id)?;
                let tx = self.conn.transaction()?;
                for fid in &folder_ids {
                    let fid_str = fid.to_string();
                    tx.execute(
                        "DELETE FROM connection_tags WHERE connection_id IN (SELECT id FROM connections WHERE folder_id = ?1)",
                        params![fid_str],
                    )?;
                    tx.execute(
                        "DELETE FROM recent_connections WHERE connection_id IN (SELECT id FROM connections WHERE folder_id = ?1)",
                        params![fid_str],
                    )?;
                    tx.execute(
                        "DELETE FROM connections WHERE folder_id = ?1",
                        params![fid_str],
                    )?;
                }
                for fid in folder_ids.iter().rev() {
                    tx.execute(
                        "DELETE FROM folders WHERE id = ?1",
                        params![fid.to_string()],
                    )?;
                }
                let rev = Self::bump_revision_tx(&tx)?;
                tx.commit()?;
                self.record_local_revision(rev)?;
            }
        }
        Ok(())
    }

    pub(crate) fn collect_subtree_folder_ids(&self, root: FolderId) -> VaultResult<Vec<FolderId>> {
        let mut queue = vec![root];
        let mut collected = Vec::new();
        let mut seen = HashSet::new();

        while let Some(curr) = queue.pop() {
            if !seen.insert(curr) {
                continue;
            }
            collected.push(curr);
            let mut stmt = self
                .conn
                .prepare("SELECT id FROM folders WHERE parent_id = ?1")?;
            let rows = stmt.query_map(params![curr.to_string()], |row| row.get::<_, String>(0))?;
            for r in rows {
                queue.push(FolderId::from_uuid(parse_uuid(&r?)?));
            }
        }
        Ok(collected)
    }
}

fn map_folder_row(row: &Row<'_>, vault_id: malvision_core::VaultId) -> VaultResult<Folder> {
    let id_str: String = row.get(0)?;
    let parent_raw: Option<String> = row.get(1)?;
    let sort_mode_raw: Option<String> = row.get(7)?;
    let created_raw: String = row.get(8)?;
    let updated_raw: String = row.get(9)?;

    Ok(Folder {
        id: FolderId::from_uuid(parse_uuid(&id_str)?),
        vault_id,
        parent_id: match parent_raw {
            Some(s) => Some(FolderId::from_uuid(parse_uuid(&s)?)),
            None => None,
        },
        name: row.get(2)?,
        icon: row.get(3)?,
        color: row.get(4)?,
        notes_markdown: row.get(5)?,
        sort_order: row.get(6)?,
        sort_mode: sort_mode_raw.and_then(|s| FolderSortMode::parse_str(&s).ok()),
        created_at: parse_dt(&created_raw)?,
        updated_at: parse_dt(&updated_raw)?,
    })
}
