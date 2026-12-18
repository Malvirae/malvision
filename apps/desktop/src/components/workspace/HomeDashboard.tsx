import { useMemo, useState } from "react";
import { Activity, LayoutGrid, List, Plus } from "lucide-react";
import { getProtocolMeta } from "../../lib/protocols";
import type {
  DashboardLayout,
  HostProbeResult,
  MergedConnection,
  MergedFolder,
  Protocol,
  RecentEntry,
  VaultSummary,
} from "../../types/models";
import { Button } from "../ui/Button";
import { SegmentedControl, type SegmentOption } from "../ui/SegmentedControl";
import { CockpitTable } from "./CockpitTable";
import { ConnectionCard } from "./ConnectionCard";

type DashboardTab = "all" | "favorites" | "recent" | "offline";

interface HomeDashboardProps {
  dashboardLayout: DashboardLayout;
  onChangeDashboardLayout: (next: DashboardLayout) => void;
  vaults: VaultSummary[];
  folders: MergedFolder[];
  connections: MergedConnection[];
  probeStatuses: Map<string, HostProbeResult>;
  onlineCount: number;
  offlineCount: number;
  isScanningProbes: boolean;
  onRefreshProbes: () => void;
  recentEntries: RecentEntry[];
  selectedConnectionId: string | null;
  selectedFolderId: string | null;
  onClearFolderFilter: () => void;
  onSelectConnection: (id: string) => void;
  onLaunchConnection: (item: MergedConnection) => void;
  onToggleFavorite: (id: string, current: boolean) => void;
  onCopyHost: (host: string) => void;
  onCopyPassword: (id: string) => void;
  onSendWol: (item: MergedConnection) => void;
  onNewConnection: () => void;
  onContextMenuConnection: (item: MergedConnection, x: number, y: number) => void;
}

export function HomeDashboard({
  dashboardLayout,
  onChangeDashboardLayout,
  vaults,
  folders,
  connections,
  probeStatuses,
  onlineCount,
  offlineCount,
  isScanningProbes,
  onRefreshProbes,
  recentEntries,
  selectedConnectionId,
  selectedFolderId,
  onClearFolderFilter,
  onSelectConnection,
  onLaunchConnection,
  onToggleFavorite,
  onCopyHost,
  onCopyPassword,
  onSendWol,
  onNewConnection,
  onContextMenuConnection,
}: HomeDashboardProps) {
  const [tab, setTab] = useState<DashboardTab>("all");
  const [protoFilter, setProtoFilter] = useState<Protocol | "all">("all");

  const activeFolder = selectedFolderId
    ? folders.find((f) => f.folder.id === selectedFolderId) ?? null
    : null;

  const baseConnections = useMemo(
    () =>
      selectedFolderId
        ? connections.filter((c) => c.connection.folder_id === selectedFolderId)
        : connections,
    [connections, selectedFolderId],
  );

  const favoriteItems = useMemo(
    () => baseConnections.filter((c) => c.is_favorite || c.is_pinned),
    [baseConnections],
  );

  const recentItems = useMemo(() => {
    const byId = new Map(baseConnections.map((c) => [c.connection.id, c]));
    return recentEntries
      .map((r) => byId.get(r.connection_id))
      .filter((c): c is MergedConnection => Boolean(c));
  }, [baseConnections, recentEntries]);

  const offlineItems = useMemo(
    () => baseConnections.filter((c) => probeStatuses.get(c.connection.id)?.state === "offline"),
    [baseConnections, probeStatuses],
  );

  const effectiveTab: DashboardTab = tab === "offline" && offlineItems.length === 0 ? "all" : tab;

  const tabItems = useMemo(() => {
    switch (effectiveTab) {
      case "favorites":
        return favoriteItems;
      case "recent":
        return recentItems;
      case "offline":
        return offlineItems;
      default:
        return baseConnections;
    }
  }, [baseConnections, effectiveTab, favoriteItems, offlineItems, recentItems]);

  const protocolStats = useMemo(
    () =>
      Array.from(
        baseConnections.reduce((map, c) => {
          map.set(c.connection.protocol, (map.get(c.connection.protocol) ?? 0) + 1);
          return map;
        }, new Map<Protocol, number>()),
      ),
    [baseConnections],
  );

  const displayedConnections = useMemo(
    () =>
      protoFilter === "all"
        ? tabItems
        : tabItems.filter((c) => c.connection.protocol === protoFilter),
    [protoFilter, tabItems],
  );

  const tabOptions: SegmentOption<DashboardTab>[] = [
    { value: "all", label: "Toutes", count: baseConnections.length },
    { value: "favorites", label: "Favoris", count: favoriteItems.length },
    { value: "recent", label: "Récents", count: recentItems.length },
    ...(offlineItems.length > 0
      ? [{ value: "offline" as const, label: "Hors ligne", count: offlineItems.length }]
      : []),
  ];

  const layoutOptions: SegmentOption<DashboardLayout>[] = [
    { value: "list", label: "Liste", icon: <List className="w-3.5 h-3.5" /> },
    { value: "cards", label: "Cartes", icon: <LayoutGrid className="w-3.5 h-3.5" /> },
  ];

  return (
    <div className="flex-1 h-full overflow-y-auto px-5 py-4 flex flex-col gap-3.5">
      <div className="flex items-center justify-between gap-4 flex-wrap">
        <div className="min-w-0">
          <h1 className="text-base font-semibold tracking-tight text-[var(--text-primary)] truncate">
            {activeFolder ? `Dossier : ${activeFolder.folder.name}` : "Cockpit Connexions"}
          </h1>
          <p className="text-[11.5px] text-[var(--text-secondary)] mt-0.5">
            {activeFolder
              ? `${baseConnections.length} connexion(s) dans ce dossier`
              : `${baseConnections.length} connexions · ${vaults.filter((v) => v.status === "unlocked").length}/${vaults.length} coffres actifs`}
          </p>
        </div>

        <div className="flex items-center gap-2.5 flex-wrap">
          {activeFolder && (
            <Button size="xs" variant="ghost" onClick={onClearFolderFilter}>
              Tout afficher
            </Button>
          )}
          <button
            type="button"
            onClick={onRefreshProbes}
            title="Actualiser les sondes UP/DOWN"
            className="motion-fast lg-pill h-7 px-3 rounded-full inline-flex items-center gap-1.5 text-[11px] hover:-translate-y-[1px] cursor-pointer"
          >
            <Activity
              className={`relative z-10 w-3.5 h-3.5 ${isScanningProbes ? "animate-spin text-amber-400" : "text-emerald-400"}`}
            />
            <span className="relative z-10 font-mono-code font-medium text-emerald-400">
              {onlineCount} UP
            </span>
            <span className="relative z-10 text-[var(--text-muted)]">·</span>
            <span className="relative z-10 font-mono-code font-medium text-rose-400">
              {offlineCount} DOWN
            </span>
          </button>

          <SegmentedControl<DashboardLayout>
            value={dashboardLayout}
            onChange={onChangeDashboardLayout}
            options={layoutOptions}
            size="xs"
          />
        </div>
      </div>

      <div className="lg-card rounded-2xl px-3 py-2 flex items-center justify-between gap-3 flex-wrap">
        <SegmentedControl<DashboardTab>
          value={effectiveTab}
          onChange={setTab}
          options={tabOptions}
          size="xs"
        />

        <div className="relative z-10 flex items-center gap-1 flex-wrap">
          <button
            type="button"
            onClick={() => setProtoFilter("all")}
            className={`motion-fast px-2.5 py-1 rounded-full text-[10.5px] font-medium cursor-pointer border ${
              protoFilter === "all"
                ? "bg-[var(--accent-soft)] border-[var(--accent-ring)] text-[var(--accent-hover)]"
                : "border-transparent text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--lg-card-hover-bg)]"
            }`}
          >
            Tous
          </button>
          {protocolStats.map(([proto, count]) => {
            const meta = getProtocolMeta(proto);
            const active = protoFilter === proto;
            return (
              <button
                key={proto}
                type="button"
                onClick={() => setProtoFilter(active ? "all" : proto)}
                style={
                  active
                    ? {
                        color: meta.accent,
                        backgroundColor: meta.softBg,
                        borderColor: `${meta.accent}55`,
                        boxShadow: `0 0 12px ${meta.accent}24`,
                      }
                    : undefined
                }
                className={`motion-fast font-mono-code px-2.5 py-1 rounded-full text-[10.5px] font-medium cursor-pointer border inline-flex items-center gap-1 ${
                  active
                    ? ""
                    : "border-transparent text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--lg-card-hover-bg)]"
                }`}
              >
                <span>{meta.badge}</span>
                <span className="opacity-75">{count}</span>
              </button>
            );
          })}
        </div>
      </div>

      {displayedConnections.length === 0 ? (
        <div className="lg-card rounded-2xl p-10 text-center flex flex-col items-center gap-3">
          <p className="text-xs text-[var(--text-secondary)]">
            {baseConnections.length === 0
              ? "Aucune connexion pour le moment."
              : "Aucune connexion dans ce filtre."}
          </p>
          {baseConnections.length === 0 && (
            <Button variant="primary" size="sm" icon={<Plus className="w-3.5 h-3.5" />} onClick={onNewConnection}>
              Créer une connexion
            </Button>
          )}
        </div>
      ) : dashboardLayout === "list" ? (
        <CockpitTable
          connections={displayedConnections}
          probeStatuses={probeStatuses}
          vaults={vaults}
          selectedConnectionId={selectedConnectionId}
          onSelect={onSelectConnection}
          onLaunch={onLaunchConnection}
          onToggleFavorite={onToggleFavorite}
          onCopyHost={onCopyHost}
          onCopyPassword={onCopyPassword}
          onSendWol={onSendWol}
          onContextMenu={onContextMenuConnection}
        />
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-3">
          {displayedConnections.map((item, idx) => (
            <ConnectionCard
              key={item.connection.id}
              item={item}
              index={idx}
              probe={probeStatuses.get(item.connection.id)}
              selected={selectedConnectionId === item.connection.id}
              onSelect={() => onSelectConnection(item.connection.id)}
              onLaunch={() => onLaunchConnection(item)}
              onToggleFavorite={() =>
                onToggleFavorite(item.connection.id, item.is_favorite || item.is_pinned)
              }
              onCopyHost={onCopyHost}
              onSendWol={() => onSendWol(item)}
              onContextMenu={(x, y) => onContextMenuConnection(item, x, y)}
            />
          ))}
        </div>
      )}
    </div>
  );
}
