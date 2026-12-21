import { useState, type DragEvent } from "react";
import type { FolderTreeNode } from "../../lib/tree";
import type { HostProbeResult, MergedConnection, MergedFolder } from "../../types/models";
import { ConnectionTreeRow, TreeNode, type DragPayload } from "./TreeNode";

interface SidebarTreeProps {
  roots: FolderTreeNode[];
  rootPriorityConnections: MergedConnection[];
  rootConnections: MergedConnection[];
  expandedIds: Set<string>;
  probeStatuses: Map<string, HostProbeResult>;
  selectedConnectionId: string | null;
  selectedFolderId: string | null;
  onToggleExpand: (folderId: string) => void;
  onSelectFolder: (folderId: string | null) => void;
  onSelectConnection: (connId: string) => void;
  onLaunchConnection: (item: MergedConnection) => void;
  onContextMenuFolder: (folder: MergedFolder, x: number, y: number) => void;
  onContextMenuConnection: (conn: MergedConnection, x: number, y: number) => void;
  onMoveItem: (payload: DragPayload, targetFolderId: string | null) => void;
}

export function SidebarTree({
  roots,
  rootPriorityConnections,
  rootConnections,
  expandedIds,
  probeStatuses,
  selectedConnectionId,
  selectedFolderId,
  onToggleExpand,
  onSelectFolder,
  onSelectConnection,
  onLaunchConnection,
  onContextMenuFolder,
  onContextMenuConnection,
  onMoveItem,
}: SidebarTreeProps) {
  const [rootDragOver, setRootDragOver] = useState(false);

  const handleRootDrop = (e: DragEvent) => {
    e.preventDefault();
    setRootDragOver(false);
    const raw = e.dataTransfer.getData("application/x-malvision-drag");
    if (!raw) return;
    try {
      const payload = JSON.parse(raw) as DragPayload;
      onMoveItem(payload, null);
    } catch {
      // ignore
    }
  };

  if (roots.length === 0 && rootPriorityConnections.length === 0 && rootConnections.length === 0) {
    return (
      <div className="px-3 py-6 text-center text-xs text-[var(--text-muted)]">
        Aucun élément correspondant.
      </div>
    );
  }

  return (
    <div className="flex flex-col gap-0.5">
      {rootPriorityConnections.map((conn) => (
        <ConnectionTreeRow
          key={conn.connection.id}
          item={conn}
          probe={probeStatuses.get(conn.connection.id)}
          depth={0}
          selected={selectedConnectionId === conn.connection.id}
          onSelect={() => onSelectConnection(conn.connection.id)}
          onLaunch={() => onLaunchConnection(conn)}
          onContextMenu={(x, y) => onContextMenuConnection(conn, x, y)}
        />
      ))}

      {roots.map((node) => (
        <TreeNode
          key={node.folder.folder.id}
          node={node}
          depth={0}
          expandedIds={expandedIds}
          probeStatuses={probeStatuses}
          selectedConnectionId={selectedConnectionId}
          selectedFolderId={selectedFolderId}
          onToggleExpand={onToggleExpand}
          onSelectFolder={onSelectFolder}
          onSelectConnection={onSelectConnection}
          onLaunchConnection={onLaunchConnection}
          onContextMenuFolder={onContextMenuFolder}
          onContextMenuConnection={onContextMenuConnection}
          onMoveItem={onMoveItem}
        />
      ))}

      {rootConnections.map((conn) => (
        <ConnectionTreeRow
          key={conn.connection.id}
          item={conn}
          probe={probeStatuses.get(conn.connection.id)}
          depth={0}
          selected={selectedConnectionId === conn.connection.id}
          onSelect={() => onSelectConnection(conn.connection.id)}
          onLaunch={() => onLaunchConnection(conn)}
          onContextMenu={(x, y) => onContextMenuConnection(conn, x, y)}
        />
      ))}

      <div
        onDragOver={(e) => {
          e.preventDefault();
          setRootDragOver(true);
        }}
        onDragLeave={() => setRootDragOver(false)}
        onDrop={handleRootDrop}
        className={`motion-fast mt-1 mx-1 rounded-md border border-dashed text-[10px] text-center transition-opacity ${
          rootDragOver
            ? "py-2 border-[var(--accent)] bg-[var(--accent-soft)] text-[var(--accent-hover)] opacity-100"
            : "py-1 border-transparent text-transparent opacity-0"
        }`}
      >
        Déposer à la racine
      </div>
    </div>
  );
}
