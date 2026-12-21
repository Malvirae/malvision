import { useState } from "react";
import { ArrowLeftRight, Columns2, Home, Plus, Rows2, X } from "lucide-react";
import type { LayoutMode } from "../../hooks/useWorkspaceTabs";
import { HOME_TAB_ID } from "../../hooks/useWorkspaceTabs";
import { getProtocolMeta } from "../../lib/protocols";
import type { SessionTab } from "../../types/models";

interface TabBarProps {
  paneIndex: 0 | 1;
  tabs: string[];
  activeTabId: string;
  sessionsMap: Map<string, SessionTab>;
  layoutMode: LayoutMode;
  isFocused: boolean;
  onSelectTab: (tabId: string) => void;
  onCloseTab: (tabId: string) => void;
  onContextMenuTab: (tabId: string, x: number, y: number) => void;
  onDropTabFromOtherPane: (tabId: string) => void;
  onSplitHorizontal: () => void;
  onSplitVertical: () => void;
  onSwapPanes?: () => void;
  onSwitchOrientation?: () => void;
  onOpenSplitPicker?: () => void;
  onCloseSplit?: () => void;
  onOpenPalette: () => void;
}

export function TabBar({
  paneIndex,
  tabs,
  activeTabId,
  sessionsMap,
  layoutMode,
  isFocused,
  onSelectTab,
  onCloseTab,
  onContextMenuTab,
  onDropTabFromOtherPane,
  onSplitHorizontal,
  onSplitVertical,
  onSwapPanes,
  onSwitchOrientation,
  onOpenSplitPicker,
  onCloseSplit,
  onOpenPalette,
}: TabBarProps) {
  const [dragOver, setDragOver] = useState(false);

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
          const parsed = JSON.parse(raw) as { tabId: string; sourcePane: number };
          if (parsed.tabId && parsed.sourcePane !== paneIndex) {
            onDropTabFromOtherPane(parsed.tabId);
          }
        } catch {
          // Ignore malformed drop payload.
        }
      }}
      className={`relative z-10 h-[56px] shrink-0 flex items-center justify-between px-3 border-b border-[var(--border-subtle)] select-none transition-colors ${
        dragOver ? "ring-1 ring-inset ring-[var(--accent)]" : ""
      } ${layoutMode !== "single" && isFocused ? "border-b-[var(--accent-ring)]" : ""}`}
    >
      <div className="flex items-center gap-1.5 overflow-x-auto min-w-0 flex-1 pr-2 h-full">
        {tabs.map((tabId) => {
          const active = tabId === activeTabId;
          if (tabId === HOME_TAB_ID) {
            return (
              <button
                key={tabId}
                type="button"
                onClick={() => onSelectTab(tabId)}
                onContextMenu={(e) => {
                  e.preventDefault();
                  onContextMenuTab(tabId, e.clientX, e.clientY);
                }}
                className={`motion-fast h-8 px-3 rounded-full inline-flex items-center gap-1.5 text-xs leading-none shrink-0 cursor-pointer ${
                  active
                    ? "lg-tab-active text-[var(--text-primary)] font-medium"
                    : "text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--lg-card-hover-bg)]"
                }`}
              >
                <Home className="relative z-10 w-3.5 h-3.5 text-[var(--accent-hover)] shrink-0" />
                <span className="relative z-10 inline-flex items-center leading-none">
                  Accueil
                </span>
              </button>
            );
          }

          const session = sessionsMap.get(tabId);
          if (!session) return null;
          const meta = getProtocolMeta(session.protocol);
          const statusDot =
            session.status === "connected"
              ? "bg-emerald-400"
              : session.status === "connecting"
                ? "bg-amber-400"
                : session.status === "error"
                  ? "bg-rose-400"
                  : "bg-zinc-500";

          return (
            <div
              key={tabId}
              draggable
              onDragStart={(e) => {
                e.dataTransfer.setData(
                  "application/malvision-tab",
                  JSON.stringify({ tabId, sourcePane: paneIndex }),
                );
              }}
              onMouseDown={(e) => {
                if (e.button === 1) {
                  e.preventDefault();
                  onCloseTab(tabId);
                }
              }}
              onClick={() => onSelectTab(tabId)}
              onContextMenu={(e) => {
                e.preventDefault();
                onContextMenuTab(tabId, e.clientX, e.clientY);
              }}
              title={`${session.title} — ${session.host}${session.port ? `:${session.port}` : ""}`}
              style={
                active
                  ? {
                      boxShadow: `inset 0 1px 0.5px var(--glass-highlight-strong), 0 6px 20px -4px ${meta.accent}3a`,
                    }
                  : undefined
              }
              className={`motion-fast group h-8 max-w-52 pl-2 pr-1.5 rounded-full inline-flex items-center gap-1.5 text-xs leading-none shrink-0 cursor-pointer ${
                active
                  ? "lg-tab-active text-[var(--text-primary)] font-medium"
                  : "text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--lg-card-hover-bg)]"
              }`}
            >
              <span
                className="relative z-10 h-[18px] px-1.5 rounded-full inline-flex items-center justify-center font-mono-code text-[9.5px] font-semibold leading-none shrink-0"
                style={{ color: meta.accent, backgroundColor: meta.softBg }}
              >
                {meta.badge}
              </span>
              <span className={`relative z-10 w-1.5 h-1.5 rounded-full shrink-0 ${statusDot}`} />
              <span className="relative z-10 block min-w-0 truncate leading-[1.2]">
                {session.title}
              </span>
              <button
                type="button"
                onClick={(e) => {
                  e.stopPropagation();
                  onCloseTab(tabId);
                }}
                aria-label={`Fermer ${session.title}`}
                className="relative z-10 h-4 w-4 rounded-full inline-flex items-center justify-center opacity-55 group-hover:opacity-100 hover:bg-[var(--bg-surface-hover)] text-[var(--text-muted)] hover:text-[var(--text-primary)] cursor-pointer shrink-0"
              >
                <X className="w-3 h-3" />
              </button>
            </div>
          );
        })}
      </div>

      <div className="flex items-center gap-0.5 shrink-0">
        {paneIndex === 0 && (
          <>
            {layoutMode !== "single" && onSwapPanes && (
              <button
                type="button"
                onClick={onSwapPanes}
                title="Inverser les panneaux"
                className="motion-fast h-7 w-7 rounded-lg inline-flex items-center justify-center text-[var(--text-muted)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] cursor-pointer"
              >
                <ArrowLeftRight className="w-3.5 h-3.5" />
              </button>
            )}
            {layoutMode !== "single" && onSwitchOrientation && (
              <button
                type="button"
                onClick={onSwitchOrientation}
                title={
                  layoutMode === "split-horizontal"
                    ? "Passer en split haut / bas"
                    : "Passer en split côte à côte"
                }
                className="motion-fast h-7 w-7 rounded-lg inline-flex items-center justify-center text-[var(--text-muted)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] cursor-pointer"
              >
                {layoutMode === "split-horizontal" ? (
                  <Rows2 className="w-3.5 h-3.5" />
                ) : (
                  <Columns2 className="w-3.5 h-3.5" />
                )}
              </button>
            )}
            <button
              type="button"
              onClick={onSplitHorizontal}
              title="Split côte à côte (Ctrl+\)"
              className={`motion-fast h-7 w-7 rounded-lg inline-flex items-center justify-center cursor-pointer ${
                layoutMode === "split-horizontal"
                  ? "bg-[var(--accent-soft)] text-[var(--accent-hover)]"
                  : "text-[var(--text-muted)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)]"
              }`}
            >
              <Columns2 className="w-3.5 h-3.5" />
            </button>
            <button
              type="button"
              onClick={onSplitVertical}
              title="Split haut / bas"
              className={`motion-fast h-7 w-7 rounded-lg inline-flex items-center justify-center cursor-pointer ${
                layoutMode === "split-vertical"
                  ? "bg-[var(--accent-soft)] text-[var(--accent-hover)]"
                  : "text-[var(--text-muted)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)]"
              }`}
            >
              <Rows2 className="w-3.5 h-3.5" />
            </button>
          </>
        )}
        <button
          type="button"
          onClick={paneIndex === 1 && onOpenSplitPicker ? onOpenSplitPicker : onOpenPalette}
          title={
            paneIndex === 1
              ? "Choisir quoi afficher dans ce panneau"
              : "Ouvrir rapidement (Ctrl+K)"
          }
          className="motion-fast h-7 w-7 rounded-lg inline-flex items-center justify-center text-[var(--text-muted)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] cursor-pointer"
        >
          <Plus className="w-3.5 h-3.5" />
        </button>
        {paneIndex === 1 && onCloseSplit && (
          <button
            type="button"
            onClick={onCloseSplit}
            title="Fermer le panneau divisé"
            className="motion-fast h-7 w-7 rounded-lg inline-flex items-center justify-center text-[var(--text-muted)] hover:text-rose-400 hover:bg-rose-500/15 cursor-pointer"
          >
            <X className="w-3.5 h-3.5" />
          </button>
        )}
      </div>
    </div>
  );
}
