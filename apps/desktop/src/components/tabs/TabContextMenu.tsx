import { useEffect, useRef, useState } from "react";
import {
  ArrowLeftRight,
  ChevronRight,
  Columns2,
  CopyPlus,
  ExternalLink,
  Plus,
  Rows2,
  X,
  XCircle,
} from "lucide-react";
import type { LayoutMode } from "../../hooks/useWorkspaceTabs";
import { HOME_TAB_ID } from "../../hooks/useWorkspaceTabs";
import { getProtocolMeta } from "../../lib/protocols";
import type { SessionTab } from "../../types/models";

export interface TabContextMenuState {
  tabId: string;
  paneIndex: 0 | 1;
  x: number;
  y: number;
}

interface TabContextMenuProps {
  menu: TabContextMenuState | null;
  layoutMode: LayoutMode;
  openSessions: SessionTab[];
  onClose: () => void;
  onDuplicate: (sessionId: string) => void;
  onMoveToOtherPane: (sessionId: string, targetPane: 0 | 1) => void;
  onSplitWithSession: (
    mode: "split-horizontal" | "split-vertical",
    primaryTabId: string,
    secondarySessionId: string,
  ) => void;
  onSplitWithPicker: (mode: "split-horizontal" | "split-vertical", primaryTabId: string) => void;
  onDetach: (sessionId: string) => void;
  onCloseOthers: (paneIndex: 0 | 1, keepTabId: string) => void;
  onCloseTab: (sessionId: string) => void;
}

export function TabContextMenu({
  menu,
  layoutMode,
  openSessions,
  onClose,
  onDuplicate,
  onMoveToOtherPane,
  onSplitWithSession,
  onSplitWithPicker,
  onDetach,
  onCloseOthers,
  onCloseTab,
}: TabContextMenuProps) {
  const ref = useRef<HTMLDivElement>(null);
  const [subMenu, setSubMenu] = useState<"split-horizontal" | "split-vertical" | null>(null);

  useEffect(() => {
    setSubMenu(null);
    if (!menu) return;
    const onDown = (e: MouseEvent) => {
      if (ref.current && !ref.current.contains(e.target as Node)) onClose();
    };
    window.addEventListener("mousedown", onDown);
    return () => window.removeEventListener("mousedown", onDown);
  }, [menu, onClose]);

  if (!menu) return null;

  const isHome = menu.tabId === HOME_TAB_ID;
  const left = Math.min(menu.x, window.innerWidth - 240);
  const top = Math.min(menu.y, window.innerHeight - 280);
  const otherPane: 0 | 1 = menu.paneIndex === 0 ? 1 : 0;
  const otherOpenSessions = openSessions.filter(
    (s) => s.window_label === "main" && s.session_id !== menu.tabId,
  );
  const subLeft = left + 228 > window.innerWidth - 16 ? -228 : 228;

  return (
    <div
      ref={ref}
      className="animate-modal-in fixed z-[85] w-56 rounded-lg bg-[var(--bg-elevated)] border border-[var(--border-strong)] py-1 text-xs"
      style={{ left, top, boxShadow: "var(--shadow-popover)" }}
    >
      {!isHome && (
        <>
          <Row
            icon={<CopyPlus className="w-3.5 h-3.5 text-indigo-400" />}
            label="Dupliquer la session"
            onClick={() => {
              onDuplicate(menu.tabId);
              onClose();
            }}
          />
          {layoutMode !== "single" && (
            <Row
              icon={<ArrowLeftRight className="w-3.5 h-3.5 text-sky-400" />}
              label="Déplacer dans l'autre panneau"
              onClick={() => {
                onMoveToOtherPane(menu.tabId, otherPane);
                onClose();
              }}
            />
          )}
        </>
      )}

      {(["split-horizontal", "split-vertical"] as const).map((mode) => (
        <div
          key={mode}
          className="relative"
          onMouseEnter={() => setSubMenu(mode)}
        >
          <button
            type="button"
            onClick={() => setSubMenu((cur) => (cur === mode ? null : mode))}
            className="motion-fast w-full flex items-center gap-2 px-3 py-1.5 text-left text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] cursor-pointer"
          >
            {mode === "split-horizontal" ? (
              <Columns2 className="w-3.5 h-3.5 shrink-0" />
            ) : (
              <Rows2 className="w-3.5 h-3.5 shrink-0" />
            )}
            <span className="truncate flex-1">
              {mode === "split-horizontal"
                ? "Split côte à côte avec…"
                : "Split haut / bas avec…"}
            </span>
            <ChevronRight className="w-3.5 h-3.5 text-[var(--text-muted)] shrink-0" />
          </button>

          {subMenu === mode && (
            <div
              className="animate-modal-in absolute top-0 w-56 rounded-lg bg-[var(--bg-elevated)] border border-[var(--border-strong)] py-1 text-xs"
              style={{ left: subLeft, boxShadow: "var(--shadow-popover)" }}
            >
              {otherOpenSessions.map((s) => {
                const meta = getProtocolMeta(s.protocol);
                return (
                  <button
                    key={s.session_id}
                    type="button"
                    onClick={() => {
                      onSplitWithSession(mode, menu.tabId, s.session_id);
                      onClose();
                    }}
                    className="motion-fast w-full flex items-center gap-2 px-3 py-1.5 text-left text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] cursor-pointer"
                  >
                    <span
                      className="font-mono-code text-[9px] px-1 py-0.5 rounded font-semibold shrink-0"
                      style={{ color: meta.accent, backgroundColor: meta.softBg }}
                    >
                      {meta.badge}
                    </span>
                    <span className="truncate">{s.title}</span>
                  </button>
                );
              })}
              {otherOpenSessions.length > 0 && (
                <div className="my-1 border-t border-[var(--border-subtle)]" />
              )}
              <Row
                icon={<Plus className="w-3.5 h-3.5 text-[var(--accent-hover)]" />}
                label="Choisir une connexion…"
                onClick={() => {
                  onSplitWithPicker(mode, menu.tabId);
                  onClose();
                }}
              />
            </div>
          )}
        </div>
      ))}

      {!isHome && (
        <>
          <Row
            icon={<ExternalLink className="w-3.5 h-3.5 text-emerald-400" />}
            label="Détacher dans une fenêtre"
            onClick={() => {
              onDetach(menu.tabId);
              onClose();
            }}
          />
          <div className="my-1 border-t border-[var(--border-subtle)]" />
          <Row
            icon={<XCircle className="w-3.5 h-3.5" />}
            label="Fermer les autres onglets"
            onClick={() => {
              onCloseOthers(menu.paneIndex, menu.tabId);
              onClose();
            }}
          />
          <Row
            icon={<X className="w-3.5 h-3.5 text-rose-400" />}
            label="Fermer"
            danger
            onClick={() => {
              onCloseTab(menu.tabId);
              onClose();
            }}
          />
        </>
      )}
    </div>
  );
}

function Row({
  icon,
  label,
  danger = false,
  onClick,
}: {
  icon: React.ReactNode;
  label: string;
  danger?: boolean;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      className={`motion-fast w-full flex items-center gap-2 px-3 py-1.5 text-left cursor-pointer ${
        danger
          ? "text-rose-400 hover:bg-rose-500/15"
          : "text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)]"
      }`}
    >
      {icon}
      <span className="truncate">{label}</span>
    </button>
  );
}
