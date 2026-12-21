use std::collections::HashMap;

use chrono::{DateTime, Utc};
use malvision_core::{
    Connection, ConnectionId, Credential, CredentialId, Folder, FolderId, OverrideTarget,
    PersonalOverride, Protocol, Snippet, Tag, TagId, VaultId, VaultKind, compare_display_names,
};

use crate::error::VaultResult;
use crate::storage::VaultStore;
use crate::storage::overrides::RecentEntry;

/// Merged view of a folder with provenance, orphan protection, and personal overlay metadata.
#[derive(Debug, Clone)]
pub struct MergedFolder {
    pub folder: Folder,
    pub source_vault_id: VaultId,
    pub source_vault_kind: VaultKind,
    pub is_personal_in_shared: bool,
    pub is_orphaned_parent: bool,
    pub is_favorite: bool,
    pub is_pinned: bool,
    pub personal_notes_markdown: Option<String>,
    pub custom_color: Option<String>,
}

/// Merged view of a connection with provenance, orphan protection, and personal overlay metadata.
#[derive(Debug, Clone)]
pub struct MergedConnection {
    pub connection: Connection,
    pub source_vault_id: VaultId,
    pub source_vault_kind: VaultKind,
    pub is_personal_in_shared: bool,
    pub is_orphaned_parent: bool,
    pub is_favorite: bool,
    pub is_pinned: bool,
    pub override_credential_id: Option<CredentialId>,
    pub personal_notes_markdown: Option<String>,
    pub custom_color: Option<String>,
    pub last_connected_at: Option<DateTime<Utc>>,
    pub tag_names: Vec<String>,
    pub credential_name: Option<String>,
}

/// Unified read-only snapshot across all currently unlocked vaults.
#[derive(Debug, Clone, Default)]
pub struct MergedWorkspace {
    pub folders: Vec<MergedFolder>,
    pub connections: Vec<MergedConnection>,
    pub credentials: Vec<Credential>,
    pub tags: Vec<Tag>,
    pub snippets: Vec<Snippet>,
    pub recent_connections: Vec<RecentEntry>,
}

/// Multi-criteria search filter executed in memory over `MergedWorkspace`.
#[derive(Debug, Clone, Default)]
pub struct SearchFilter {
    pub query: Option<String>,
    pub protocol: Option<Protocol>,
    pub tag_ids: Vec<TagId>,
    pub only_favorites: bool,
    pub vault_kind: Option<VaultKind>,
}

/// Merges all unlocked `VaultStore`s into a single coherent tree with personal overlays and orphan protection.
pub fn build_merged_workspace(stores: &[&VaultStore]) -> VaultResult<MergedWorkspace> {
    let mut raw_folders: Vec<(VaultKind, Folder)> = Vec::new();
    let mut raw_connections: Vec<(VaultKind, Connection)> = Vec::new();
    let mut credentials: Vec<Credential> = Vec::new();
    let mut tags: Vec<Tag> = Vec::new();
    let mut snippets: Vec<Snippet> = Vec::new();
    let mut recent_map: HashMap<ConnectionId, DateTime<Utc>> = HashMap::new();
    let mut folder_overrides: HashMap<FolderId, PersonalOverride> = HashMap::new();
    let mut conn_overrides: HashMap<ConnectionId, PersonalOverride> = HashMap::new();

    for store in stores {
        if !store.is_unlocked() {
            continue;
        }
        let kind = store.kind();
        for f in store.list_folders()? {
            raw_folders.push((kind, f));
        }
        for c in store.list_connections()? {
            raw_connections.push((kind, c));
        }
        credentials.extend(store.list_credentials()?);
        tags.extend(store.list_tags()?);
        snippets.extend(store.list_snippets()?);
        for rec in store.list_recent_connections()? {
            recent_map
                .entry(rec.connection_id)
                .and_modify(|ts| {
                    if rec.connected_at > *ts {
                        *ts = rec.connected_at;
                    }
                })
                .or_insert(rec.connected_at);
        }
        for ov in store.list_personal_overrides()? {
            let map_entry = match ov.target {
                OverrideTarget::Folder(id) => {
                    folder_overrides.entry(id).or_insert_with(|| ov.clone())
                }
                OverrideTarget::Connection(id) => {
                    conn_overrides.entry(id).or_insert_with(|| ov.clone())
                }
            };
            if ov.updated_at > map_entry.updated_at {
                *map_entry = ov;
            }
        }
    }

    let folder_kinds: HashMap<FolderId, VaultKind> = raw_folders
        .iter()
        .map(|(kind, folder)| (folder.id, *kind))
        .collect();
    let tag_names: HashMap<TagId, String> = tags.iter().map(|t| (t.id, t.name.clone())).collect();
    let cred_names: HashMap<CredentialId, String> =
        credentials.iter().map(|c| (c.id, c.name.clone())).collect();

    let mut folders: Vec<MergedFolder> = raw_folders
        .into_iter()
        .map(|(kind, mut folder)| {
            let (is_personal_in_shared, is_orphaned_parent) =
                resolve_parent_state(kind, folder.parent_id, &folder_kinds);
            if is_orphaned_parent {
                folder.parent_id = None;
            }
            let ov = folder_overrides.get(&folder.id);
            MergedFolder {
                source_vault_id: folder.vault_id,
                source_vault_kind: kind,
                is_personal_in_shared,
                is_orphaned_parent,
                is_favorite: ov.is_some_and(|o| o.is_favorite),
                is_pinned: ov.is_some_and(|o| o.is_pinned),
                personal_notes_markdown: ov.and_then(|o| o.personal_notes_markdown.clone()),
                custom_color: ov.and_then(|o| o.custom_color.clone()),
                folder,
            }
        })
        .collect();
    folders.sort_by(|a, b| {
        a.folder
            .sort_order
            .cmp(&b.folder.sort_order)
            .then_with(|| compare_display_names(&a.folder.name, &b.folder.name))
    });

    let mut connections: Vec<MergedConnection> = raw_connections
        .into_iter()
        .map(|(kind, mut connection)| {
            let (is_personal_in_shared, is_orphaned_parent) =
                resolve_parent_state(kind, connection.folder_id, &folder_kinds);
            if is_orphaned_parent {
                connection.folder_id = None;
            }
            let ov = conn_overrides.get(&connection.id);
            let override_credential_id = ov.and_then(|o| o.override_credential_id);
            let effective_cred_id = override_credential_id.or(connection.credential_id);
            let conn_tag_names = connection
                .tags
                .iter()
                .filter_map(|id| tag_names.get(id).cloned())
                .collect();

            let is_fav = ov.is_some_and(|o| o.is_favorite || o.is_pinned);
            MergedConnection {
                source_vault_id: connection.vault_id,
                source_vault_kind: kind,
                is_personal_in_shared,
                is_orphaned_parent,
                is_favorite: is_fav,
                is_pinned: is_fav,
                override_credential_id,
                personal_notes_markdown: ov.and_then(|o| o.personal_notes_markdown.clone()),
                custom_color: ov.and_then(|o| o.custom_color.clone()),
                last_connected_at: ov.and_then(|o| o.last_connected_at),
                tag_names: conn_tag_names,
                credential_name: effective_cred_id.and_then(|id| cred_names.get(&id).cloned()),
                connection,
            }
        })
        .collect();
    connections.sort_by(|a, b| {
        b.connection
            .is_priority
            .cmp(&a.connection.is_priority)
            .then_with(|| compare_display_names(&a.connection.name, &b.connection.name))
    });

    let mut recent_connections: Vec<RecentEntry> = recent_map
        .into_iter()
        .map(|(connection_id, connected_at)| RecentEntry {
            connection_id,
            connected_at,
        })
        .collect();
    recent_connections.sort_by_key(|a| std::cmp::Reverse(a.connected_at));
    recent_connections.truncate(50);

    Ok(MergedWorkspace {
        folders,
        connections,
        credentials,
        tags,
        snippets,
        recent_connections,
    })
}

fn resolve_parent_state(
    entity_kind: VaultKind,
    parent_id: Option<FolderId>,
    known_folders: &HashMap<FolderId, VaultKind>,
) -> (bool, bool) {
    match parent_id {
        None => (false, false),
        Some(pid) => match known_folders.get(&pid) {
            Some(parent_kind) => (
                entity_kind == VaultKind::Personal && *parent_kind == VaultKind::Shared,
                false,
            ),
            None => (false, true),
        },
    }
}

/// Filters merged connections in memory according to `SearchFilter`.
pub fn filter_merged_workspace<'a>(
    ws: &'a MergedWorkspace,
    filter: &SearchFilter,
) -> Vec<&'a MergedConnection> {
    let needle = filter
        .query
        .as_deref()
        .map(str::trim)
        .filter(|q| !q.is_empty())
        .map(str::to_lowercase);

    ws.connections
        .iter()
        .filter(|item| {
            if let Some(proto) = filter.protocol
                && item.connection.protocol != proto
            {
                return false;
            }
            if filter.only_favorites && !item.is_favorite {
                return false;
            }
            if let Some(kind) = filter.vault_kind
                && item.source_vault_kind != kind
            {
                return false;
            }
            if !filter.tag_ids.is_empty()
                && !filter
                    .tag_ids
                    .iter()
                    .all(|req| item.connection.tags.contains(req))
            {
                return false;
            }
            if let Some(ref q) = needle {
                let in_name = item.connection.name.to_lowercase().contains(q);
                let in_host = item.connection.host.to_lowercase().contains(q);
                let in_user = item
                    .connection
                    .username
                    .as_deref()
                    .is_some_and(|u| u.to_lowercase().contains(q));
                let in_notes = item.connection.notes_markdown.to_lowercase().contains(q);
                let in_personal_notes = item
                    .personal_notes_markdown
                    .as_deref()
                    .is_some_and(|n| n.to_lowercase().contains(q));
                let in_tags = item.tag_names.iter().any(|t| t.to_lowercase().contains(q));
                let in_cred = item
                    .credential_name
                    .as_deref()
                    .is_some_and(|c| c.to_lowercase().contains(q));
                if !(in_name
                    || in_host
                    || in_user
                    || in_notes
                    || in_personal_notes
                    || in_tags
                    || in_cred)
                {
                    return false;
                }
            }
            true
        })
        .collect()
}
