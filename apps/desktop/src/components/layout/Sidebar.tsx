import { useRef, type RefObject } from "react";
import {
  Activity,
  ChevronsDownUp,
  ChevronsUpDown,
  Code2,
  Database,
  Folder,
  FolderPlus,
  KeyRound,
  Pin,
  Plus,
  Search,
  Settings,
} from "lucide-react";
import { PROTOCOLS } from "../../lib/protocols";
import {
  buildWorkspaceTree,
  connectionMatchesFilter,
  folderMatchesFilter,
  type QuickScopeFilter,
  type TreeFilter,
} from "../../lib/tree";
import type {
  HostProbeResult,
  MergedConnection,
  MergedFolder,
  Protocol,
  UiDensity,
} from "../../types/models";
import { ProtocolBadge } from "../ui/Badge";
import { StatusDot } from "../ui/StatusDot";
import { SidebarTree } from "../tree/SidebarTree";
import type { DragPayload } from "../tree/TreeNode";

interface SidebarProps {
  width: number;
  density: UiDensity;
  onWidthPreview: (next: number) => void;
  onWidthCommit: (next: number) => void;
  searchInputRef: RefObject<HTMLInputElement | null>;
  filter: TreeFilter;
  onFilterChange: (next: TreeFilter) => void;
  folders: MergedFolder[];
  connections: MergedConnection[];
  expandedIds: Set<string>;
  probeStatuses: Map<string, HostProbeResult>;
  isScanningProbes: boolean;
  onRefreshProbes: () => void;
  selectedConnectionId: string | null;
  selectedFolderId: string | null;
  onToggleExpand: (folderId: string) => void;
  onExpandAll: () => void;
  onCollapseAll: () => void;
  onSelectFolder: (folderId: string | null) => void;
  onSelectConnection: (connId: string) => void;
  onLaunchConnection: (item: MergedConnection) => void;
  onContextMenuFolder: (folder: MergedFolder, x: number, y: number) => void;
  onContextMenuConnection: (conn: MergedConnection, x: number, y: number) => void;
  onMoveItem: (payload: DragPayload, targetFolderId: string | null) => void;
  onNewConnection: () => void;
  onNewFolder: () => void;
  onOpenVaults: () => void;
  onOpenCredentials: () => void;
  onOpenSnippets: () => void;
  onOpenSettings: () => void;
}

const SCOPES: { id: QuickScopeFilter; label: string }[] = [
  { id: "all", label: "Tous" },
  { id: "favorites", label: "Favoris" },
  { id: "personal", label: "Perso" },
  { id: "shared", label: "Partagé" },
];

export function Sidebar({
  width,
  density,
  onWidthPreview,
  onWidthCommit,
  searchInputRef,
  filter,
  onFilterChange,
  folders,
  connections,
  expandedIds,
  probeStatuses,
  isScanningProbes,
  onRefreshProbes,
  selectedConnectionId,
  selectedFolderId,
  onToggleExpand,
  onExpandAll,
  onCollapseAll,
  onSelectFolder,
  onSelectConnection,
  onLaunchConnection,
  onContextMenuFolder,
  onContextMenuConnection,
  onMoveItem,
  onNewConnection,
  onNewFolder,
  onOpenVaults,
  onOpenCredentials,
  onOpenSnippets,
  onOpenSettings,
}: SidebarProps) {
  const resizing = useRef(false);
  const { roots, rootConnections } = buildWorkspaceTree(folders, connections, filter);
  const pinnedFolders = folders.filter(
    (f) => f.is_pinned && folderMatchesFilter(f, filter, roots),
  );
  const pinnedConnections = connections.filter(
    (c) => (c.is_favorite || c.is_pinned) && connectionMatchesFilter(c, filter),
  );

  const startResize = () => {
    resizing.current = true;
    const onMove = (ev: MouseEvent) => {
      if (!resizing.current) return;
      onWidthPreview(Math.max(240, Math.min(460, ev.clientX)));
    };
    const onUp = (ev: MouseEvent) => {
      if (!resizing.current) return;
      resizing.current = false;
      window.removeEventListener("mousemove", onMove);
      window.removeEventListener("mouseup", onUp);
      onWidthCommit(Math.max(240, Math.min(460, ev.clientX)));
    };
    window.addEventListener("mousemove", onMove);
    window.addEventListener("mouseup", onUp);
  };

  const compact = density === "compact";

  return (
    <aside
      style={{ width }}
      className="relative shrink-0 h-full flex flex-col border-r border-[var(--border-subtle)] bg-[var(--bg-sidebar)]"
    >
      <div
        className={`${
          compact ? "p-2 gap-1.5" : "p-2.5 gap-2"
        } flex flex-col border-b border-[var(--border-subtle)]`}
      >
        <div className="flex items-center gap-1.5">
          <button
            type="button"
            onClick={onNewConnection}
            className="motion-fast flex-1 h-7 px-2 rounded-md bg-[var(--accent)] hover:bg-[var(--accent-hover)] text-white text-xs font-medium inline-flex items-center justify-center gap-1 cursor-pointer"
          >
            <Plus className="w-3.5 h-3.5" />
            Connexion
          </button>
          <button
            type="button"
            onClick={onNewFolder}
            title="Nouveau dossier"
            className="motion-fast h-7 px-2 rounded-md bg-[var(--bg-surface)] hover:bg-[var(--bg-surface-hover)] border border-[var(--border-strong)] text-xs text-[var(--text-primary)] inline-flex items-center gap-1 cursor-pointer"
          >
            <FolderPlus className="w-3.5 h-3.5" />
            Dossier
          </button>
          <button
            type="button"
            onClick={onExpandAll}
            title="Tout déplier"
            className="motion-fast h-7 w-7 rounded-md hover:bg-[var(--bg-surface-hover)] text-[var(--text-secondary)] hover:text-[var(--text-primary)] inline-flex items-center justify-center cursor-pointer"
          >
            <ChevronsUpDown className="w-3.5 h-3.5" />
          </button>
          <button
            type="button"
            onClick={onCollapseAll}
            title="Tout replier"
            className="motion-fast h-7 w-7 rounded-md hover:bg-[var(--bg-surface-hover)] text-[var(--text-secondary)] hover:text-[var(--text-primary)] inline-flex items-center justify-center cursor-pointer"
          >
            <ChevronsDownUp className="w-3.5 h-3.5" />
          </button>
          <button
            type="button"
            onClick={onRefreshProbes}
            title="Actualiser les statuts UP/DOWN"
            className="motion-fast h-7 w-7 rounded-md hover:bg-[var(--bg-surface-hover)] text-[var(--text-secondary)] hover:text-[var(--text-primary)] inline-flex items-center justify-center cursor-pointer"
          >
            <Activity className={`w-3.5 h-3.5 ${isScanningProbes ? "animate-pulse text-emerald-400" : ""}`} />
          </button>
        </div>

        <div className="flex items-center gap-1.5">
          <div className="relative flex-1 min-w-0">
            <Search className="w-3.5 h-3.5 text-[var(--text-muted)] absolute left-2.5 top-2" />
            <input
              ref={searchInputRef}
              value={filter.query}
              onChange={(e) => onFilterChange({ ...filter, query: e.target.value })}
              placeholder="Filtrer… (Ctrl+F)"
              className="motion-fast w-full h-7 pl-8 pr-2 rounded-md bg-[var(--bg-input)] border border-[var(--border-subtle)] focus:border-[var(--accent)] focus:outline-none text-xs text-[var(--text-primary)] placeholder:text-[var(--text-muted)]"
            />
          </div>
          <select
            value={filter.protocol}
            onChange={(e) =>
              onFilterChange({ ...filter, protocol: e.target.value as Protocol | "all" })
            }
            title="Filtrer par protocole"
            className="h-7 px-2 rounded-md bg-[var(--bg-input)] border border-[var(--border-subtle)] text-[11px] text-[var(--text-secondary)] focus:outline-none shrink-0"
          >
            <option value="all">Protocole</option>
            {PROTOCOLS.map((p) => (
              <option key={p.id} value={p.id}>
                {p.label}
              </option>
            ))}
          </select>
        </div>

        <div className="grid grid-cols-4 gap-1">
          {SCOPES.map((s) => {
            const active = filter.scope === s.id;
            return (
              <button
                key={s.id}
                type="button"
                onClick={() => onFilterChange({ ...filter, scope: s.id })}
                className={`motion-fast py-1 rounded text-[10px] font-medium text-center cursor-pointer border ${
                  active
                    ? "bg-[var(--accent-soft)] border-[var(--accent-ring)] text-[var(--accent-hover)]"
                    : "bg-transparent border-transparent text-[var(--text-secondary)] hover:bg-[var(--bg-surface-hover)]"
                }`}
              >
                {s.label}
              </button>
            );
          })}
        </div>
      </div>

      <div
        className={`flex-1 overflow-y-auto px-1.5 ${
          compact ? "py-1.5 gap-2" : "py-2 gap-3"
        } flex flex-col`}
      >
        {(pinnedFolders.length > 0 || pinnedConnections.length > 0) && (
          <div>
            <div className="px-2 pb-1 flex items-center gap-1 text-[10px] font-semibold uppercase tracking-wider text-[var(--text-muted)]">
              <Pin className="w-3 h-3" />
              Favoris & Épinglés
            </div>
            <div className="flex flex-col gap-0.5">
              {pinnedFolders.map((f) => (
                <button
                  key={f.folder.id}
                  type="button"
                  onClick={() => onSelectFolder(f.folder.id)}
                  onContextMenu={(e) => {
                    e.preventDefault();
                    onContextMenuFolder(f, e.clientX, e.clientY);
                  }}
                  style={{ height: "var(--row-h)" }}
                  className="motion-fast w-full flex items-center gap-1.5 px-2 rounded-md text-left text-[length:var(--text-row)] text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] cursor-pointer"
                >
                  <Folder className="w-3.5 h-3.5 text-[var(--accent-hover)] shrink-0" />
                  <span className="truncate flex-1">{f.folder.name}</span>
                </button>
              ))}
              {pinnedConnections.map((c) => (
                <button
                  key={c.connection.id}
                  type="button"
                  onClick={() => onSelectConnection(c.connection.id)}
                  onDoubleClick={() => onLaunchConnection(c)}
                  onContextMenu={(e) => {
                    e.preventDefault();
                    onContextMenuConnection(c, e.clientX, e.clientY);
                  }}
                  style={{ height: "var(--row-h)" }}
                  className="motion-fast w-full flex items-center gap-1.5 px-2 rounded-md text-left text-[length:var(--text-row)] text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] cursor-pointer"
                >
                  <ProtocolBadge protocol={c.connection.protocol} compact />
                  <StatusDot probe={probeStatuses.get(c.connection.id)} />
                  <span className="truncate flex-1">{c.connection.name}</span>
                </button>
              ))}
            </div>
          </div>
        )}

        <div>
          <div className="px-2 pb-1 text-[10px] font-semibold uppercase tracking-wider text-[var(--text-muted)]">
            Arborescence
          </div>
          <SidebarTree
            roots={roots}
            rootConnections={rootConnections}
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
        </div>
      </div>

      <div className="grid grid-cols-4 border-t border-[var(--border-subtle)] p-1 gap-0.5 bg-[var(--bg-sidebar)]">
        <FooterNavBtn icon={<Database className="w-3.5 h-3.5" />} label="Coffres" onClick={onOpenVaults} />
        <FooterNavBtn icon={<KeyRound className="w-3.5 h-3.5" />} label="Clés" onClick={onOpenCredentials} />
        <FooterNavBtn icon={<Code2 className="w-3.5 h-3.5" />} label="Snippets" onClick={onOpenSnippets} />
        <FooterNavBtn icon={<Settings className="w-3.5 h-3.5" />} label="Réglages" onClick={onOpenSettings} />
      </div>

      <div
        onMouseDown={startResize}
        className="absolute top-0 right-0 w-1 h-full cursor-col-resize hover:bg-[var(--accent)] transition-colors opacity-0 hover:opacity-70"
      />
    </aside>
  );
}

function FooterNavBtn({
  icon,
  label,
  onClick,
}: {
  icon: React.ReactNode;
  label: string;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      className="motion-fast flex flex-col items-center justify-center py-1.5 rounded-md text-[10px] gap-0.5 text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] cursor-pointer"
    >
      {icon}
      <span>{label}</span>
    </button>
  );
}
