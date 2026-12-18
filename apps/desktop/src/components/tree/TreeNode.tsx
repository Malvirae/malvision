import { useState, type DragEvent } from "react";
import { ChevronRight, Folder, FolderOpen, Lock, Star } from "lucide-react";
import type { FolderTreeNode } from "../../lib/tree";
import type { HostProbeResult, MergedConnection, MergedFolder } from "../../types/models";
import { ProtocolBadge } from "../ui/Badge";
import { StatusDot } from "../ui/StatusDot";

export interface DragPayload {
  kind: "connection" | "folder";
  id: string;
}

interface TreeNodeProps {
  node: FolderTreeNode;
  depth: number;
  expandedIds: Set<string>;
  probeStatuses: Map<string, HostProbeResult>;
  selectedConnectionId: string | null;
  selectedFolderId: string | null;
  onToggleExpand: (folderId: string) => void;
  onSelectFolder: (folderId: string) => void;
  onSelectConnection: (connId: string) => void;
  onLaunchConnection: (item: MergedConnection) => void;
  onContextMenuFolder: (folder: MergedFolder, x: number, y: number) => void;
  onContextMenuConnection: (conn: MergedConnection, x: number, y: number) => void;
  onMoveItem: (payload: DragPayload, targetFolderId: string | null) => void;
}

export function TreeNode({
  node,
  depth,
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
}: TreeNodeProps) {
  const [dragOver, setDragOver] = useState(false);
  const expanded = expandedIds.has(node.folder.folder.id);
  const isSelected = selectedFolderId === node.folder.folder.id;

  const handleDragOver = (e: DragEvent) => {
    e.preventDefault();
    e.stopPropagation();
    setDragOver(true);
  };

  const handleDrop = (e: DragEvent) => {
    e.preventDefault();
    e.stopPropagation();
    setDragOver(false);
    const raw = e.dataTransfer.getData("application/x-malvision-drag");
    if (!raw) return;
    try {
      const payload = JSON.parse(raw) as DragPayload;
      if (payload.kind === "folder" && payload.id === node.folder.folder.id) return;
      onMoveItem(payload, node.folder.folder.id);
    } catch {
      // ignore invalid drag payload
    }
  };

  return (
    <div>
      <div
        draggable
        onDragStart={(e) => {
          e.dataTransfer.setData(
            "application/x-malvision-drag",
            JSON.stringify({ kind: "folder", id: node.folder.folder.id } satisfies DragPayload),
          );
        }}
        onDragOver={handleDragOver}
        onDragLeave={() => setDragOver(false)}
        onDrop={handleDrop}
        onClick={() => {
          onSelectFolder(node.folder.folder.id);
          onToggleExpand(node.folder.folder.id);
        }}
        onContextMenu={(e) => {
          e.preventDefault();
          onContextMenuFolder(node.folder, e.clientX, e.clientY);
        }}
        style={{ paddingLeft: `${8 + depth * 14}px`, height: "var(--row-h)" }}
        className={`motion-fast relative group flex items-center gap-1.5 pr-2 rounded-lg cursor-pointer text-[length:var(--text-row)] ${
          dragOver
            ? "bg-[var(--accent-soft)] ring-1 ring-[var(--accent)]"
            : isSelected
              ? "bg-[var(--glass-surface-bg)] text-[var(--text-primary)] shadow-[inset_0_1px_0_var(--glass-highlight)]"
              : "text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)]"
        }`}
      >
        {isSelected && (
          <span
            aria-hidden
            className="absolute left-0.5 top-1.5 bottom-1.5 w-[2.5px] rounded-full bg-[var(--accent)] shadow-[0_0_8px_var(--accent)]"
          />
        )}
        <span className="w-3.5 h-3.5 flex items-center justify-center shrink-0 text-[var(--text-muted)]">
          <ChevronRight
            className={`w-3 h-3 transition-transform duration-200 ease-[cubic-bezier(0.16,1,0.3,1)] ${
              expanded ? "rotate-90 text-[var(--accent-hover)]" : ""
            }`}
          />
        </span>
        {expanded ? (
          <FolderOpen className="w-3.5 h-3.5 shrink-0 text-[var(--accent-hover)]" />
        ) : (
          <Folder className="w-3.5 h-3.5 shrink-0 text-[var(--text-muted)]" />
        )}
        <span className="truncate font-medium flex-1">{node.folder.folder.name}</span>

        {node.folder.is_personal_in_shared && (
          <span
            title="Dossier personnel dans un coffre partagé"
            className="inline-flex items-center gap-0.5 text-[9px] px-1 py-0.5 rounded bg-indigo-500/15 text-indigo-400 shrink-0"
          >
            <Lock className="w-2.5 h-2.5" />
          </span>
        )}
        {node.folder.is_orphaned_parent && (
          <span className="text-[9px] px-1 rounded bg-amber-500/20 text-amber-400 shrink-0">
            Orphelin
          </span>
        )}
        <span className="font-mono-code text-[10px] text-[var(--text-muted)] shrink-0">
          {node.totalConnections}
        </span>
      </div>

      {expanded && (
        <div>
          {node.children.map((child) => (
            <TreeNode
              key={child.folder.folder.id}
              node={child}
              depth={depth + 1}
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
          {node.connections.map((conn) => (
            <ConnectionTreeRow
              key={conn.connection.id}
              item={conn}
              probe={probeStatuses.get(conn.connection.id)}
              depth={depth + 1}
              selected={selectedConnectionId === conn.connection.id}
              onSelect={() => onSelectConnection(conn.connection.id)}
              onLaunch={() => onLaunchConnection(conn)}
              onContextMenu={(x, y) => onContextMenuConnection(conn, x, y)}
            />
          ))}
        </div>
      )}
    </div>
  );
}

export function ConnectionTreeRow({
  item,
  probe,
  depth,
  selected,
  onSelect,
  onLaunch,
  onContextMenu,
}: {
  item: MergedConnection;
  probe?: HostProbeResult;
  depth: number;
  selected: boolean;
  onSelect: () => void;
  onLaunch: () => void;
  onContextMenu: (x: number, y: number) => void;
}) {
  return (
    <div
      draggable
      onDragStart={(e) => {
        e.dataTransfer.setData(
          "application/x-malvision-drag",
          JSON.stringify({ kind: "connection", id: item.connection.id } satisfies DragPayload),
        );
      }}
      onClick={onSelect}
      onDoubleClick={onLaunch}
      onContextMenu={(e) => {
        e.preventDefault();
        onContextMenu(e.clientX, e.clientY);
      }}
      style={{ paddingLeft: `${12 + depth * 14}px`, height: "var(--row-h)" }}
      className={`motion-fast relative group flex items-center gap-1.5 pr-2 rounded-lg cursor-pointer text-[length:var(--text-row)] ${
        selected
          ? "bg-[var(--accent-soft)] text-[var(--text-primary)] ring-1 ring-[var(--accent-ring)] shadow-[inset_0_1px_0_var(--glass-highlight)]"
          : "text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)]"
      }`}
    >
      {selected && (
        <span
          aria-hidden
          className="absolute left-0.5 top-1.5 bottom-1.5 w-[2.5px] rounded-full bg-[var(--accent)] shadow-[0_0_8px_var(--accent)]"
        />
      )}
      <ProtocolBadge protocol={item.connection.protocol} compact />
      <StatusDot probe={probe} />
      <span className="truncate flex-1">{item.connection.name}</span>
      {item.is_favorite && (
        <Star className="w-3 h-3 text-amber-400 fill-amber-400 shrink-0" />
      )}
      {item.is_personal_in_shared && (
        <span
          title="Connexion personnelle dans un dossier partagé"
          className="inline-flex items-center gap-0.5 text-[9px] px-1 rounded bg-indigo-500/15 text-indigo-400 shrink-0"
        >
          <Lock className="w-2.5 h-2.5" />
          Perso
        </span>
      )}
      {item.is_orphaned_parent && (
        <span
          title="Dossier parent partagé manquant ou verrouillé"
          className="text-[9px] px-1 rounded bg-amber-500/20 text-amber-400 shrink-0"
        >
          Orphelin
        </span>
      )}
    </div>
  );
}
