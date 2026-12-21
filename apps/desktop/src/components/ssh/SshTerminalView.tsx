import {
  forwardRef,
  useCallback,
  useEffect,
  useImperativeHandle,
  useRef,
  useState,
} from "react";
import { listen } from "@tauri-apps/api/event";
import { Terminal } from "@xterm/xterm";
import "@xterm/xterm/css/xterm.css";
import { FitAddon } from "@xterm/addon-fit";
import { SearchAddon } from "@xterm/addon-search";
import { WebLinksAddon } from "@xterm/addon-web-links";
import { WebglAddon } from "@xterm/addon-webgl";
import { api } from "../../lib/api";
import type {
  HostKeyPromptInfo,
  SessionStatus,
  SshStatusEvent,
  TunnelStatusInfo,
} from "../../types/models";
import { SshHostKeyOverlay } from "./SshHostKeyOverlay";
import { SshDisconnectOverlay, SshSearchBar } from "./SshTerminalOverlays";
import {
  SSH_FONT_FAMILY,
  decodeBase64ToUint8Array,
  encodeBase64Utf8,
  getSearchDecorations,
  getXtermTheme,
  loadSavedFontSize,
  saveFontSize,
} from "./sshThemes";

export interface SshTerminalHandle {
  clear: () => void;
  toggleSearch: () => void;
  sendText: (text: string) => void;
  reconnect: (passphrase?: string | null) => void;
  focus: () => void;
}

interface SshTerminalViewProps {
  sessionId: string;
  isObscured?: boolean;
  onTunnelsChange: (tunnels: TunnelStatusInfo[]) => void;
  onCloseSession?: () => void;
}

export const SshTerminalView = forwardRef<SshTerminalHandle, SshTerminalViewProps>(
  function SshTerminalView({ sessionId, isObscured = false, onTunnelsChange, onCloseSession }, ref) {
    const containerRef = useRef<HTMLDivElement>(null);
    const termRef = useRef<Terminal | null>(null);
    const fitRef = useRef<FitAddon | null>(null);
    const searchRef = useRef<SearchAddon | null>(null);
    const searchInputRef = useRef<HTMLInputElement>(null);
    const onTunnelsChangeRef = useRef(onTunnelsChange);
    onTunnelsChangeRef.current = onTunnelsChange;
    const autoConnectAttemptedForRef = useRef<string | null>(null);
    const inFlightConnectRef = useRef(false);

    const [hostKeyPrompt, setHostKeyPrompt] = useState<HostKeyPromptInfo | null>(null);
    const [status, setStatus] = useState<SessionStatus>("connecting");
    const [statusDetail, setStatusDetail] = useState<string | null>(null);
    const [needsPassphrase, setNeedsPassphrase] = useState(false);
    const [passphraseInput, setPassphraseInput] = useState("");
    const [searchOpen, setSearchOpen] = useState(false);
    const [searchQuery, setSearchQuery] = useState("");
    const [searchResult, setSearchResult] = useState<{ index: number; count: number } | null>(null);

    const runSearch = useCallback(
      (query: string, dir: "next" | "prev", incremental: boolean) => {
        const addon = searchRef.current;
        if (!addon) return;
        if (!query) {
          addon.clearDecorations();
          setSearchResult(null);
          return;
        }
        const opts = {
          decorations: getSearchDecorations(),
          incremental,
        };
        if (dir === "prev") {
          addon.findPrevious(query, opts);
        } else {
          addon.findNext(query, opts);
        }
      },
      [],
    );

    const sendRawText = useCallback(
      (text: string) => {
        if (!text) return;
        void api.sshSendInput(sessionId, encodeBase64Utf8(text)).catch(() => {});
      },
      [sessionId],
    );

    const connectSession = useCallback(
      async (passphraseOverride: string | null = null) => {
        if (inFlightConnectRef.current) return;
        inFlightConnectRef.current = true;
        const term = termRef.current;
        const cols = Math.max(20, term?.cols ?? 80);
        const rows = Math.max(5, term?.rows ?? 24);
        setStatus("connecting");
        setStatusDetail(null);
        setNeedsPassphrase(false);
        try {
          const snap = await api.sshConnect(sessionId, cols, rows, passphraseOverride);
          if (term && snap.output_base64) {
            term.reset();
            term.write(decodeBase64ToUint8Array(snap.output_base64));
          }
          setStatus(snap.status);
          setStatusDetail(snap.last_error);
          setNeedsPassphrase(snap.needs_passphrase);
          setHostKeyPrompt(snap.pending_host_key);
          onTunnelsChangeRef.current(snap.tunnels);
        } catch (err) {
          setStatus("error");
          setStatusDetail(String(err));
        } finally {
          inFlightConnectRef.current = false;
        }
      },
      [sessionId],
    );

    useImperativeHandle(
      ref,
      () => ({
        clear: () => termRef.current?.clear(),
        toggleSearch: () => {
          setSearchOpen((prev) => {
            const next = !prev;
            if (next) window.setTimeout(() => searchInputRef.current?.focus(), 20);
            return next;
          });
        },
        sendText: (text: string) => {
          sendRawText(text);
          termRef.current?.focus();
        },
        reconnect: (pp = null) => {
          void api
            .sshDisconnect(sessionId)
            .catch(() => {})
            .finally(() => {
              termRef.current?.reset();
              void connectSession(pp);
            });
        },
        focus: () => termRef.current?.focus(),
      }),
      [connectSession, sendRawText],
    );

    useEffect(() => {
      const container = containerRef.current;
      if (!container) return;

      const term = new Terminal({
        fontFamily: SSH_FONT_FAMILY,
        fontSize: loadSavedFontSize(),
        lineHeight: 1.15,
        cursorBlink: true,
        cursorStyle: "bar",
        scrollback: 10_000,
        allowProposedApi: true,
        theme: getXtermTheme(),
      });
      const fitAddon = new FitAddon();
      const searchAddon = new SearchAddon();
      term.loadAddon(fitAddon);
      term.loadAddon(searchAddon);
      term.loadAddon(new WebLinksAddon());

      term.open(container);
      try {
        const webgl = new WebglAddon();
        webgl.onContextLoss(() => webgl.dispose());
        term.loadAddon(webgl);
      } catch {
        // Canvas/DOM renderer remains active if WebGL is unavailable.
      }

      fitAddon.fit();
      term.focus();
      termRef.current = term;
      fitRef.current = fitAddon;
      searchRef.current = searchAddon;

      const dataDisp = term.onData((data) => sendRawText(data));
      const searchDisp = searchAddon.onDidChangeResults(({ resultIndex, resultCount }) => {
        setSearchResult({ index: resultIndex, count: resultCount });
      });

      term.attachCustomKeyEventHandler((ev) => {
        if (ev.type !== "keydown") return true;
        const ctrl = ev.ctrlKey || ev.metaKey;
        const key = ev.key.toLowerCase();

        if (ctrl && !ev.shiftKey) {
          if (["k", "b", "w", ",", "tab"].includes(key) || ev.key === "\\" || /^[1-9]$/.test(ev.key)) {
            return false;
          }
          if (ev.key === "=" || ev.key === "+") {
            const next = saveFontSize((term.options.fontSize ?? 13) + 1);
            term.options.fontSize = next;
            fitAddon.fit();
            void api.sshResize(sessionId, term.cols, term.rows).catch(() => {});
            return false;
          }
          if (ev.key === "-") {
            const next = saveFontSize((term.options.fontSize ?? 13) - 1);
            term.options.fontSize = next;
            fitAddon.fit();
            void api.sshResize(sessionId, term.cols, term.rows).catch(() => {});
            return false;
          }
          if (ev.key === "0") {
            const next = saveFontSize(13);
            term.options.fontSize = next;
            fitAddon.fit();
            void api.sshResize(sessionId, term.cols, term.rows).catch(() => {});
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
          setSearchOpen(true);
          window.setTimeout(() => searchInputRef.current?.focus(), 20);
          return false;
        }
        return true;
      });

      let resizeTimer: number | undefined;
      const ro = new ResizeObserver(() => {
        window.clearTimeout(resizeTimer);
        resizeTimer = window.setTimeout(() => {
          try {
            fitAddon.fit();
            void api.sshResize(sessionId, term.cols, term.rows).catch(() => {});
          } catch {
            // Ignore resize during unmount.
          }
        }, 30);
      });
      ro.observe(container);

      const themeObserver = new MutationObserver(() => {
        term.options.theme = getXtermTheme();
      });
      themeObserver.observe(document.documentElement, {
        attributes: true,
        attributeFilter: ["data-theme"],
      });

      let disposed = false;
      const unlistenRefs: Array<() => void> = [];

      void Promise.all([
        listen<string>(`ssh:data:${sessionId}`, (ev) => {
          term.write(decodeBase64ToUint8Array(ev.payload));
        }),
        listen<HostKeyPromptInfo>(`ssh:hostkey:${sessionId}`, (ev) => {
          setHostKeyPrompt(ev.payload);
        }),
        listen<TunnelStatusInfo[]>(`ssh:tunnels:${sessionId}`, (ev) => {
          onTunnelsChangeRef.current(ev.payload);
        }),
        listen<SshStatusEvent>(`ssh:status:${sessionId}`, (ev) => {
          setStatus(ev.payload.status);
          setStatusDetail(ev.payload.detail);
          setNeedsPassphrase(ev.payload.needs_passphrase);
          if (ev.payload.status === "connected") setHostKeyPrompt(null);
        }),
      ]).then((fns) => {
        if (disposed) {
          for (const fn of fns) fn();
          return;
        }
        unlistenRefs.push(...fns);
        if (autoConnectAttemptedForRef.current !== sessionId) {
          autoConnectAttemptedForRef.current = sessionId;
          void connectSession(null);
        }
      });

      return () => {
        disposed = true;
        window.clearTimeout(resizeTimer);
        ro.disconnect();
        themeObserver.disconnect();
        dataDisp.dispose();
        searchDisp.dispose();
        for (const fn of unlistenRefs) fn();
        term.dispose();
        termRef.current = null;
        fitRef.current = null;
        searchRef.current = null;
      };
    }, [connectSession, sendRawText, sessionId]);

    useEffect(() => {
      if (isObscured) termRef.current?.blur();
    }, [isObscured]);

    const handleContextMenu = (e: React.MouseEvent) => {
      e.preventDefault();
      const term = termRef.current;
      if (!term) return;
      if (term.hasSelection()) {
        void navigator.clipboard.writeText(term.getSelection());
        term.clearSelection();
      } else {
        void navigator.clipboard.readText().then(sendRawText).catch(() => {});
      }
      term.focus();
    };

    const handleHostKeyDecision = (accept: boolean, remember: boolean) => {
      setHostKeyPrompt(null);
      void api.sshRespondHostKey(sessionId, accept, remember).catch((err) => {
        setStatus("error");
        setStatusDetail(String(err));
      });
    };

    return (
      <div
        className="flex-1 min-w-0 min-h-0 relative bg-[var(--bg-app)] p-1.5"
        onContextMenu={handleContextMenu}
      >
        <div ref={containerRef} className="w-full h-full overflow-hidden rounded" />

        {searchOpen && (
          <SshSearchBar
            inputRef={searchInputRef}
            query={searchQuery}
            result={searchResult}
            onQueryChange={(q) => {
              setSearchQuery(q);
              runSearch(q, "next", true);
            }}
            onFindNext={() => runSearch(searchQuery, "next", false)}
            onFindPrev={() => runSearch(searchQuery, "prev", false)}
            onClose={() => {
              searchRef.current?.clearDecorations();
              setSearchResult(null);
              setSearchOpen(false);
              termRef.current?.focus();
            }}
          />
        )}

        {hostKeyPrompt && (
          <SshHostKeyOverlay prompt={hostKeyPrompt} onDecision={handleHostKeyDecision} />
        )}

        {(status === "disconnected" || status === "error") && !hostKeyPrompt && (
          <SshDisconnectOverlay
            status={status}
            detail={statusDetail}
            needsPassphrase={needsPassphrase}
            passphraseInput={passphraseInput}
            onPassphraseChange={setPassphraseInput}
            onReconnect={() => {
              const pp = passphraseInput || null;
              setPassphraseInput("");
              void connectSession(pp);
            }}
            onCloseSession={onCloseSession}
          />
        )}
      </div>
    );
  },
);
