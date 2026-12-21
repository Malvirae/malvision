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
  Zap,
} from "lucide-react";
import { PROTOCOLS } from "../../lib/protocols";
import { compareConnections, compareFolders } from "../../utils/sortNames";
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
  VaultSummary,
} from "../../types/models";
import { ProtocolBadge } from "../ui/Badge";
import { GlassSelect } from "../ui/GlassSelect";
import { SegmentedControl } from "../ui/SegmentedControl";
import { StatusDot } from "../ui/StatusDot";
import { SidebarTree } from "../tree/SidebarTree";
import type { DragPayload } from "../tree/TreeNode";

interface SidebarProps {
  width: number;
  onWidthPreview: (next: number) => void;
  onWidthCommit: (next: number) => void;
  searchInputRef: RefObject<HTMLInputElement | null>;
  filter: TreeFilter;
  onFilterChange: (next: TreeFilter) => void;
  folders: MergedFolder[];
  connections: MergedConnection[];
  vaults: VaultSummary[];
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

const SCOPES: { value: QuickScopeFilter; label: string }[] = [
  { value: "all", label: "Tous" },
  { value: "favorites", label: "Favoris" },
  { value: "personal", label: "Perso" },
  { value: "shared", label: "Partagé" },
];

export function Sidebar({
  width,
  onWidthPreview,
  onWidthCommit,
  searchInputRef,
  filter,
  onFilterChange,
  folders,
  connections,
  vaults,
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
  const personalVaults = vaults.filter((v) => v.kind === "personal");
  const sharedVaults = vaults.filter((v) => v.kind === "shared");
  const personalLabel =
    personalVaults.length === 1
      ? personalVaults[0].name.trim() || "Perso"
      : personalVaults.length > 1
        ? "Persos"
        : "Perso";
  const sharedLabel =
    sharedVaults.length === 1
      ? sharedVaults[0].name.trim() || "Partagé"
      : sharedVaults.length > 1
        ? "Partagés"
        : "Partagé";
  const scopeOptions = SCOPES.map((opt) => {
    if (opt.value === "personal") {
      return {
        ...opt,
        label: personalLabel,
        title: personalVaults.length === 1 ? personalVaults[0].name : "Coffres personnels",
      };
    }
    if (opt.value === "shared") {
      return {
        ...opt,
        label: sharedLabel,
        title: sharedVaults.length === 1 ? sharedVaults[0].name : "Coffres partagés",
      };
    }
    return opt;
  });
  const { roots, rootConnections } = buildWorkspaceTree(folders, connections, filter);
  const pinnedFolders = folders
    .filter((f) => f.is_pinned && folderMatchesFilter(f, filter, roots))
    .sort(compareFolders);
  const pinnedConnections = connections
    .filter((c) => (c.is_favorite || c.is_pinned) && connectionMatchesFilter(c, filter))
    .sort(compareConnections);

  const startResize = () => {
    resizing.current = true;
    const onMove = (ev: MouseEvent) => {
      if (!resizing.current) return;
      onWidthPreview(Math.max(240, Math.min(460, ev.clientX - 10)));
    };
    const onUp = (ev: MouseEvent) => {
      if (!resizing.current) return;
      resizing.current = false;
      window.removeEventListener("mousemove", onMove);
      window.removeEventListener("mouseup", onUp);
      onWidthCommit(Math.max(240, Math.min(460, ev.clientX - 10)));
    };
    window.addEventListener("mousemove", onMove);
    window.addEventListener("mouseup", onUp);
  };

  return (
    <aside
      style={{ width }}
      className="lg-island relative shrink-0 h-full rounded-[22px] overflow-hidden flex flex-col"
    >
      <div className="relative z-10 h-[56px] shrink-0 px-3 flex items-center gap-2 border-b border-[var(--border-subtle)]">
        <button
          type="button"
          onClick={onNewConnection}
          className="motion-fast btn-primary-glass flex-1 min-w-0 h-8 px-3 rounded-full text-xs leading-none font-medium inline-flex items-center justify-center gap-1.5 whitespace-nowrap cursor-pointer"
        >
          <Plus className="w-3.5 h-3.5 shrink-0" />
          <span className="inline-flex items-center leading-none">Connexion</span>
        </button>
        <button
          type="button"
          onClick={onNewFolder}
          title="Nouveau dossier"
          className="motion-fast btn-secondary-glass h-8 px-3 rounded-full text-xs leading-none inline-flex items-center gap-1.5 shrink-0 whitespace-nowrap cursor-pointer"
        >
          <FolderPlus className="w-3.5 h-3.5 shrink-0" />
          <span className="inline-flex items-center leading-none">Dossier</span>
        </button>
      </div>

      <div className="relative z-10 px-3 py-2.5 gap-2 flex flex-col border-b border-[var(--border-subtle)]">
        <div className="flex items-center gap-1.5">
          <div className="relative flex-1 min-w-0">
            <Search className="w-3.5 h-3.5 text-[var(--text-muted)] absolute left-3 top-2" />
            <input
              ref={searchInputRef}
              value={filter.query}
              onChange={(e) => onFilterChange({ ...filter, query: e.target.value })}
              placeholder="Filtrer… (Ctrl+F)"
              className="motion-fast w-full h-7 pl-8 pr-3 rounded-full glass-input focus:outline-none text-xs text-[var(--text-primary)] placeholder:text-[var(--text-muted)]"
            />
          </div>
          <GlassSelect
            size="xs"
            roundedFull
            align="end"
            minMenuWidth={132}
            maxMenuWidth={156}
            value={filter.protocol}
            options={[
              { value: "all", label: "Protocole" },
              ...PROTOCOLS.map((p) => ({ value: p.id, label: p.label })),
            ]}
            onChange={(val) => onFilterChange({ ...filter, protocol: val as Protocol | "all" })}
            title="Filtrer par protocole"
            className="shrink-0 max-w-[116px]"
          />
        </div>

        <SegmentedControl<QuickScopeFilter>
          value={filter.scope}
          onChange={(scope) => onFilterChange({ ...filter, scope })}
          options={scopeOptions}
          size="xs"
          fullWidth
        />
      </div>

      <div className="relative z-10 flex-1 overflow-y-auto px-2 py-2.5 gap-3 flex flex-col">
        {(pinnedFolders.length > 0 || pinnedConnections.length > 0) && (
          <div>
            <div className="px-2 pb-1 flex items-center gap-1 text-[10px] font-semibold uppercase tracking-wider text-[var(--text-muted)]">
              <Pin className="w-3 h-3" />
              Favoris &amp; Épinglés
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
                  className="motion-fast w-full flex items-center gap-1.5 px-2.5 rounded-xl text-left text-[length:var(--text-row)] text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--lg-card-hover-bg)] cursor-pointer"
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
                  className="motion-fast w-full flex items-center gap-1.5 px-2.5 rounded-xl text-left text-[length:var(--text-row)] text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--lg-card-hover-bg)] cursor-pointer"
                >
                  <ProtocolBadge protocol={c.connection.protocol} compact />
                  <StatusDot probe={probeStatuses.get(c.connection.id)} />
                  <span className="truncate flex-1">{c.connection.name}</span>
                  {c.connection.is_priority && (
                    <span title="Connexion prioritaire (remontée en tête)" className="shrink-0">
                      <Zap className="w-3 h-3 text-sky-400 fill-sky-400/25" />
                    </span>
                  )}
                </button>
              ))}
            </div>
          </div>
        )}

        <div>
          <div className="px-2 pb-1 flex items-center justify-between gap-1">
            <span className="text-[10px] font-semibold uppercase tracking-wider text-[var(--text-muted)]">
              Arborescence
            </span>
            <div className="flex items-center gap-0.5">
              <button
                type="button"
                onClick={onExpandAll}
                title="Tout déplier"
                className="motion-fast h-5 w-5 rounded-full hover:bg-[var(--lg-card-hover-bg)] text-[var(--text-muted)] hover:text-[var(--text-primary)] inline-flex items-center justify-center cursor-pointer"
              >
                <ChevronsUpDown className="w-3 h-3" />
              </button>
              <button
                type="button"
                onClick={onCollapseAll}
                title="Tout replier"
                className="motion-fast h-5 w-5 rounded-full hover:bg-[var(--lg-card-hover-bg)] text-[var(--text-muted)] hover:text-[var(--text-primary)] inline-flex items-center justify-center cursor-pointer"
              >
                <ChevronsDownUp className="w-3 h-3" />
              </button>
              <button
                type="button"
                onClick={onRefreshProbes}
                title="Actualiser les statuts UP/DOWN"
                className="motion-fast h-5 w-5 rounded-full hover:bg-[var(--lg-card-hover-bg)] text-[var(--text-muted)] hover:text-[var(--text-primary)] inline-flex items-center justify-center cursor-pointer"
              >
                <Activity
                  className={`w-3 h-3 ${isScanningProbes ? "animate-spin text-emerald-400" : ""}`}
                />
              </button>
            </div>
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

      <div className="relative z-10 grid grid-cols-4 border-t border-[var(--border-subtle)] p-2 gap-1">
        <FooterNavBtn icon={<Database className="w-3.5 h-3.5" />} label="Coffres" onClick={onOpenVaults} />
        <FooterNavBtn icon={<KeyRound className="w-3.5 h-3.5" />} label="Clés" onClick={onOpenCredentials} />
        <FooterNavBtn icon={<Code2 className="w-3.5 h-3.5" />} label="Snippets" onClick={onOpenSnippets} />
        <FooterNavBtn icon={<Settings className="w-3.5 h-3.5" />} label="Réglages" onClick={onOpenSettings} />
      </div>

      <div
        onMouseDown={startResize}
        className="absolute top-4 bottom-4 right-0 w-1.5 z-20 cursor-col-resize hover:bg-[var(--accent)] rounded-full transition-colors opacity-0 hover:opacity-80"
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
      className="motion-fast flex flex-col items-center justify-center py-1.5 rounded-xl text-[10px] gap-0.5 text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--lg-card-hover-bg)] active:scale-[0.95] cursor-pointer"
    >
      {icon}
      <span>{label}</span>
    </button>
  );
}
