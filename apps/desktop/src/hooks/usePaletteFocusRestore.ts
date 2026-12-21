import { useEffect, useRef, type RefObject } from "react";
import { api } from "../lib/api";
import { shouldFocusPaletteInput } from "../utils/focusGuard";

export function usePaletteFocusRestore(
  open: boolean,
  inputRef: RefObject<HTMLInputElement | null>,
  dialogRef: RefObject<HTMLDivElement | null>,
) {
  const previousFocusRef = useRef<HTMLElement | null>(null);
  const executedRef = useRef(false);

  useEffect(() => {
    if (!open) return;
    executedRef.current = false;
    previousFocusRef.current =
      document.activeElement instanceof HTMLElement ? document.activeElement : null;

    let cancelled = false;
    const focusSearch = () => {
      if (cancelled) return;
      const input = inputRef.current;
      const dialog = dialogRef.current;
      const active = document.activeElement;
      if (
        shouldFocusPaletteInput(
          true,
          active === input,
          Boolean(dialog && active && dialog.contains(active)),
        )
      ) {
        window.focus();
        input?.focus({ preventScroll: true });
      }
    };

    const rafId = window.requestAnimationFrame(focusSearch);
    const fallbackTimer = window.setTimeout(focusSearch, 45);
    void Promise.allSettled([
      api.rdpSetVisibleSessions("main", []),
      api.webSetVisibleSessions("main", []),
    ])
      .then(() => api.focusMainWebview("main").catch(() => {}))
      .then(() => {
        if (!cancelled) window.requestAnimationFrame(focusSearch);
      });

    return () => {
      cancelled = true;
      window.cancelAnimationFrame(rafId);
      window.clearTimeout(fallbackTimer);
      if (!executedRef.current) {
        const prev = previousFocusRef.current;
        if (prev && prev.isConnected && prev !== document.body) {
          window.requestAnimationFrame(() => prev.focus({ preventScroll: true }));
        }
      }
    };
  }, [dialogRef, inputRef, open]);

  return {
    markExecuted: () => {
      executedRef.current = true;
    },
  };
}
