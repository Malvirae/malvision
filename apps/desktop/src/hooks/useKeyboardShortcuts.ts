import { useEffect } from "react";

interface ShortcutHandlers {
  enabled?: boolean;
  onOpenPalette: () => void;
  onFocusSearch: () => void;
  onNewConnection: () => void;
  onOpenSettings: () => void;
  onLockApp: () => void;
  onToggleSidebar: () => void;
  onToggleSplit: () => void;
  onCloseActiveTab: () => void;
  onCycleTab: (delta: 1 | -1) => void;
  onSelectTabNumber: (oneBasedIndex: number) => void;
  onEscape: () => void;
}

export function useKeyboardShortcuts(handlers: ShortcutHandlers) {
  useEffect(() => {
    if (handlers.enabled === false) return;
    const onKeyDown = (e: KeyboardEvent) => {
      const ctrl = e.ctrlKey || e.metaKey;
      const key = e.key.toLowerCase();

      if (ctrl && e.shiftKey && key === "l") {
        e.preventDefault();
        handlers.onLockApp();
        return;
      }
      if (ctrl && key === "k") {
        e.preventDefault();
        handlers.onOpenPalette();
        return;
      }
      if (ctrl && key === "f") {
        e.preventDefault();
        handlers.onFocusSearch();
        return;
      }
      if (ctrl && key === "n") {
        e.preventDefault();
        handlers.onNewConnection();
        return;
      }
      if (ctrl && key === "b") {
        e.preventDefault();
        handlers.onToggleSidebar();
        return;
      }
      if (ctrl && (e.key === "\\" || e.code === "Backslash")) {
        e.preventDefault();
        handlers.onToggleSplit();
        return;
      }
      if (ctrl && key === "w") {
        e.preventDefault();
        handlers.onCloseActiveTab();
        return;
      }
      if (ctrl && e.key === "Tab") {
        e.preventDefault();
        handlers.onCycleTab(e.shiftKey ? -1 : 1);
        return;
      }
      if (ctrl && /^[1-9]$/.test(e.key)) {
        e.preventDefault();
        handlers.onSelectTabNumber(Number(e.key));
        return;
      }
      if (ctrl && e.key === ",") {
        e.preventDefault();
        handlers.onOpenSettings();
        return;
      }
      if (e.key === "Escape") {
        handlers.onEscape();
      }
    };

    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [handlers]);
}
