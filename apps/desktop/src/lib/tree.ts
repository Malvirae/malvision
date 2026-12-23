import type {
  FolderSortMode,
  MergedConnection,
  MergedFolder,
  Protocol,
  VaultKind,
} from "../types/models";
import {
  compareConnections,
  compareConnectionsByMode,
  compareFolders,
  compareFoldersByMode,
} from "../utils/sortNames.ts";

export type QuickScopeFilter = "all" | "favorites" | `vault:${string}`;

export interface TreeFilter {
  query: string;
  scope: QuickScopeFilter;
  protocol: Protocol | "all";
}

export interface FolderTreeNode {
  folder: MergedFolder;
  children: FolderTreeNode[];
  connections: MergedConnection[];
  totalConnections: number;
}

function matchesScope(
  sourceVaultId: string,
  sourceVaultKind: VaultKind,
  isFavorite: boolean,
  scope: QuickScopeFilter,
): boolean {
  if (scope === "all") return true;
  if (scope === "favorites") return isFavorite;
  if (scope.startsWith("vault:")) return sourceVaultId === scope.slice(6);
  void sourceVaultKind;
  return true;
}

export function connectionMatchesFilter(
  item: MergedConnection,
  filter: TreeFilter,
): boolean {
  if (
    !matchesScope(
      item.source_vault_id,
      item.source_vault_kind,
      item.is_favorite,
      filter.scope,
    )
  ) {
    return false;
  }
  if (filter.protocol !== "all" && item.connection.protocol !== filter.protocol) return false;

  const q = filter.query.trim().toLowerCase();
  if (!q) return true;
  const tagQuery = q.startsWith("#") ? q.slice(1) : q;

  return (
    item.connection.name.toLowerCase().includes(q) ||
    item.connection.host.toLowerCase().includes(q) ||
    (item.connection.username?.toLowerCase().includes(q) ?? false) ||
    item.connection.notes_markdown.toLowerCase().includes(q) ||
    (item.personal_notes_markdown?.toLowerCase().includes(q) ?? false) ||
    (item.credential_name?.toLowerCase().includes(q) ?? false) ||
    (tagQuery.length > 0 &&
      item.tag_names.some(
        (t) => t.toLowerCase().includes(tagQuery) || `#${t.toLowerCase()}`.includes(q),
      ))
  );
}

export function collectDescendantFolderIds(
  rootFolderId: string,
  folders: MergedFolder[],
): Set<string> {
  const childrenByParent = new Map<string, string[]>();
  for (const f of folders) {
    if (!f.folder.parent_id) continue;
    const list = childrenByParent.get(f.folder.parent_id) ?? [];
    list.push(f.folder.id);
    childrenByParent.set(f.folder.parent_id, list);
  }
  const visited = new Set<string>([rootFolderId]);
  const queue = [rootFolderId];
  while (queue.length > 0) {
    const current = queue.shift();
    if (!current) continue;
    for (const childId of childrenByParent.get(current) ?? []) {
      if (!visited.has(childId)) {
        visited.add(childId);
        queue.push(childId);
      }
    }
  }
  return visited;
}

export function folderHasMatchingDescendant(
  folderId: string,
  nodes: FolderTreeNode[],
): boolean {
  for (const node of nodes) {
    if (node.folder.folder.id === folderId) {
      return node.totalConnections > 0;
    }
    if (folderHasMatchingDescendant(folderId, node.children)) {
      return true;
    }
  }
  return false;
}

export function folderMatchesFilter(
  folder: MergedFolder,
  filter: TreeFilter,
  treeRoots: FolderTreeNode[],
): boolean {
  if (
    !matchesScope(
      folder.source_vault_id,
      folder.source_vault_kind,
      folder.is_favorite,
      filter.scope,
    )
  ) {
    return false;
  }

  const hasSubFilter = filter.protocol !== "all" || filter.query.trim().length > 0;
  if (!hasSubFilter) return true;

  if (folderHasMatchingDescendant(folder.folder.id, treeRoots)) return true;

  const q = filter.query.trim().toLowerCase();
  if (q && filter.protocol === "all") {
    return (
      folder.folder.name.toLowerCase().includes(q) ||
      folder.folder.notes_markdown.toLowerCase().includes(q) ||
      (folder.personal_notes_markdown?.toLowerCase().includes(q) ?? false)
    );
  }
  return false;
}

export function buildWorkspaceTree(
  folders: MergedFolder[],
  connections: MergedConnection[],
  filter: TreeFilter,
): {
  roots: FolderTreeNode[];
  rootPriorityConnections: MergedConnection[];
  rootConnections: MergedConnection[];
} {
  const hasFilter =
    filter.query.trim().length > 0 ||
    filter.scope !== "all" ||
    filter.protocol !== "all";

  const filteredConns = connections.filter((c) => connectionMatchesFilter(c, filter));
  const connsByFolder = new Map<string | null, MergedConnection[]>();
  for (const conn of filteredConns) {
    const key = conn.connection.folder_id;
    const list = connsByFolder.get(key) ?? [];
    list.push(conn);
    connsByFolder.set(key, list);
  }

  const childrenByParent = new Map<string | null, MergedFolder[]>();
  const knownFolderIds = new Set(folders.map((f) => f.folder.id));
  for (const folder of folders) {
    const parentId =
      folder.folder.parent_id && knownFolderIds.has(folder.folder.parent_id)
        ? folder.folder.parent_id
        : null;
    const list = childrenByParent.get(parentId) ?? [];
    list.push(folder);
    childrenByParent.set(parentId, list);
  }

  function assemble(
    parentId: string | null,
    parentSortMode: FolderSortMode | null,
  ): FolderTreeNode[] {
    const children = (childrenByParent.get(parentId) ?? []).slice();
    if (parentId === null) {
      children.sort(compareFolders);
    } else {
      children.sort((a, b) => compareFoldersByMode(a, b, parentSortMode));
    }

    const nodes: FolderTreeNode[] = [];
    for (const folder of children) {
      const ownMode: FolderSortMode | null = folder.folder.sort_mode ?? null;
      const childNodes = assemble(folder.folder.id, ownMode);
      const directConns = (connsByFolder.get(folder.folder.id) ?? [])
        .slice()
        .sort((a, b) => compareConnectionsByMode(a, b, ownMode));
      const total =
        directConns.length + childNodes.reduce((acc, n) => acc + n.totalConnections, 0);
      const nameMatches =
        filter.query.trim().length > 0 &&
        folder.folder.name.toLowerCase().includes(filter.query.trim().toLowerCase());
      const scopeMatches = matchesScope(
        folder.source_vault_id,
        folder.source_vault_kind,
        folder.is_favorite,
        filter.scope,
      );

      if (!hasFilter || total > 0 || (nameMatches && scopeMatches)) {
        nodes.push({
          folder,
          children: childNodes,
          connections: directConns,
          totalConnections: total,
        });
      }
    }
    return nodes;
  }

  const allRootConns = connsByFolder.get(null) ?? [];
  const rootPriorityConnections = allRootConns
    .filter((c) => c.connection.is_priority)
    .slice()
    .sort(compareConnections);
  const rootConnections = allRootConns
    .filter((c) => !c.connection.is_priority)
    .slice()
    .sort(compareConnections);

  return {
    roots: assemble(null, null),
    rootPriorityConnections,
    rootConnections,
  };
}

export function formatRelativeTime(iso: string | null): string {
  if (!iso) return "Jamais";
  const diffMs = Date.now() - new Date(iso).getTime();
  const mins = Math.floor(diffMs / 60_000);
  if (mins < 1) return "À l'instant";
  if (mins < 60) return `Il y a ${mins} min`;
  const hours = Math.floor(mins / 60);
  if (hours < 24) return `Il y a ${hours} h`;
  const days = Math.floor(hours / 24);
  return `Il y a ${days} j`;
}

export function vaultKindLabel(kind: VaultKind): string {
  return kind === "shared" ? "Partagé" : "Perso";
}
