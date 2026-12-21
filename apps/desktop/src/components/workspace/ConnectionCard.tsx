import { memo, useState } from "react";
import { Check, Copy, Lock, Play, Power, Star, User, Users, Zap } from "lucide-react";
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
  selectedTag: string | null;
  onSelect: () => void;
  onLaunch: () => void;
  onToggleFavorite: () => void;
  onClickTag: (tag: string) => void;
  onCopyHost: (host: string) => void;
  onSendWol?: () => void;
  onContextMenu: (x: number, y: number) => void;
}

export const ConnectionCard = memo(function ConnectionCard({
  item,
  probe,
  index = 0,
  selected,
  selectedTag,
  onSelect,
  onLaunch,
  onToggleFavorite,
  onClickTag,
  onCopyHost,
  onSendWol,
  onContextMenu,
}: ConnectionCardProps) {
  const spotlight = useSpotlight();
  const [copiedHost, setCopiedHost] = useState(false);
  const [starPopKey, setStarPopKey] = useState(0);
  const isStarred = item.is_favorite;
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
      className={`lg-card lg-card-interactive spotlight-card card-stagger-in group flex flex-col gap-2.5 rounded-2xl cursor-pointer hover:-translate-y-1 ${
        selected
          ? "!bg-[var(--accent-soft)] ring-1 ring-[var(--accent-ring)] shadow-[0_12px_32px_-8px_rgba(99,102,241,0.45)]"
          : ""
      }`}
    >
      <div className="relative z-10 flex items-start justify-between gap-2">
        <div className="flex items-center gap-2 min-w-0">
          <ProtocolBadge protocol={item.connection.protocol} />
          <span className="text-[13px] font-semibold text-[var(--text-primary)] truncate">
            {item.connection.name}
          </span>
          {item.connection.is_priority && (
            <span title="Connexion prioritaire (remontée en tête)" className="shrink-0">
              <Zap className="w-3 h-3 text-sky-400 fill-sky-400/25" />
            </span>
          )}
        </div>
        <div className="flex items-center gap-1.5 shrink-0">
          <StatusDot probe={probe} showLatency />
          <button
            key={starPopKey}
            type="button"
            onClick={(e) => {
              e.stopPropagation();
              setStarPopKey((k) => k + 1);
              onToggleFavorite();
            }}
            className="p-0.5 rounded-full hover:bg-[var(--bg-surface-hover)] cursor-pointer"
            title={isStarred ? "Retirer des favoris" : "Ajouter aux favoris"}
          >
            <Star
              className={`w-3.5 h-3.5 star-pop ${
                isStarred
                  ? "text-amber-400 fill-amber-400 drop-shadow-[0_0_8px_rgba(251,191,36,0.65)]"
                  : "text-[var(--text-muted)]"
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
            <span className="inline-flex items-center gap-1 max-w-28" title={item.vault_name}>
              {item.source_vault_kind === "shared" ? (
                <Users className="w-2.5 h-2.5 shrink-0 opacity-80" />
              ) : (
                <User className="w-2.5 h-2.5 shrink-0 opacity-80" />
              )}
              <span className="truncate">{item.vault_name}</span>
              {item.is_personal_in_shared && <Lock className="w-2.5 h-2.5 shrink-0" />}
            </span>
          </PillBadge>
          {item.tag_names.slice(0, 3).map((t) => {
            const active = selectedTag?.toLowerCase() === t.toLowerCase();
            return (
              <button
                key={t}
                type="button"
                onClick={(e) => {
                  e.stopPropagation();
                  onClickTag(t);
                }}
                title={`Filtrer par #${t}`}
                className={`motion-fast text-[10px] px-1.5 py-0.5 rounded-full border cursor-pointer ${
                  active
                    ? "bg-[var(--accent-soft)] border-[var(--accent-ring)] text-[var(--accent-hover)] font-medium shadow-[0_0_10px_rgba(99,102,241,0.28)]"
                    : "border-transparent text-[var(--text-muted)] hover:text-[var(--text-primary)] hover:bg-[var(--lg-card-hover-bg)] hover:border-[var(--border-subtle)]"
                }`}
              >
                #{t}
              </button>
            );
          })}
        </div>

        <div className="flex items-center gap-1 shrink-0 opacity-75 group-hover:opacity-100 transition-opacity duration-150">
          <button
            type="button"
            onClick={(e) => {
              e.stopPropagation();
              onCopyHost(item.connection.host);
              setCopiedHost(true);
              window.setTimeout(() => setCopiedHost(false), 1100);
            }}
            title="Copier l'hôte"
            className="motion-fast p-1.5 rounded-full text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] cursor-pointer"
          >
            {copiedHost ? (
              <Check className="w-3.5 h-3.5 text-emerald-400 check-pop" />
            ) : (
              <Copy className="w-3.5 h-3.5" />
            )}
          </button>
          {item.connection.wol && onSendWol && (
            <button
              type="button"
              onClick={(e) => {
                e.stopPropagation();
                onSendWol();
              }}
              title="Wake-on-LAN"
              className="motion-fast p-1.5 rounded-full text-sky-400 hover:bg-sky-500/18 cursor-pointer"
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
            className="motion-fast h-6 px-2.5 rounded-full bg-[var(--lg-pill-bg)] group-hover:btn-primary-glass border border-[var(--border-subtle)] group-hover:border-transparent text-[var(--text-secondary)] group-hover:text-white text-[11px] font-medium inline-flex items-center gap-1 cursor-pointer"
          >
            <Play className="w-3 h-3" />
            Connecter
          </button>
        </div>
      </div>
    </div>
  );
});
