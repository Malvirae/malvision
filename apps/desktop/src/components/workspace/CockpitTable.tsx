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
    <div className="rounded-lg border border-[var(--border-subtle)] bg-[var(--bg-surface)] overflow-hidden">
      <div className="grid grid-cols-12 items-center h-7 px-3 border-b border-[var(--border-subtle)] bg-[var(--bg-sidebar)] text-[10px] font-semibold uppercase tracking-wider text-[var(--text-muted)]">
        <div className="col-span-1">Proto</div>
        <div className="col-span-3">Nom</div>
        <div className="col-span-3">Hôte : Port</div>
        <div className="col-span-2">Coffre</div>
        <div className="col-span-1">Tags</div>
        <div className="col-span-2 text-right">Actions</div>
      </div>

      <div className="divide-y divide-[var(--border-subtle)]">
        {connections.map((item) => {
          const selected = selectedConnectionId === item.connection.id;
          const endpoint = formatHostPort(
            item.connection.host,
            item.connection.protocol,
            item.connection.port,
          );
          const vault = vaults.find((v) => v.id === item.source_vault_id);

          return (
            <div
              key={item.connection.id}
              onClick={() => onSelect(item.connection.id)}
              onDoubleClick={() => onLaunch(item)}
              onContextMenu={(e) => {
                e.preventDefault();
                onContextMenu(item, e.clientX, e.clientY);
              }}
              className={`motion-fast group grid grid-cols-12 items-center h-8 px-3 text-xs cursor-pointer ${
                selected
                  ? "bg-[var(--accent-soft)] text-[var(--text-primary)]"
                  : "hover:bg-[var(--bg-surface-hover)] text-[var(--text-primary)]"
              }`}
            >
              <div className="col-span-1 flex items-center">
                <ProtocolBadge protocol={item.connection.protocol} compact />
              </div>

              <div className="col-span-3 min-w-0 flex items-center gap-1.5 pr-2">
                <button
                  type="button"
                  onClick={(e) => {
                    e.stopPropagation();
                    onToggleFavorite(item.connection.id, item.is_favorite);
                  }}
                  className="shrink-0 cursor-pointer"
                >
                  <Star
                    className={`w-3 h-3 ${
                      item.is_favorite
                        ? "text-amber-400 fill-amber-400"
                        : "text-[var(--text-muted)] opacity-40 group-hover:opacity-100"
                    }`}
                  />
                </button>
                <span className="font-medium truncate">{item.connection.name}</span>
                <StatusDot probe={probeStatuses.get(item.connection.id)} showLatency />
                {item.is_personal_in_shared && (
                  <Lock className="w-2.5 h-2.5 text-indigo-400 shrink-0" />
                )}
              </div>

              <div className="col-span-3 font-mono-code text-[11px] text-[var(--text-secondary)] truncate pr-2 allow-select">
                {endpoint}
              </div>

              <div className="col-span-2 min-w-0 pr-2">
                <PillBadge tone={item.source_vault_kind === "shared" ? "neutral" : "indigo"}>
                  <span className="truncate max-w-24">{vault?.name ?? "Coffre"}</span>
                </PillBadge>
              </div>

              <div className="col-span-1 min-w-0 truncate text-[10px] text-[var(--text-muted)]">
                {item.tag_names.length > 0 ? `#${item.tag_names[0]}` : "—"}
              </div>

              <div className="col-span-2 flex items-center justify-end gap-1 opacity-75 group-hover:opacity-100">
                <button
                  type="button"
                  onClick={(e) => {
                    e.stopPropagation();
                    onLaunch(item);
                  }}
                  title="Connecter"
                  className="p-1 rounded text-emerald-400 hover:bg-emerald-500/15 cursor-pointer"
                >
                  <Play className="w-3 h-3" />
                </button>
                <button
                  type="button"
                  onClick={(e) => {
                    e.stopPropagation();
                    onCopyHost(item.connection.host);
                  }}
                  title="Copier l'hôte"
                  className="p-1 rounded text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)] cursor-pointer"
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
                  className="p-1 rounded text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)] cursor-pointer"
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
                    className="p-1 rounded text-sky-400 hover:bg-sky-500/15 cursor-pointer"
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
