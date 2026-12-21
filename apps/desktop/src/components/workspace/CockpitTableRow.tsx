import { memo, type MouseEvent } from "react";
import { Check, Copy, KeyRound, Lock, Play, Power, Star, User, Users, Zap } from "lucide-react";
import { formatHostPort } from "../../lib/protocols";
import type { HostProbeResult, MergedConnection } from "../../types/models";
import { PillBadge, ProtocolBadge } from "../ui/Badge";
import { StatusDot } from "../ui/StatusDot";

interface CockpitTableRowProps {
  item: MergedConnection;
  probe?: HostProbeResult;
  vaultName: string;
  selected: boolean;
  selectedTag: string | null;
  copiedKey: "host" | "sec" | null;
  starPopped: boolean;
  delayMs: number;
  onMouseMove: (e: MouseEvent<HTMLElement>) => void;
  onMouseLeave: (e: MouseEvent<HTMLElement>) => void;
  onSelect: (id: string) => void;
  onLaunch: (item: MergedConnection) => void;
  onToggleFavorite: (id: string, current: boolean) => void;
  onClickTag: (tag: string) => void;
  onCopyHost: (id: string, host: string) => void;
  onCopyPassword: (id: string) => void;
  onSendWol: (item: MergedConnection) => void;
  onContextMenu: (item: MergedConnection, x: number, y: number) => void;
}

export const CockpitTableRow = memo(function CockpitTableRow({
  item,
  probe,
  vaultName,
  selected,
  selectedTag,
  copiedKey,
  starPopped,
  delayMs,
  onMouseMove,
  onMouseLeave,
  onSelect,
  onLaunch,
  onToggleFavorite,
  onClickTag,
  onCopyHost,
  onCopyPassword,
  onSendWol,
  onContextMenu,
}: CockpitTableRowProps) {
  const isStarred = item.is_favorite;
  const endpoint = formatHostPort(
    item.connection.host,
    item.connection.protocol,
    item.connection.port,
  );
  const isP2p =
    item.connection.protocol === "anydesk" || item.connection.protocol === "rustdesk";

  return (
    <div
      onMouseMove={onMouseMove}
      onMouseLeave={onMouseLeave}
      style={{ animationDelay: `${delayMs}ms` }}
      onClick={() => onSelect(item.connection.id)}
      onDoubleClick={() => onLaunch(item)}
      onContextMenu={(e) => {
        e.preventDefault();
        onContextMenu(item, e.clientX, e.clientY);
      }}
      className={`lg-card lg-card-interactive spotlight-card card-stagger-in group grid grid-cols-12 items-center h-10 px-3.5 rounded-xl text-xs cursor-pointer hover:-translate-y-[1px] ${
        selected
          ? "!bg-[var(--accent-soft)] ring-1 ring-[var(--accent-ring)] shadow-[0_0_24px_-6px_rgba(99,102,241,0.45)]"
          : ""
      }`}
    >
      <div className="relative z-10 col-span-1 flex items-center">
        <ProtocolBadge protocol={item.connection.protocol} compact />
      </div>

      <div className="relative z-10 col-span-3 min-w-0 flex items-center gap-1.5 pr-2">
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
            key={starPopped ? "pop" : "idle"}
            className={`w-3.5 h-3.5 transition-transform duration-150 hover:scale-110 ${
              starPopped ? "star-pop" : ""
            } ${
              isStarred
                ? "text-amber-400 fill-amber-400 drop-shadow-[0_0_8px_rgba(251,191,36,0.65)]"
                : "text-[var(--text-muted)] opacity-35 group-hover:opacity-100"
            }`}
          />
        </button>
        <span className="font-medium truncate">{item.connection.name}</span>
        {item.connection.is_priority && (
          <span title="Connexion prioritaire (remontée en tête)" className="shrink-0">
            <Zap className="w-3 h-3 text-sky-400 fill-sky-400/25" />
          </span>
        )}
        {item.is_personal_in_shared && (
          <Lock className="w-2.5 h-2.5 text-indigo-400 shrink-0" />
        )}
        {item.tag_names.slice(0, 2).map((t) => {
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
              className={`motion-fast hidden sm:inline-flex items-center px-1.5 py-0.5 rounded-full text-[9.5px] border shrink-0 cursor-pointer ${
                active
                  ? "bg-[var(--accent-soft)] border-[var(--accent-ring)] text-[var(--accent-hover)] font-medium"
                  : "border-transparent bg-[var(--lg-pill-bg)] text-[var(--text-muted)] hover:text-[var(--text-primary)] hover:border-[var(--border-subtle)]"
              }`}
            >
              #{t}
            </button>
          );
        })}
      </div>

      <div className="relative z-10 col-span-3 font-mono-code text-[11px] text-[var(--text-secondary)] truncate pr-2 allow-select">
        {endpoint}
      </div>

      <div className="relative z-10 col-span-2 flex items-center gap-1.5 min-w-0 pr-2">
        {isP2p ? (
          <span className="text-[10.5px] text-[var(--text-muted)]">P2P</span>
        ) : probe && probe.state !== "not_applicable" ? (
          <StatusDot probe={probe} showLatency size="sm" />
        ) : (
          <span className="text-[10.5px] text-[var(--text-muted)]">—</span>
        )}
      </div>

      <div className="relative z-10 col-span-1 min-w-0 pr-1.5">
        <PillBadge tone={item.source_vault_kind === "shared" ? "neutral" : "indigo"}>
          <span className="inline-flex items-center gap-1 max-w-16" title={vaultName}>
            {item.source_vault_kind === "shared" ? (
              <Users className="w-2.5 h-2.5 shrink-0 opacity-80" />
            ) : (
              <User className="w-2.5 h-2.5 shrink-0 opacity-80" />
            )}
            <span className="truncate">{vaultName}</span>
          </span>
        </PillBadge>
      </div>

      <div className="relative z-10 col-span-2 flex items-center justify-end gap-1 opacity-0 translate-x-2 group-hover:opacity-100 group-hover:translate-x-0 transition-[opacity,transform] duration-200 ease-[cubic-bezier(0.16,1,0.3,1)]">
        <button
          type="button"
          onClick={(e) => {
            e.stopPropagation();
            onLaunch(item);
          }}
          title="Connecter"
          className="motion-fast p-1.5 rounded-full text-emerald-400 hover:bg-emerald-500/18 cursor-pointer"
        >
          <Play className="w-3.5 h-3.5" />
        </button>
        <button
          type="button"
          onClick={(e) => {
            e.stopPropagation();
            onCopyHost(item.connection.id, item.connection.host);
          }}
          title="Copier l'hôte"
          className="motion-fast p-1.5 rounded-full text-[var(--text-secondary)] hover:bg-[var(--bg-surface-hover)] hover:text-[var(--text-primary)] cursor-pointer"
        >
          {copiedKey === "host" ? (
            <Check className="w-3 h-3 text-emerald-400 check-pop" />
          ) : (
            <Copy className="w-3 h-3" />
          )}
        </button>
        <button
          type="button"
          onClick={(e) => {
            e.stopPropagation();
            onCopyPassword(item.connection.id);
          }}
          title="Copier le secret"
          className="motion-fast p-1.5 rounded-full text-[var(--text-secondary)] hover:bg-[var(--bg-surface-hover)] hover:text-[var(--text-primary)] cursor-pointer"
        >
          {copiedKey === "sec" ? (
            <Check className="w-3 h-3 text-emerald-400 check-pop" />
          ) : (
            <KeyRound className="w-3 h-3" />
          )}
        </button>
        {item.connection.wol && (
          <button
            type="button"
            onClick={(e) => {
              e.stopPropagation();
              onSendWol(item);
            }}
            title="Wake-on-LAN"
            className="motion-fast p-1.5 rounded-full text-sky-400 hover:bg-sky-500/18 cursor-pointer"
          >
            <Power className="w-3 h-3" />
          </button>
        )}
      </div>
    </div>
  );
});
