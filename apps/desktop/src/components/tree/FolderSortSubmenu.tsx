import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import {
  ArrowDownAZ,
  ArrowUpDown,
  ArrowUpZA,
  Check,
  ChevronRight,
  Clock,
  Layers,
} from "lucide-react";
import type { FolderSortMode } from "../../types/models";
import { FOLDER_SORT_MODE_LABELS } from "../../utils/sortNames";

interface FolderSortSubmenuProps {
  currentMode: FolderSortMode | null | undefined;
  onSelect: (mode: FolderSortMode) => void;
}

const SUBMENU_WIDTH = 216;
const SUBMENU_EDGE_MARGIN = 8;

const SORT_OPTIONS: Array<{
  mode: FolderSortMode;
  icon: typeof ArrowDownAZ;
}> = [
  { mode: "name_asc", icon: ArrowDownAZ },
  { mode: "name_desc", icon: ArrowUpZA },
  { mode: "protocol_asc", icon: Layers },
  { mode: "last_connected_desc", icon: Clock },
];

export function FolderSortSubmenu({ currentMode, onSelect }: FolderSortSubmenuProps) {
  const [open, setOpen] = useState(false);
  const [coords, setCoords] = useState<{ left: number; top: number }>({ left: 0, top: 0 });
  const triggerRef = useRef<HTMLButtonElement>(null);
  const panelRef = useRef<HTMLDivElement>(null);
  const closeTimerRef = useRef<number | null>(null);

  const activeMode: FolderSortMode = currentMode ?? "name_asc";

  const clearCloseTimer = useCallback(() => {
    if (closeTimerRef.current !== null) {
      window.clearTimeout(closeTimerRef.current);
      closeTimerRef.current = null;
    }
  }, []);

  const scheduleClose = useCallback(() => {
    clearCloseTimer();
    closeTimerRef.current = window.setTimeout(() => {
      setOpen(false);
    }, 120);
  }, [clearCloseTimer]);

  const openSubmenu = useCallback(() => {
    clearCloseTimer();
    setOpen(true);
  }, [clearCloseTimer]);

  useEffect(() => {
    return () => {
      clearCloseTimer();
    };
  }, [clearCloseTimer]);

  useLayoutEffect(() => {
    if (!open || !triggerRef.current) return;
    const rect = triggerRef.current.getBoundingClientRect();
    const panelHeight = panelRef.current?.offsetHeight ?? 168;
    const spaceRight = window.innerWidth - rect.right - SUBMENU_EDGE_MARGIN;
    const left =
      spaceRight >= SUBMENU_WIDTH + 4
        ? rect.right + 4
        : Math.max(SUBMENU_EDGE_MARGIN, rect.left - SUBMENU_WIDTH - 4);
    const maxTop = Math.max(
      SUBMENU_EDGE_MARGIN,
      window.innerHeight - panelHeight - SUBMENU_EDGE_MARGIN,
    );
    const top = Math.min(Math.max(SUBMENU_EDGE_MARGIN, rect.top - 6), maxTop);
    setCoords({ left, top });
  }, [open]);

  return (
    <div
      className="relative select-none"
      onMouseEnter={openSubmenu}
      onMouseLeave={scheduleClose}
    >
      <button
        ref={triggerRef}
        type="button"
        onClick={() => (open ? setOpen(false) : openSubmenu())}
        aria-haspopup="menu"
        aria-expanded={open}
        className={`motion-fast w-full flex items-center justify-between gap-2 px-3 py-1.5 text-left cursor-pointer select-none ${
          open
            ? "bg-[var(--bg-surface-hover)] text-[var(--text-primary)]"
            : "text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)]"
        }`}
      >
        <span className="flex items-center gap-2 min-w-0">
          <ArrowUpDown className="w-3.5 h-3.5 text-[var(--accent-hover)] shrink-0" />
          <span className="truncate">Trier</span>
        </span>
        <ChevronRight className="w-3.5 h-3.5 text-[var(--text-muted)] shrink-0" />
      </button>

      {open &&
        createPortal(
          <div
            ref={panelRef}
            role="menu"
            onMouseEnter={clearCloseTimer}
            onMouseLeave={scheduleClose}
            className="lg-menu glass-modal-in z-[10000] rounded-2xl py-1.5 text-xs select-none"
            style={{
              position: "fixed",
              left: coords.left,
              top: coords.top,
              width: SUBMENU_WIDTH,
            }}
          >
            <div className="px-3 pt-1 pb-1.5 text-[10px] font-medium uppercase tracking-wider text-[var(--text-muted)] border-b border-[var(--border-subtle)] mb-1">
              Dossier &amp; sous-dossiers
            </div>
            {SORT_OPTIONS.map(({ mode, icon: Icon }) => {
              const isActive = activeMode === mode;
              return (
                <button
                  key={mode}
                  type="button"
                  role="menuitemradio"
                  aria-checked={isActive}
                  onClick={() => {
                    clearCloseTimer();
                    setOpen(false);
                    onSelect(mode);
                  }}
                  className="motion-fast w-full flex items-center justify-between gap-2 px-3 py-1.5 text-left cursor-pointer select-none text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)]"
                >
                  <span className="flex items-center gap-2 min-w-0">
                    <Icon
                      className={`w-3.5 h-3.5 shrink-0 ${
                        isActive ? "text-[var(--accent-hover)]" : "text-[var(--text-muted)]"
                      }`}
                    />
                    <span className={`truncate ${isActive ? "font-medium" : ""}`}>
                      {FOLDER_SORT_MODE_LABELS[mode]}
                    </span>
                  </span>
                  {isActive && (
                    <Check className="w-3.5 h-3.5 text-[var(--accent-hover)] shrink-0" />
                  )}
                </button>
              );
            })}
          </div>,
          document.body,
        )}
    </div>
  );
}
