import { useMemo, useState } from "react";
import { ArrowLeft, Columns2, Plus, Rows2, Search, X } from "lucide-react";
import type { LayoutMode } from "../../hooks/useWorkspaceTabs";
import { formatHostPort, getProtocolMeta } from "../../lib/protocols";
import type { MergedConnection, SessionTab } from "../../types/models";
import { Button } from "../ui/Button";

interface SplitPickerPaneProps {
  layoutMode: LayoutMode;
  openSessions: SessionTab[];
  connections: MergedConnection[];
  hasPane1Tabs: boolean;
  onPickExistingSession: (sessionId: string) => void;
  onOpenConnectionInPane: (item: MergedConnection) => void;
  onDropTab: (tabId: string) => void;
  onCancelPicker?: () => void;
  onCloseSplit: () => void;
}

export function SplitPickerPane({
  layoutMode,
  openSessions,
  connections,
  hasPane1Tabs,
  onPickExistingSession,
  onOpenConnectionInPane,
  onDropTab,
  onCancelPicker,
  onCloseSplit,
}: SplitPickerPaneProps) {
  const [query, setQuery] = useState("");
  const [dragOver, setDragOver] = useState(false);

  const filteredConnections = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!q) return connections.slice(0, 30);
    return connections
      .filter((c) => {
        const proto = getProtocolMeta(c.connection.protocol).label.toLowerCase();
        return (
          c.connection.name.toLowerCase().includes(q) ||
          c.connection.host.toLowerCase().includes(q) ||
          proto.includes(q)
        );
      })
      .slice(0, 30);
  }, [connections, query]);

  const LayoutIcon = layoutMode === "split-vertical" ? Rows2 : Columns2;

  return (
    <div
      onDragOver={(e) => {
        if (e.dataTransfer.types.includes("application/malvision-tab")) {
          e.preventDefault();
          setDragOver(true);
        }
      }}
      onDragLeave={() => setDragOver(false)}
      onDrop={(e) => {
        setDragOver(false);
        const raw = e.dataTransfer.getData("application/malvision-tab");
        if (!raw) return;
        try {
          const parsed = JSON.parse(raw) as { tabId?: string };
          if (parsed.tabId) onDropTab(parsed.tabId);
        } catch {
          // Ignore invalid drag payload.
        }
      }}
      className={`flex-1 min-w-0 min-h-0 flex flex-col bg-[var(--bg-app)] p-4 overflow-y-auto transition-colors ${
        dragOver ? "bg-[var(--accent-soft)]/30 ring-2 ring-inset ring-[var(--accent)]" : ""
      }`}
    >
      <div className="w-full max-w-xl mx-auto flex flex-col gap-4">
        <div className="flex items-center justify-between gap-2 pb-2 border-b border-[var(--border-subtle)]">
          <div className="flex items-center gap-2 min-w-0">
            <div className="w-7 h-7 rounded-lg bg-[var(--accent-soft)] text-[var(--accent-hover)] flex items-center justify-center shrink-0">
              <LayoutIcon className="w-3.5 h-3.5" />
            </div>
            <div className="min-w-0">
              <h3 className="text-xs font-semibold text-[var(--text-primary)] truncate">
                Choisir quoi afficher dans ce panneau
              </h3>
              <p className="text-[11px] text-[var(--text-muted)] truncate">
                Sélectionnez un onglet ouvert, une connexion ou glissez un onglet ici
              </p>
            </div>
          </div>

          <div className="flex items-center gap-1.5 shrink-0">
            {hasPane1Tabs && onCancelPicker && (
              <Button
                size="xs"
                variant="secondary"
                icon={<ArrowLeft className="w-3 h-3" />}
                onClick={onCancelPicker}
              >
                Retour
              </Button>
            )}
            <Button
              size="xs"
              variant="ghost"
              icon={<X className="w-3 h-3" />}
              onClick={onCloseSplit}
            >
              Fermer le split
            </Button>
          </div>
        </div>

        <section className="flex flex-col gap-1.5">
          <span className="text-[10px] font-semibold uppercase tracking-wider text-[var(--text-muted)]">
            Onglets déjà ouverts ({openSessions.length})
          </span>
          {openSessions.length === 0 ? (
            <div className="rounded-lg border border-dashed border-[var(--border-subtle)] px-3 py-2.5 text-[11px] text-[var(--text-muted)]">
              Aucune autre session ouverte disponible pour le moment.
            </div>
          ) : (
            <div className="flex flex-col gap-1">
              {openSessions.map((s) => {
                const meta = getProtocolMeta(s.protocol);
                const statusDot =
                  s.status === "connected"
                    ? "bg-emerald-400"
                    : s.status === "connecting"
                      ? "bg-amber-400"
                      : s.status === "error"
                        ? "bg-rose-400"
                        : "bg-zinc-500";
                return (
                  <button
                    key={s.session_id}
                    type="button"
                    onClick={() => onPickExistingSession(s.session_id)}
                    className="motion-fast flex items-center gap-2.5 px-3 py-2 rounded-lg bg-[var(--bg-surface)] border border-[var(--border-subtle)] hover:border-[var(--accent)] hover:bg-[var(--bg-surface-hover)] text-left cursor-pointer"
                  >
                    <span
                      className="font-mono-code text-[10px] px-1.5 py-0.5 rounded font-semibold shrink-0"
                      style={{ color: meta.accent, backgroundColor: meta.softBg }}
                    >
                      {meta.badge}
                    </span>
                    <span className={`w-1.5 h-1.5 rounded-full shrink-0 ${statusDot}`} />
                    <span className="text-xs font-medium text-[var(--text-primary)] truncate">
                      {s.title}
                    </span>
                    <span className="ml-auto font-mono-code text-[11px] text-[var(--text-muted)] truncate">
                      {formatHostPort(s.host, s.protocol, s.port)}
                    </span>
                  </button>
                );
              })}
            </div>
          )}
        </section>

        <section className="flex flex-col gap-2">
          <span className="text-[10px] font-semibold uppercase tracking-wider text-[var(--text-muted)]">
            Ouvrir une connexion ici
          </span>
          <div className="relative">
            <Search className="w-3.5 h-3.5 text-[var(--text-muted)] absolute left-2.5 top-1/2 -translate-y-1/2 pointer-events-none" />
            <input
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              placeholder="Filtrer par nom, hôte ou protocole…"
              className="w-full h-8 pl-8 pr-3 rounded-lg bg-[var(--bg-input)] border border-[var(--border-strong)] text-xs text-[var(--text-primary)] focus:border-[var(--accent)] focus:outline-none"
            />
          </div>

          <div className="flex flex-col gap-1 max-h-64 overflow-y-auto pr-0.5">
            {filteredConnections.map((item) => {
              const meta = getProtocolMeta(item.connection.protocol);
              return (
                <button
                  key={item.connection.id}
                  type="button"
                  onClick={() => onOpenConnectionInPane(item)}
                  className="motion-fast flex items-center gap-2.5 px-3 py-1.5 rounded-lg bg-[var(--bg-surface)]/70 border border-[var(--border-subtle)] hover:border-[var(--accent)] hover:bg-[var(--bg-surface-hover)] text-left cursor-pointer"
                >
                  <span
                    className="font-mono-code text-[10px] px-1.5 py-0.5 rounded font-semibold shrink-0"
                    style={{ color: meta.accent, backgroundColor: meta.softBg }}
                  >
                    {meta.badge}
                  </span>
                  <span className="text-xs text-[var(--text-primary)] truncate">
                    {item.connection.name}
                  </span>
                  <span className="ml-auto font-mono-code text-[11px] text-[var(--text-muted)] truncate">
                    {formatHostPort(
                      item.connection.host,
                      item.connection.protocol,
                      item.connection.port,
                    )}
                  </span>
                  <Plus className="w-3.5 h-3.5 text-[var(--accent-hover)] shrink-0" />
                </button>
              );
            })}
            {filteredConnections.length === 0 && (
              <div className="px-3 py-3 text-center text-[11px] text-[var(--text-muted)]">
                Aucune connexion correspondante.
              </div>
            )}
          </div>
        </section>
      </div>
    </div>
  );
}
