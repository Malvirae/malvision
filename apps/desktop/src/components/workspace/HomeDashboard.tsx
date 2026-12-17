import { useState } from "react";
import { Clock, Database, LayoutGrid, List, Pin, Plus, Shield, Star } from "lucide-react";
import { getProtocolMeta } from "../../lib/protocols";
import type {
  MergedConnection,
  MergedFolder,
  RecentEntry,
  VaultSummary,
} from "../../types/models";
import { Button } from "../ui/Button";
import { ConnectionCard } from "./ConnectionCard";

interface HomeDashboardProps {
  vaults: VaultSummary[];
  folders: MergedFolder[];
  connections: MergedConnection[];
  recentEntries: RecentEntry[];
  selectedConnectionId: string | null;
  selectedFolderId: string | null;
  onClearFolderFilter: () => void;
  onSelectConnection: (id: string) => void;
  onLaunchConnection: (item: MergedConnection) => void;
  onToggleFavorite: (id: string, current: boolean) => void;
  onSendWol: (item: MergedConnection) => void;
  onNewConnection: () => void;
  onContextMenuConnection: (item: MergedConnection, x: number, y: number) => void;
}

export function HomeDashboard({
  vaults,
  folders,
  connections,
  recentEntries,
  selectedConnectionId,
  selectedFolderId,
  onClearFolderFilter,
  onSelectConnection,
  onLaunchConnection,
  onToggleFavorite,
  onSendWol,
  onNewConnection,
  onContextMenuConnection,
}: HomeDashboardProps) {
  const [viewMode, setViewMode] = useState<"grid" | "list">("grid");

  const activeFolder = selectedFolderId
    ? folders.find((f) => f.folder.id === selectedFolderId) ?? null
    : null;

  const displayedConnections = selectedFolderId
    ? connections.filter((c) => c.connection.folder_id === selectedFolderId)
    : connections;

  const pinned = connections.filter((c) => c.is_pinned);
  const favoritesCount = connections.filter((c) => c.is_favorite).length;
  const activeVaultsCount = vaults.filter((v) => v.status === "unlocked").length;

  const recentItems = recentEntries
    .map((r) => connections.find((c) => c.connection.id === r.connection_id))
    .filter((c): c is MergedConnection => Boolean(c))
    .slice(0, 6);

  const protocolStats = Array.from(
    connections.reduce((map, c) => {
      map.set(c.connection.protocol, (map.get(c.connection.protocol) ?? 0) + 1);
      return map;
    }, new Map<string, number>()),
  );

  return (
    <div
      className="flex-1 h-full overflow-y-auto px-6 py-5 flex flex-col"
      style={{ gap: "var(--section-gap)" }}
    >
      <div className="flex items-center justify-between gap-4 flex-wrap">
        <div>
          <h1 className="text-lg font-semibold tracking-tight text-[var(--text-primary)]">
            {activeFolder ? `Dossier : ${activeFolder.folder.name}` : "Cockpit Connexions"}
          </h1>
          <p className="text-xs text-[var(--text-secondary)] mt-0.5">
            {activeFolder
              ? `${displayedConnections.length} connexion(s) directe(s) dans ce dossier`
              : "Vue unifiée de vos coffres personnels et partagés"}
          </p>
        </div>

        <div className="flex items-center gap-2">
          {activeFolder && (
            <Button size="sm" variant="ghost" onClick={onClearFolderFilter}>
              Voir tout le cockpit
            </Button>
          )}
          <div className="inline-flex rounded-md border border-[var(--border-subtle)] bg-[var(--bg-sidebar)] p-0.5">
            <button
              type="button"
              onClick={() => setViewMode("grid")}
              className={`motion-fast p-1 rounded cursor-pointer ${
                viewMode === "grid"
                  ? "bg-[var(--bg-surface-hover)] text-[var(--text-primary)]"
                  : "text-[var(--text-muted)]"
              }`}
              title="Vue grille"
            >
              <LayoutGrid className="w-3.5 h-3.5" />
            </button>
            <button
              type="button"
              onClick={() => setViewMode("list")}
              className={`motion-fast p-1 rounded cursor-pointer ${
                viewMode === "list"
                  ? "bg-[var(--bg-surface-hover)] text-[var(--text-primary)]"
                  : "text-[var(--text-muted)]"
              }`}
              title="Vue liste dense"
            >
              <List className="w-3.5 h-3.5" />
            </button>
          </div>
          <Button
            variant="primary"
            size="sm"
            icon={<Plus className="w-3.5 h-3.5" />}
            onClick={onNewConnection}
          >
            Nouvelle connexion
          </Button>
        </div>
      </div>

      {!activeFolder && (
        <div className="grid grid-cols-2 lg:grid-cols-4 gap-3">
          <MetricCard
            icon={<Shield className="w-4 h-4 text-[var(--accent-hover)]" />}
            label="Connexions totales"
            value={String(connections.length)}
          />
          <MetricCard
            icon={<Database className="w-4 h-4 text-emerald-400" />}
            label="Coffres actifs"
            value={`${activeVaultsCount} / ${vaults.length}`}
          />
          <MetricCard
            icon={<Star className="w-4 h-4 text-amber-400" />}
            label="Favoris"
            value={String(favoritesCount)}
          />
          <div className="rounded-xl bg-[var(--bg-surface)] border border-[var(--border-subtle)] px-3.5 py-2.5 flex flex-col justify-between">
            <span className="text-[11px] text-[var(--text-secondary)]">Protocoles</span>
            <div className="flex items-center gap-1.5 flex-wrap mt-1">
              {protocolStats.length === 0 ? (
                <span className="text-xs text-[var(--text-muted)]">—</span>
              ) : (
                protocolStats.slice(0, 4).map(([proto, count]) => {
                  const meta = getProtocolMeta(proto as MergedConnection["connection"]["protocol"]);
                  return (
                    <span
                      key={proto}
                      className="font-mono-code text-[10px] px-1.5 py-0.5 rounded font-medium"
                      style={{ color: meta.accent, backgroundColor: meta.softBg }}
                    >
                      {meta.badge} {count}
                    </span>
                  );
                })
              )}
            </div>
          </div>
        </div>
      )}

      {!activeFolder && pinned.length > 0 && (
        <Section title="Épinglés" icon={<Pin className="w-3.5 h-3.5 text-[var(--accent-hover)]" />}>
          <div
            className={
              viewMode === "grid"
                ? "grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-3"
                : "flex flex-col gap-1.5"
            }
          >
            {pinned.map((item) => (
              <ConnectionCard
                key={item.connection.id}
                item={item}
                viewMode={viewMode}
                selected={selectedConnectionId === item.connection.id}
                onSelect={() => onSelectConnection(item.connection.id)}
                onLaunch={() => onLaunchConnection(item)}
                onToggleFavorite={() => onToggleFavorite(item.connection.id, item.is_favorite)}
                onSendWol={() => onSendWol(item)}
                onContextMenu={(x, y) => onContextMenuConnection(item, x, y)}
              />
            ))}
          </div>
        </Section>
      )}

      {!activeFolder && recentItems.length > 0 && (
        <Section title="Récemment utilisées" icon={<Clock className="w-3.5 h-3.5 text-sky-400" />}>
          <div
            className={
              viewMode === "grid"
                ? "grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-3"
                : "flex flex-col gap-1.5"
            }
          >
            {recentItems.map((item) => (
              <ConnectionCard
                key={`recent-${item.connection.id}`}
                item={item}
                viewMode={viewMode}
                selected={selectedConnectionId === item.connection.id}
                onSelect={() => onSelectConnection(item.connection.id)}
                onLaunch={() => onLaunchConnection(item)}
                onToggleFavorite={() => onToggleFavorite(item.connection.id, item.is_favorite)}
                onSendWol={() => onSendWol(item)}
                onContextMenu={(x, y) => onContextMenuConnection(item, x, y)}
              />
            ))}
          </div>
        </Section>
      )}

      <Section
        title={activeFolder ? "Connexions du dossier" : "Toutes les connexions"}
        count={displayedConnections.length}
      >
        {displayedConnections.length === 0 ? (
          <div className="rounded-xl border border-dashed border-[var(--border-strong)] p-10 text-center flex flex-col items-center gap-3">
            <p className="text-sm text-[var(--text-secondary)]">
              Aucune connexion pour le moment.
            </p>
            <Button variant="primary" icon={<Plus className="w-3.5 h-3.5" />} onClick={onNewConnection}>
              Créer une connexion
            </Button>
          </div>
        ) : (
          <div
            className={
              viewMode === "grid"
                ? "grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-3"
                : "flex flex-col gap-1.5"
            }
          >
            {displayedConnections.map((item) => (
              <ConnectionCard
                key={item.connection.id}
                item={item}
                viewMode={viewMode}
                selected={selectedConnectionId === item.connection.id}
                onSelect={() => onSelectConnection(item.connection.id)}
                onLaunch={() => onLaunchConnection(item)}
                onToggleFavorite={() => onToggleFavorite(item.connection.id, item.is_favorite)}
                onSendWol={() => onSendWol(item)}
                onContextMenu={(x, y) => onContextMenuConnection(item, x, y)}
              />
            ))}
          </div>
        )}
      </Section>
    </div>
  );
}

function MetricCard({
  icon,
  label,
  value,
}: {
  icon: React.ReactNode;
  label: string;
  value: string;
}) {
  return (
    <div className="rounded-xl bg-[var(--bg-surface)] border border-[var(--border-subtle)] px-3.5 py-2.5 flex items-center justify-between">
      <div>
        <div className="text-[11px] text-[var(--text-secondary)]">{label}</div>
        <div className="text-lg font-semibold text-[var(--text-primary)] mt-0.5 font-mono-code">
          {value}
        </div>
      </div>
      <div className="p-2 rounded-lg bg-[var(--bg-sidebar)] border border-[var(--border-subtle)]">
        {icon}
      </div>
    </div>
  );
}

function Section({
  title,
  icon,
  count,
  children,
}: {
  title: string;
  icon?: React.ReactNode;
  count?: number;
  children: React.ReactNode;
}) {
  return (
    <section className="flex flex-col gap-2.5">
      <div className="flex items-center gap-2">
        {icon}
        <h2 className="text-xs font-semibold uppercase tracking-wider text-[var(--text-secondary)]">
          {title}
        </h2>
        {typeof count === "number" && (
          <span className="font-mono-code text-[11px] text-[var(--text-muted)]">{count}</span>
        )}
      </div>
      {children}
    </section>
  );
}
