import { useEffect } from "react";

interface ShortcutHandlers {
  onOpenPalette: () => void;
  onFocusSearch: () => void;
  onNewConnection: () => void;
  onOpenSettings: () => void;
  onEscape: () => void;
}

export function useKeyboardShortcuts(handlers: ShortcutHandlers) {
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      const ctrl = e.ctrlKey || e.metaKey;
      const key = e.key.toLowerCase();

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
