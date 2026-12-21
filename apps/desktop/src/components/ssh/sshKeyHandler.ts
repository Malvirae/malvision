import type { Terminal } from "@xterm/xterm";
import type { FitAddon } from "@xterm/addon-fit";
import { api } from "../../lib/api";
import { shouldBlinkTerminalCursor } from "../../utils/terminalGuard";
import { saveFontSize } from "./sshThemes";

export interface SshCursorLifecycleOptions {
  term: Terminal;
  isFocusedRef: { current: boolean };
  isObscuredRef: { current: boolean };
}

/**
 * Binds focus, blur, and document visibility listeners so xterm cursor blinking
 * pauses automatically when the terminal is unfocused, obscured, or hidden.
 */
export function attachSshCursorLifecycle({
  term,
  isFocusedRef,
  isObscuredRef,
}: SshCursorLifecycleOptions): () => void {
  const syncCursorBlink = () => {
    term.options.cursorBlink = shouldBlinkTerminalCursor(
      isFocusedRef.current,
      isObscuredRef.current,
      document.hidden,
    );
  };
  const textarea = term.textarea;
  const onTermFocus = () => {
    isFocusedRef.current = true;
    syncCursorBlink();
  };
  const onTermBlur = () => {
    isFocusedRef.current = false;
    syncCursorBlink();
  };
  const onWinBlur = () => {
    isFocusedRef.current = false;
    syncCursorBlink();
  };
  const onWinFocus = () => {
    isFocusedRef.current = Boolean(textarea && document.activeElement === textarea);
    syncCursorBlink();
  };
  textarea?.addEventListener("focus", onTermFocus);
  textarea?.addEventListener("blur", onTermBlur);
  window.addEventListener("focus", onWinFocus);
  window.addEventListener("blur", onWinBlur);
  document.addEventListener("visibilitychange", syncCursorBlink);

  return () => {
    textarea?.removeEventListener("focus", onTermFocus);
    textarea?.removeEventListener("blur", onTermBlur);
    window.removeEventListener("focus", onWinFocus);
    window.removeEventListener("blur", onWinBlur);
    document.removeEventListener("visibilitychange", syncCursorBlink);
  };
}

export interface SshKeyHandlerOptions {
  term: Terminal;
  fitAddon: FitAddon;
  sessionId: string;
  sendRawText: (text: string) => void;
  onOpenSearch: () => void;
}

/**
 * Installs Malvision's custom keyboard shortcut handler on an xterm.js instance:
 * lets app-level shortcuts bubble through, handles font zoom (`Ctrl+=/-/0`),
 * clipboard (`Ctrl+Shift+C/V`), and terminal search (`Ctrl+Shift+F`).
 */
export function attachSshKeyHandler({
  term,
  fitAddon,
  sessionId,
  sendRawText,
  onOpenSearch,
}: SshKeyHandlerOptions): void {
  const applyZoom = (nextSize: number) => {
    const saved = saveFontSize(nextSize);
    term.options.fontSize = saved;
    fitAddon.fit();
    void api.sshResize(sessionId, term.cols, term.rows).catch(() => {});
  };

  term.attachCustomKeyEventHandler((ev) => {
    if (ev.type !== "keydown") return true;
    const ctrl = ev.ctrlKey || ev.metaKey;
    const key = ev.key.toLowerCase();

    if (ctrl && !ev.shiftKey) {
      if (["k", "b", "w", ",", "tab"].includes(key) || ev.key === "\\" || /^[1-9]$/.test(ev.key)) {
        return false;
      }
      if (ev.key === "=" || ev.key === "+") {
        applyZoom((term.options.fontSize ?? 13) + 1);
        return false;
      }
      if (ev.key === "-") {
        applyZoom((term.options.fontSize ?? 13) - 1);
        return false;
      }
      if (ev.key === "0") {
        applyZoom(13);
        return false;
      }
    }

    if (ctrl && ev.shiftKey && key === "c") {
      const sel = term.getSelection();
      if (sel) void navigator.clipboard.writeText(sel);
      return false;
    }
    if (ctrl && ev.shiftKey && key === "v") {
      void navigator.clipboard.readText().then(sendRawText).catch(() => {});
      return false;
    }
    if (ctrl && ev.shiftKey && key === "f") {
      onOpenSearch();
      return false;
    }
    return true;
  });
}
