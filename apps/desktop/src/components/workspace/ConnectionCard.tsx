import { Lock, Play, Power, Star } from "lucide-react";
import { formatHostPort } from "../../lib/protocols";
import { formatRelativeTime } from "../../lib/tree";
import type { HostProbeResult, MergedConnection } from "../../types/models";
import { PillBadge, ProtocolBadge } from "../ui/Badge";
import { StatusDot } from "../ui/StatusDot";

interface ConnectionCardProps {
  item: MergedConnection;
  probe?: HostProbeResult;
  viewMode: "grid" | "list";
  selected: boolean;
  onSelect: () => void;
  onLaunch: () => void;
  onToggleFavorite: () => void;
  onSendWol?: () => void;
  onContextMenu: (x: number, y: number) => void;
}

export function ConnectionCard({
  item,
  probe,
  viewMode,
  selected,
  onSelect,
  onLaunch,
  onToggleFavorite,
  onSendWol,
  onContextMenu,
}: ConnectionCardProps) {
  const endpoint = formatHostPort(
    item.connection.host,
    item.connection.protocol,
    item.connection.port,
  );

  if (viewMode === "list") {
    return (
      <div
        onClick={onSelect}
        onDoubleClick={onLaunch}
        onContextMenu={(e) => {
          e.preventDefault();
          onContextMenu(e.clientX, e.clientY);
        }}
        className={`motion-fast group flex items-center gap-3 px-3 py-2 rounded-lg border cursor-pointer ${
          selected
            ? "bg-[var(--accent-soft)] border-[var(--accent-ring)]"
            : "bg-[var(--bg-surface)] border-[var(--border-subtle)] hover:bg-[var(--bg-surface-hover)] hover:border-[var(--border-strong)]"
        }`}
      >
        <ProtocolBadge protocol={item.connection.protocol} />
        <StatusDot probe={probe} />
        <div className="min-w-0 flex-1 flex items-center gap-2">
          <span className="text-[13px] font-medium text-[var(--text-primary)] truncate">
            {item.connection.name}
          </span>
          {item.is_personal_in_shared && (
            <PillBadge tone="indigo">
              <Lock className="w-2.5 h-2.5" />
              Perso
            </PillBadge>
          )}
          {item.is_orphaned_parent && <PillBadge tone="amber">Orphelin</PillBadge>}
        </div>
        <span className="font-mono-code text-xs text-[var(--text-secondary)] truncate max-w-52">
          {endpoint}
        </span>
        <span className="hidden xl:inline text-[11px] text-[var(--text-muted)] w-24 text-right truncate">
          {item.connection.username ?? "—"}
        </span>
        <span className="hidden lg:inline text-[11px] text-[var(--text-muted)] w-24 text-right">
          {formatRelativeTime(item.last_connected_at)}
        </span>
        <div className="flex items-center gap-1 opacity-80 group-hover:opacity-100">
          <button
            type="button"
            onClick={(e) => {
              e.stopPropagation();
              onToggleFavorite();
            }}
            className="p-1 rounded hover:bg-[var(--bg-elevated)] cursor-pointer"
          >
            <Star
              className={`w-3.5 h-3.5 ${
                item.is_favorite || item.is_pinned
                  ? "text-amber-400 fill-amber-400"
                  : "text-[var(--text-muted)]"
              }`}
            />
          </button>
          <button
            type="button"
            onClick={(e) => {
              e.stopPropagation();
              onLaunch();
            }}
            title="Connecter"
            className="p-1 rounded text-emerald-400 hover:bg-emerald-500/15 cursor-pointer"
          >
            <Play className="w-3.5 h-3.5" />
          </button>
        </div>
      </div>
    );
  }

  return (
    <div
      onClick={onSelect}
      onDoubleClick={onLaunch}
      onContextMenu={(e) => {
        e.preventDefault();
        onContextMenu(e.clientX, e.clientY);
      }}
      style={{ padding: "var(--card-pad)", boxShadow: "var(--shadow-card)" }}
      className={`motion-fast group flex flex-col gap-2.5 rounded-xl border cursor-pointer ${
        selected
          ? "bg-[var(--accent-soft)] border-[var(--accent-ring)]"
          : "bg-[var(--bg-surface)] border-[var(--border-subtle)] hover:bg-[var(--bg-surface-hover)] hover:border-[var(--border-strong)]"
      }`}
    >
      <div className="flex items-start justify-between gap-2">
        <div className="flex items-center gap-2 min-w-0">
          <ProtocolBadge protocol={item.connection.protocol} />
          <StatusDot probe={probe} />
          <span className="text-[13px] font-semibold text-[var(--text-primary)] truncate">
            {item.connection.name}
          </span>
        </div>
        <div className="flex items-center gap-1 shrink-0">
          <button
            type="button"
            onClick={(e) => {
              e.stopPropagation();
              onToggleFavorite();
            }}
            className="p-0.5 rounded hover:bg-[var(--bg-elevated)] cursor-pointer"
          >
            <Star
              className={`w-3.5 h-3.5 ${
                item.is_favorite || item.is_pinned
                  ? "text-amber-400 fill-amber-400"
                  : "text-[var(--text-muted)]"
              }`}
            />
          </button>
        </div>
      </div>

      <div className="font-mono-code text-xs text-[var(--text-secondary)] truncate allow-select">
        {endpoint}
      </div>

      <div className="flex items-center justify-between gap-2 mt-auto pt-1 border-t border-[var(--border-subtle)]">
        <div className="flex items-center gap-1.5 min-w-0 flex-wrap">
          <PillBadge tone={item.source_vault_kind === "shared" ? "neutral" : "indigo"}>
            {item.is_personal_in_shared
              ? "🔒 Perso"
              : item.source_vault_kind === "shared"
                ? "Partagé"
                : "Perso"}
          </PillBadge>
          {item.is_orphaned_parent && <PillBadge tone="amber">Orphelin</PillBadge>}
        </div>

        <div className="flex items-center gap-1 shrink-0">
          {item.connection.wol && onSendWol && (
            <button
              type="button"
              onClick={(e) => {
                e.stopPropagation();
                onSendWol();
              }}
              title="Wake-on-LAN"
              className="motion-fast p-1 rounded text-sky-400 hover:bg-sky-500/15 cursor-pointer"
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
            className="motion-fast h-6 px-2 rounded bg-[var(--accent-soft)] hover:bg-[var(--accent)] text-[var(--accent-hover)] hover:text-white text-[11px] font-medium inline-flex items-center gap-1 cursor-pointer"
          >
            <Play className="w-3 h-3" />
            Lancer
          </button>
        </div>
      </div>
    </div>
  );
}
