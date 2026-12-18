import { Copy, KeyRound, Lock, Play, Power, Star } from "lucide-react";
import { formatHostPort } from "../../lib/protocols";
import type { HostProbeResult, MergedConnection, VaultSummary } from "../../types/models";
import { PillBadge, ProtocolBadge } from "../ui/Badge";
import { StatusDot } from "../ui/StatusDot";

interface CockpitTableProps {
  connections: MergedConnection[];
  probeStatuses: Map<string, HostProbeResult>;
  vaults: VaultSummary[];
  selectedConnectionId: string | null;
  onSelect: (id: string) => void;
  onLaunch: (item: MergedConnection) => void;
  onToggleFavorite: (id: string, current: boolean) => void;
  onCopyHost: (host: string) => void;
  onCopyPassword: (id: string) => void;
  onSendWol: (item: MergedConnection) => void;
  onContextMenu: (item: MergedConnection, x: number, y: number) => void;
}

export function CockpitTable({
  connections,
  probeStatuses,
  vaults,
  selectedConnectionId,
  onSelect,
  onLaunch,
  onToggleFavorite,
  onCopyHost,
  onCopyPassword,
  onSendWol,
  onContextMenu,
}: CockpitTableProps) {
  return (
    <div className="glass-surface rounded-xl overflow-hidden">
      <div className="sticky top-0 z-10 grid grid-cols-12 items-center h-8 px-3.5 border-b border-[var(--border-subtle)] bg-[var(--glass-rail-bg)] backdrop-blur-md text-[10px] font-semibold uppercase tracking-wider text-[var(--text-muted)]">
        <div className="col-span-1">Proto</div>
        <div className="col-span-3">Nom</div>
        <div className="col-span-3">Hôte : Port</div>
        <div className="col-span-2">Statut</div>
        <div className="col-span-1">Coffre</div>
        <div className="col-span-2 text-right">Actions</div>
      </div>

      <div className="divide-y divide-[var(--border-subtle)]">
        {connections.map((item, idx) => {
          const selected = selectedConnectionId === item.connection.id;
          const isStarred = item.is_favorite || item.is_pinned;
          const endpoint = formatHostPort(
            item.connection.host,
            item.connection.protocol,
            item.connection.port,
          );
          const vault = vaults.find((v) => v.id === item.source_vault_id);
          const probe = probeStatuses.get(item.connection.id);
          const delayMs = Math.min(idx * 14, 180);

          return (
            <div
              key={item.connection.id}
              style={{ animationDelay: `${delayMs}ms` }}
              onClick={() => onSelect(item.connection.id)}
              onDoubleClick={() => onLaunch(item)}
              onContextMenu={(e) => {
                e.preventDefault();
                onContextMenu(item, e.clientX, e.clientY);
              }}
              className={`motion-fast card-stagger-in relative group grid grid-cols-12 items-center h-9 px-3.5 text-xs cursor-pointer ${
                selected
                  ? "bg-[var(--accent-soft)] text-[var(--text-primary)]"
                  : "hover:bg-[var(--glass-surface-hover-bg)] text-[var(--text-primary)]"
              }`}
            >
              {selected && (
                <span
                  aria-hidden
                  className="absolute left-0 top-1.5 bottom-1.5 w-[3px] rounded-r-full bg-[var(--accent)] shadow-[0_0_10px_var(--accent)]"
                />
              )}

              <div className="col-span-1 flex items-center">
                <ProtocolBadge protocol={item.connection.protocol} compact />
              </div>

              <div className="col-span-3 min-w-0 flex items-center gap-1.5 pr-2">
                <button
                  type="button"
                  onClick={(e) => {
                    e.stopPropagation();
                    onToggleFavorite(item.connection.id, isStarred);
                  }}
                  className="shrink-0 cursor-pointer"
                  title={isStarred ? "Retirer des favoris" : "Ajouter aux favoris"}
                >
                  <Star
                    className={`w-3 h-3 transition-transform duration-150 hover:scale-110 ${
                      isStarred
                        ? "text-amber-400 fill-amber-400"
                        : "text-[var(--text-muted)] opacity-35 group-hover:opacity-100"
                    }`}
                  />
                </button>
                <span className="font-medium truncate">{item.connection.name}</span>
                {item.is_personal_in_shared && (
                  <Lock className="w-2.5 h-2.5 text-indigo-400 shrink-0" />
                )}
              </div>

              <div className="col-span-3 font-mono-code text-[11px] text-[var(--text-secondary)] truncate pr-2 allow-select">
                {endpoint}
              </div>

              <div className="col-span-2 flex items-center gap-1.5 min-w-0 pr-2">
                {probe && probe.state !== "not_applicable" ? (
                  <StatusDot probe={probe} showLatency size="sm" />
                ) : (
                  <span className="text-[10.5px] text-[var(--text-muted)]">P2P</span>
                )}
              </div>

              <div className="col-span-1 min-w-0 pr-1.5">
                <PillBadge tone={item.source_vault_kind === "shared" ? "neutral" : "indigo"}>
                  <span className="truncate max-w-16">{vault?.name ?? "Coffre"}</span>
                </PillBadge>
              </div>

              <div className="col-span-2 flex items-center justify-end gap-1 opacity-55 group-hover:opacity-100 transition-opacity duration-150">
                <button
                  type="button"
                  onClick={(e) => {
                    e.stopPropagation();
                    onLaunch(item);
                  }}
                  title="Connecter"
                  className="motion-fast p-1 rounded-md text-emerald-400 hover:bg-emerald-500/15 cursor-pointer"
                >
                  <Play className="w-3.5 h-3.5" />
                </button>
                <button
                  type="button"
                  onClick={(e) => {
                    e.stopPropagation();
                    onCopyHost(item.connection.host);
                  }}
                  title="Copier l'hôte"
                  className="motion-fast p-1 rounded-md text-[var(--text-secondary)] hover:bg-[var(--bg-surface-hover)] hover:text-[var(--text-primary)] cursor-pointer"
                >
                  <Copy className="w-3 h-3" />
                </button>
                <button
                  type="button"
                  onClick={(e) => {
                    e.stopPropagation();
                    onCopyPassword(item.connection.id);
                  }}
                  title="Copier le secret"
                  className="motion-fast p-1 rounded-md text-[var(--text-secondary)] hover:bg-[var(--bg-surface-hover)] hover:text-[var(--text-primary)] cursor-pointer"
                >
                  <KeyRound className="w-3 h-3" />
                </button>
                {item.connection.wol && (
                  <button
                    type="button"
                    onClick={(e) => {
                      e.stopPropagation();
                      onSendWol(item);
                    }}
                    title="Wake-on-LAN"
                    className="motion-fast p-1 rounded-md text-sky-400 hover:bg-sky-500/15 cursor-pointer"
                  >
                    <Power className="w-3 h-3" />
                  </button>
                )}
              </div>
            </div>
          );
        })}
      </div>
    </div>
  );
}
