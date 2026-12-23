use std::collections::{HashMap, HashSet};

use chrono::Utc;
use malvision_core::{FolderId, FolderSortMode, compare_display_names};
use rusqlite::params;

use crate::error::{VaultError, VaultResult};
use crate::storage::{VaultStore, parse_uuid};

/// Summary returned after applying a recursive sort to a folder subtree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderSortSummary {
    pub folders_updated: usize,
    pub connections_affected: usize,
    pub mode: FolderSortMode,
}

impl VaultStore {
    /// Atomically applies `mode` to `folder_id` and every descendant folder inside this vault.
    ///
    /// Sibling folders, parent folders, and the root level are strictly untouched.
    /// Direct child subfolders inside the subtree also have their integer `sort_order`
    /// recalculated to match `mode` (while `folder_id`'s own `sort_order` relative to its
    /// siblings is preserved).
    pub fn sort_folder_recursive(
        &mut self,
        folder_id: FolderId,
        mode: FolderSortMode,
    ) -> VaultResult<FolderSortSummary> {
        self.require_writable()?;
        self.require_unlocked()?;
        if !self.has_folder_sort_mode_col {
            return Err(VaultError::InvalidState(
                "La colonne sort_mode est absente de ce coffre SQLite.".into(),
            ));
        }

        if self.get_folder(folder_id)?.is_none() {
            return Err(VaultError::EntityNotFound(format!("folder {folder_id}")));
        }

        let subtree_ids = self.collect_subtree_folder_ids(folder_id)?;
        let subtree_set: HashSet<FolderId> = subtree_ids.iter().copied().collect();

        // Collect child metadata for recalculating `sort_order` strictly within `subtree_set`.
        let mut children_by_parent: HashMap<FolderId, Vec<(FolderId, String)>> = HashMap::new();
        {
            let mut stmt = self
                .conn
                .prepare("SELECT id, parent_id, name FROM folders WHERE parent_id IS NOT NULL")?;
            let rows = stmt.query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            })?;
            for item in rows {
                let (id_str, parent_str, name) = item?;
                let child_id = FolderId::from_uuid(parse_uuid(&id_str)?);
                let parent_id = FolderId::from_uuid(parse_uuid(&parent_str)?);
                if subtree_set.contains(&parent_id) && subtree_set.contains(&child_id) {
                    children_by_parent
                        .entry(parent_id)
                        .or_default()
                        .push((child_id, name));
                }
            }
        }

        let mode_str = mode.as_str();
        let now = Utc::now().to_rfc3339();
        let mut connections_affected = 0usize;

        let tx = self.conn.transaction()?;
        for fid in &subtree_ids {
            let fid_str = fid.to_string();
            tx.execute(
                "UPDATE folders SET sort_mode = ?2, updated_at = ?3 WHERE id = ?1",
                params![fid_str, mode_str, now],
            )?;

            if let Some(children) = children_by_parent.get_mut(fid) {
                children.sort_by(|a, b| match mode {
                    FolderSortMode::NameDesc => compare_display_names(&b.1, &a.1),
                    FolderSortMode::NameAsc
                    | FolderSortMode::ProtocolAsc
                    | FolderSortMode::LastConnectedDesc => compare_display_names(&a.1, &b.1),
                });
                for (order, (child_id, _)) in children.iter().enumerate() {
                    let sort_order = i32::try_from(order).unwrap_or(i32::MAX);
                    tx.execute(
                        "UPDATE folders SET sort_order = ?2 WHERE id = ?1",
                        params![child_id.to_string(), sort_order],
                    )?;
                }
            }

            let count: i64 = tx.query_row(
                "SELECT COUNT(*) FROM connections WHERE folder_id = ?1",
                params![fid_str],
                |row| row.get(0),
            )?;
            connections_affected =
                connections_affected.saturating_add(usize::try_from(count).unwrap_or(0));
        }

        let rev = Self::bump_revision_tx(&tx)?;
        tx.commit()?;
        self.record_local_revision(rev)?;

        Ok(FolderSortSummary {
            folders_updated: subtree_ids.len(),
            connections_affected,
            mode,
        })
    }
}
