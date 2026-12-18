import { Copy, Lock, Play, Power, Star } from "lucide-react";
import { useSpotlight } from "../../hooks/useSpotlight";
import { formatHostPort } from "../../lib/protocols";
import { formatRelativeTime } from "../../lib/tree";
import type { HostProbeResult, MergedConnection } from "../../types/models";
import { PillBadge, ProtocolBadge } from "../ui/Badge";
import { StatusDot } from "../ui/StatusDot";

interface ConnectionCardProps {
  item: MergedConnection;
  probe?: HostProbeResult;
  index?: number;
  selected: boolean;
  onSelect: () => void;
  onLaunch: () => void;
  onToggleFavorite: () => void;
  onCopyHost: (host: string) => void;
  onSendWol?: () => void;
  onContextMenu: (x: number, y: number) => void;
}

export function ConnectionCard({
  item,
  probe,
  index = 0,
  selected,
  onSelect,
  onLaunch,
  onToggleFavorite,
  onCopyHost,
  onSendWol,
  onContextMenu,
}: ConnectionCardProps) {
  const spotlight = useSpotlight();
  const isStarred = item.is_favorite || item.is_pinned;
  const endpoint = formatHostPort(
    item.connection.host,
    item.connection.protocol,
    item.connection.port,
  );
  const delayMs = Math.min(index * 16, 180);

  return (
    <div
      onMouseMove={spotlight.onMouseMove}
      onMouseLeave={spotlight.onMouseLeave}
      onClick={onSelect}
      onDoubleClick={onLaunch}
      onContextMenu={(e) => {
        e.preventDefault();
        onContextMenu(e.clientX, e.clientY);
      }}
      style={{ padding: "var(--card-pad)", animationDelay: `${delayMs}ms` }}
      className={`glass-surface glass-surface-interactive spotlight-card card-stagger-in group flex flex-col gap-2.5 rounded-xl cursor-pointer ${
        selected
          ? "!bg-[var(--accent-soft)] !border-[var(--accent-ring)]"
          : ""
      }`}
    >
      <div className="relative z-10 flex items-start justify-between gap-2">
        <div className="flex items-center gap-2 min-w-0">
          <ProtocolBadge protocol={item.connection.protocol} />
          <span className="text-[13px] font-semibold text-[var(--text-primary)] truncate">
            {item.connection.name}
          </span>
        </div>
        <div className="flex items-center gap-1.5 shrink-0">
          <StatusDot probe={probe} showLatency />
          <button
            type="button"
            onClick={(e) => {
              e.stopPropagation();
              onToggleFavorite();
            }}
            className="p-0.5 rounded hover:bg-[var(--bg-surface-hover)] cursor-pointer"
            title={isStarred ? "Retirer des favoris" : "Ajouter aux favoris"}
          >
            <Star
              className={`w-3.5 h-3.5 transition-transform duration-150 hover:scale-110 ${
                isStarred ? "text-amber-400 fill-amber-400" : "text-[var(--text-muted)]"
              }`}
            />
          </button>
        </div>
      </div>

      <div className="relative z-10 flex items-center justify-between gap-2">
        <span className="font-mono-code text-xs text-[var(--text-secondary)] truncate allow-select">
          {endpoint}
        </span>
        {item.last_connected_at && (
          <span className="text-[10.5px] text-[var(--text-muted)] shrink-0">
            {formatRelativeTime(item.last_connected_at)}
          </span>
        )}
      </div>

      <div className="relative z-10 flex items-center justify-between gap-2 mt-auto pt-2 border-t border-[var(--border-subtle)]">
        <div className="flex items-center gap-1.5 min-w-0 flex-wrap">
          <PillBadge tone={item.source_vault_kind === "shared" ? "neutral" : "indigo"}>
            {item.is_personal_in_shared ? (
              <span className="inline-flex items-center gap-1">
                <Lock className="w-2.5 h-2.5" />
                Perso
              </span>
            ) : item.source_vault_kind === "shared" ? (
              "Partagé"
            ) : (
              "Perso"
            )}
          </PillBadge>
          {item.tag_names.slice(0, 2).map((t) => (
            <span key={t} className="text-[10px] text-[var(--text-muted)]">
              #{t}
            </span>
          ))}
        </div>

        <div className="flex items-center gap-1 shrink-0 opacity-65 group-hover:opacity-100 transition-opacity duration-150">
          <button
            type="button"
            onClick={(e) => {
              e.stopPropagation();
              onCopyHost(item.connection.host);
            }}
            title="Copier l'hôte"
            className="motion-fast p-1 rounded-md text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] cursor-pointer"
          >
            <Copy className="w-3.5 h-3.5" />
          </button>
          {item.connection.wol && onSendWol && (
            <button
              type="button"
              onClick={(e) => {
                e.stopPropagation();
                onSendWol();
              }}
              title="Wake-on-LAN"
              className="motion-fast p-1 rounded-md text-sky-400 hover:bg-sky-500/15 cursor-pointer"
            >
              <Power className="w-3.5 h-3.5" />
            </button>
          )}
          <button
            type="button"
            onClick={(e) => {
              e.stopPropagation();
              onLaunch();
            }}
            title="Connecter"
            className="motion-fast h-6 px-2 rounded-md bg-[var(--glass-surface-bg)] group-hover:bg-[var(--accent-soft)] border border-[var(--border-subtle)] group-hover:border-[var(--accent-ring)] text-[var(--text-secondary)] group-hover:text-[var(--accent-hover)] text-[11px] font-medium inline-flex items-center gap-1 cursor-pointer"
          >
            <Play className="w-3 h-3" />
            Ouvrir
          </button>
        </div>
      </div>
    </div>
  );
}
