import {
  forwardRef,
  useCallback,
  useEffect,
  useImperativeHandle,
  useRef,
  useState,
} from "react";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { EyeOff, Maximize2, Monitor, RefreshCw } from "lucide-react";
import { api } from "../../lib/api";
import type { RdpBounds, RdpStatusEvent, SessionStatus } from "../../types/models";
import { Button } from "../ui/Button";

export interface RdpSessionHandle {
  sendAction: (action: "ctrl_alt_del" | "ctrl_alt_end" | "fullscreen" | "focus") => void;
  reconnect: () => void;
}

interface RdpSessionViewProps {
  sessionId: string;
  windowLabel: string;
  isObscured: boolean;
  onNotify?: (title: string, tone: "info" | "success" | "error", detail?: string) => void;
}

export const RdpSessionView = forwardRef<RdpSessionHandle, RdpSessionViewProps>(
  function RdpSessionView({ sessionId, windowLabel, isObscured, onNotify }, ref) {
    const surfaceRef = useRef<HTMLDivElement>(null);
    const onNotifyRef = useRef(onNotify);
    onNotifyRef.current = onNotify;
    const autoConnectAttemptedForRef = useRef<string | null>(null);
    const pendingConnectRef = useRef(false);
    const inFlightConnectRef = useRef(false);
    const rafRef = useRef<number | null>(null);
    const lastBoundsRef = useRef<RdpBounds>({ x: 0, y: 0, width: 100, height: 100 });

    const [status, setStatus] = useState<SessionStatus>("connecting");
    const [statusDetail, setStatusDetail] = useState<string | null>("Connexion RDP…");
    const [disconnectCode, setDisconnectCode] = useState<number | null>(null);
    const [isFullscreen, setIsFullscreen] = useState(false);
    const [restoreTick, setRestoreTick] = useState(0);

    const measurePhysicalBounds = useCallback((): RdpBounds | null => {
      const el = surfaceRef.current;
      if (!el) return null;
      const rect = el.getBoundingClientRect();
      if (rect.width < 50 || rect.height < 50) return null;
      const dpr = window.devicePixelRatio || 1;
      const measured: RdpBounds = {
        x: Math.round(rect.left * dpr),
        y: Math.round(rect.top * dpr),
        width: Math.max(100, Math.round(rect.width * dpr)),
        height: Math.max(100, Math.round(rect.height * dpr)),
      };
      lastBoundsRef.current = measured;
      return measured;
    }, []);

    const syncBounds = useCallback(
      (visible: boolean) => {
        if (rafRef.current !== null) cancelAnimationFrame(rafRef.current);
        rafRef.current = requestAnimationFrame(() => {
          rafRef.current = null;
          const b = measurePhysicalBounds();
          if (!b) return;
          void api.rdpSyncBounds(sessionId, windowLabel, b, visible).catch(() => {});
        });
      },
      [measurePhysicalBounds, sessionId, windowLabel],
    );

    const connectRdp = useCallback(async () => {
      if (inFlightConnectRef.current) return;
      const bounds = measurePhysicalBounds();
      if (!bounds) {
        pendingConnectRef.current = true;
        return;
      }
      pendingConnectRef.current = false;
      inFlightConnectRef.current = true;
      setStatus("connecting");
      setStatusDetail("Ouverture de la session RDP…");
      setDisconnectCode(null);
      try {
        const snap = await api.rdpConnect(sessionId, windowLabel, bounds);
        setStatus(snap.status);
        setStatusDetail(snap.last_error);
        setDisconnectCode(snap.disconnect_code);
        setIsFullscreen(snap.fullscreen);
        syncBounds(!isObscured && snap.status === "connected" && !snap.fullscreen);
      } catch (err) {
        setStatus("error");
        setStatusDetail(String(err));
        onNotifyRef.current?.("Erreur connexion RDP", "error", String(err));
      } finally {
        inFlightConnectRef.current = false;
      }
    }, [isObscured, measurePhysicalBounds, sessionId, syncBounds, windowLabel]);

    useImperativeHandle(
      ref,
      () => ({
        sendAction: (action) => {
          void api
            .rdpSendAction(sessionId, action)
            .catch((e) => onNotifyRef.current?.("Action RDP impossible", "error", String(e)));
        },
        reconnect: () => {
          void api
            .rdpDisconnect(sessionId)
            .catch(() => {})
            .finally(() => {
              void connectRdp();
            });
        },
      }),
      [connectRdp, sessionId],
    );

    useEffect(() => {
      let mounted = true;
      const uStatus = listen<RdpStatusEvent>(`rdp:status:${sessionId}`, (ev) => {
        if (!mounted) return;
        setStatus(ev.payload.status);
        setStatusDetail(ev.payload.detail);
        setDisconnectCode(ev.payload.disconnect_code);
        setIsFullscreen(ev.payload.fullscreen);
        if (ev.payload.status === "connected" || !ev.payload.fullscreen) {
          setRestoreTick((n) => n + 1);
        }
      });

      void (async () => {
        const snap = await api.rdpGetSnapshot(sessionId).catch(() => null);
        if (!mounted) return;
        if (snap && snap.active) {
          setStatus(snap.status);
          setStatusDetail(snap.last_error);
          setDisconnectCode(snap.disconnect_code);
          setIsFullscreen(snap.fullscreen);
          setRestoreTick((n) => n + 1);
          syncBounds(!isObscured && snap.status === "connected" && !snap.fullscreen);
        } else if (snap && (snap.status === "error" || snap.status === "disconnected")) {
          setStatus(snap.status);
          setStatusDetail(snap.last_error);
          setDisconnectCode(snap.disconnect_code);
          setIsFullscreen(false);
        } else if (autoConnectAttemptedForRef.current !== sessionId) {
          autoConnectAttemptedForRef.current = sessionId;
          await connectRdp();
        }
      })();

      return () => {
        mounted = false;
        void uStatus.then((fn) => fn());
        if (rafRef.current !== null) cancelAnimationFrame(rafRef.current);
        void api.rdpSyncBounds(sessionId, windowLabel, lastBoundsRef.current, false).catch(() => {});
      };
      // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [sessionId]);

    useEffect(() => {
      syncBounds(!isObscured && status === "connected" && !isFullscreen);
    }, [isObscured, isFullscreen, restoreTick, status, syncBounds, windowLabel]);

    useEffect(() => {
      const el = surfaceRef.current;
      if (!el) return;
      const trigger = () => {
        if (pendingConnectRef.current && measurePhysicalBounds()) {
          void connectRdp();
          return;
        }
        syncBounds(!isObscured && status === "connected" && !isFullscreen);
      };
      const ro = new ResizeObserver(trigger);
      ro.observe(el);
      window.addEventListener("resize", trigger);
      const win = getCurrentWindow();
      const unlistenMove = win.onMoved(trigger);
      const unlistenFocus = win.onFocusChanged(trigger);
      return () => {
        ro.disconnect();
        window.removeEventListener("resize", trigger);
        void unlistenMove.then((fn) => fn());
        void unlistenFocus.then((fn) => fn());
      };
    }, [connectRdp, isObscured, isFullscreen, measurePhysicalBounds, status, syncBounds]);

    const showPausedOverlay = isObscured && status === "connected" && !isFullscreen;
    const showFullscreenOverlay = isFullscreen && status === "connected";
    const showStatusOverlay = status !== "connected";

    return (
      <div
        ref={surfaceRef}
        className="relative flex-1 min-w-0 min-h-0 bg-[#050608] overflow-hidden select-none"
      >
        {showPausedOverlay && (
          <div className="absolute inset-0 z-20 flex flex-col items-center justify-center gap-2 bg-[#090A0D] text-xs text-[var(--text-secondary)]">
            <EyeOff className="w-5 h-5 text-[var(--accent-hover)]" />
            <span>Session RDP en pause visuelle — fermez le panneau pour reprendre</span>
          </div>
        )}

        {showFullscreenOverlay && (
          <div className="absolute inset-0 z-20 flex flex-col items-center justify-center gap-3 bg-[#090A0D] text-xs text-[var(--text-secondary)]">
            <Maximize2 className="w-5 h-5 text-[var(--accent-hover)]" />
            <span>Session RDP affichée en plein écran natif Windows</span>
            <Button
              size="sm"
              variant="secondary"
              onClick={() => void api.rdpSendAction(sessionId, "fullscreen").catch(() => {})}
            >
              Quitter le plein écran
            </Button>
          </div>
        )}

        {showStatusOverlay && (
          <div className="absolute inset-0 z-20 flex items-center justify-center bg-black/65 p-4">
            <div
              className="animate-modal-in w-full max-w-md rounded-xl bg-[var(--bg-elevated)] border border-[var(--border-strong)] p-5 flex flex-col gap-3 text-xs"
              style={{ boxShadow: "var(--shadow-popover)" }}
            >
              <div className="flex items-center gap-2 font-semibold text-sm text-[var(--text-primary)]">
                <Monitor className="w-4 h-4 text-[var(--accent-hover)]" />
                {status === "connecting"
                  ? "Connexion RDP en cours…"
                  : status === "error"
                    ? "Connexion RDP interrompue"
                    : "Session RDP terminée"}
              </div>
              {statusDetail && (
                <p className="text-[var(--text-secondary)] leading-relaxed break-words">
                  {statusDetail}
                </p>
              )}
              {disconnectCode !== null && (
                <div className="font-mono-code text-[11px] text-[var(--text-muted)]">
                  Code de déconnexion RDP : {disconnectCode}
                </div>
              )}
              {status !== "connecting" && (
                <div className="flex justify-end">
                  <Button
                    size="sm"
                    variant="primary"
                    icon={<RefreshCw className="w-3.5 h-3.5" />}
                    onClick={() => {
                      void api
                        .rdpDisconnect(sessionId)
                        .catch(() => {})
                        .finally(() => void connectRdp());
                    }}
                  >
                    Reconnecter
                  </Button>
                </div>
              )}
            </div>
          </div>
        )}
      </div>
    );
  },
);
