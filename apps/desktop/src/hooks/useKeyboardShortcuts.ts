import { useEffect, useRef } from "react";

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
  const handlersRef = useRef(handlers);
  handlersRef.current = handlers;

  useEffect(() => {
    if (handlers.enabled === false) return;
    const onKeyDown = (e: KeyboardEvent) => {
      const h = handlersRef.current;
      const ctrl = e.ctrlKey || e.metaKey;
      const key = e.key.toLowerCase();

      if (ctrl && e.shiftKey && key === "l") {
        e.preventDefault();
        h.onLockApp();
        return;
      }
      if (ctrl && key === "k") {
        e.preventDefault();
        h.onOpenPalette();
        return;
      }
      if (ctrl && key === "f") {
        e.preventDefault();
        h.onFocusSearch();
        return;
      }
      if (ctrl && key === "n") {
        e.preventDefault();
        h.onNewConnection();
        return;
      }
      if (ctrl && key === "b") {
        e.preventDefault();
        h.onToggleSidebar();
        return;
      }
      if (ctrl && (e.key === "\\" || e.code === "Backslash")) {
        e.preventDefault();
        h.onToggleSplit();
        return;
      }
      if (ctrl && key === "w") {
        e.preventDefault();
        h.onCloseActiveTab();
        return;
      }
      if (ctrl && e.key === "Tab") {
        e.preventDefault();
        h.onCycleTab(e.shiftKey ? -1 : 1);
        return;
      }
      if (ctrl && /^[1-9]$/.test(e.key)) {
        e.preventDefault();
        h.onSelectTabNumber(Number(e.key));
        return;
      }
      if (ctrl && e.key === ",") {
        e.preventDefault();
        h.onOpenSettings();
        return;
      }
      if (e.key === "Escape") {
        h.onEscape();
      }
    };

    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [handlers.enabled]);
}
