import { useEffect, useRef } from "react";
import {
  ArrowLeftRight,
  Columns2,
  CopyPlus,
  ExternalLink,
  Rows2,
  X,
  XCircle,
} from "lucide-react";
import type { LayoutMode } from "../../hooks/useWorkspaceTabs";
import { HOME_TAB_ID } from "../../hooks/useWorkspaceTabs";

export interface TabContextMenuState {
  tabId: string;
  paneIndex: 0 | 1;
  x: number;
  y: number;
}

interface TabContextMenuProps {
  menu: TabContextMenuState | null;
  layoutMode: LayoutMode;
  onClose: () => void;
  onDuplicate: (sessionId: string) => void;
  onMoveToOtherPane: (sessionId: string, targetPane: 0 | 1) => void;
  onSplitMode: (mode: "split-horizontal" | "split-vertical", tabId: string) => void;
  onDetach: (sessionId: string) => void;
  onCloseOthers: (paneIndex: 0 | 1, keepTabId: string) => void;
  onCloseTab: (sessionId: string) => void;
}

export function TabContextMenu({
  menu,
  layoutMode,
  onClose,
  onDuplicate,
  onMoveToOtherPane,
  onSplitMode,
  onDetach,
  onCloseOthers,
  onCloseTab,
}: TabContextMenuProps) {
  const ref = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!menu) return;
    const onDown = (e: MouseEvent) => {
      if (ref.current && !ref.current.contains(e.target as Node)) onClose();
    };
    window.addEventListener("mousedown", onDown);
    return () => window.removeEventListener("mousedown", onDown);
  }, [menu, onClose]);

  if (!menu) return null;

  const isHome = menu.tabId === HOME_TAB_ID;
  const left = Math.min(menu.x, window.innerWidth - 230);
  const top = Math.min(menu.y, window.innerHeight - 260);
  const otherPane: 0 | 1 = menu.paneIndex === 0 ? 1 : 0;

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
      <Row
        icon={<Columns2 className="w-3.5 h-3.5" />}
        label="Split côte à côte"
        onClick={() => {
          onSplitMode("split-horizontal", menu.tabId);
          onClose();
        }}
      />
      <Row
        icon={<Rows2 className="w-3.5 h-3.5" />}
        label="Split haut / bas"
        onClick={() => {
          onSplitMode("split-vertical", menu.tabId);
          onClose();
        }}
      />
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
