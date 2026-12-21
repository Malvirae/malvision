import { useCallback, useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import {
  ArrowLeft,
  ArrowRight,
  ExternalLink,
  EyeOff,
  Lock,
  RotateCw,
  ShieldAlert,
} from "lucide-react";
import { api } from "../../lib/api";
import type { WebBounds, WebNavEvent } from "../../types/models";
import { PillBadge } from "../ui/Badge";

interface WebSessionViewProps {
  sessionId: string;
  windowLabel: string;
  initialUrl: string;
  isolatedSession: boolean;
  ignoreCertErrors: boolean;
  isObscured: boolean;
  onNotify?: (title: string, tone: "info" | "success" | "error", detail?: string) => void;
}

export function WebSessionView({
  sessionId,
  windowLabel,
  initialUrl,
  isolatedSession,
  ignoreCertErrors,
  isObscured,
  onNotify,
}: WebSessionViewProps) {
  const surfaceRef = useRef<HTMLDivElement>(null);
  const onNotifyRef = useRef(onNotify);
  onNotifyRef.current = onNotify;
  const openAttemptedForRef = useRef<string | null>(null);
  const pendingOpenRef = useRef(false);
  const rafRef = useRef<number | null>(null);
  const lastBoundsRef = useRef<WebBounds>({ x: 0, y: 0, width: 100, height: 100 });
  const lastSyncedRef = useRef<{
    x: number;
    y: number;
    width: number;
    height: number;
    visible: boolean;
    windowLabel: string;
  } | null>(null);

  const [urlInput, setUrlInput] = useState(initialUrl);
  const [opened, setOpened] = useState(false);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);

  const measureLogicalBounds = useCallback((): WebBounds | null => {
    const el = surfaceRef.current;
    if (!el) return null;
    const rect = el.getBoundingClientRect();
    if (rect.width < 50 || rect.height < 50) return null;
    const measured: WebBounds = {
      x: Math.round(rect.left),
      y: Math.round(rect.top),
      width: Math.max(100, Math.round(rect.width)),
      height: Math.max(100, Math.round(rect.height)),
    };
    lastBoundsRef.current = measured;
    return measured;
  }, []);

  const syncBounds = useCallback(
    (visible: boolean) => {
      if (rafRef.current !== null) cancelAnimationFrame(rafRef.current);
      rafRef.current = requestAnimationFrame(() => {
        rafRef.current = null;
        const b = measureLogicalBounds();
        if (!b) return;
        const prev = lastSyncedRef.current;
        if (
          prev &&
          prev.windowLabel === windowLabel &&
          prev.visible === visible &&
          (!visible ||
            (prev.x === b.x &&
              prev.y === b.y &&
              prev.width === b.width &&
              prev.height === b.height))
        ) {
          return;
        }
        lastSyncedRef.current = {
          x: b.x,
          y: b.y,
          width: b.width,
          height: b.height,
          visible,
          windowLabel,
        };
        void api.webSyncBounds(sessionId, windowLabel, b, visible).catch(() => {});
      });
    },
    [measureLogicalBounds, sessionId, windowLabel],
  );

  const openWeb = useCallback(async () => {
    const bounds = measureLogicalBounds();
    if (!bounds) {
      pendingOpenRef.current = true;
      return;
    }
    pendingOpenRef.current = false;
    try {
      const created = await api.webOpen(sessionId, windowLabel, bounds, !isObscured);
      lastSyncedRef.current = null;
      setUrlInput(created.current_url);
      setOpened(true);
      setErrorMsg(null);
      syncBounds(!isObscured);
    } catch (err) {
      setErrorMsg(String(err));
      onNotifyRef.current?.("Impossible d'ouvrir la page Web", "error", String(err));
    }
  }, [isObscured, measureLogicalBounds, sessionId, syncBounds, windowLabel]);

  useEffect(() => {
    let mounted = true;
    const uNav = listen<WebNavEvent>(`web:nav:${sessionId}`, (ev) => {
      if (mounted) setUrlInput(ev.payload.url);
    });

    void (async () => {
      const snap = await api.webGetSnapshot(sessionId).catch(() => null);
      if (!mounted) return;
      if (snap?.open) {
        setUrlInput(snap.current_url);
        setOpened(true);
        syncBounds(!isObscured);
      } else if (openAttemptedForRef.current !== sessionId) {
        openAttemptedForRef.current = sessionId;
        await openWeb();
      }
    })();

    return () => {
      mounted = false;
      void uNav.then((fn) => fn());
      if (rafRef.current !== null) cancelAnimationFrame(rafRef.current);
      lastSyncedRef.current = null;
      void api.webSyncBounds(sessionId, windowLabel, lastBoundsRef.current, false).catch(() => {});
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [sessionId]);

  useEffect(() => {
    if (opened) {
      syncBounds(!isObscured);
    }
  }, [isObscured, opened, syncBounds, windowLabel]);

  useEffect(() => {
    const el = surfaceRef.current;
    if (!el) return;
    const trigger = () => {
      if (pendingOpenRef.current && measureLogicalBounds()) {
        void openWeb();
        return;
      }
      if (opened) {
        syncBounds(!isObscured);
      }
    };
    const ro = new ResizeObserver(trigger);
    ro.observe(el);
    window.addEventListener("resize", trigger);
    return () => {
      ro.disconnect();
      window.removeEventListener("resize", trigger);
    };
  }, [isObscured, measureLogicalBounds, openWeb, opened, syncBounds]);

  const navigate = async () => {
    try {
      const resolved = await api.webNavigate(sessionId, urlInput);
      setUrlInput(resolved);
      setErrorMsg(null);
    } catch (err) {
      onNotifyRef.current?.("URL invalide", "error", String(err));
    }
  };

  return (
    <div className="flex-1 min-w-0 min-h-0 flex flex-col bg-[var(--bg-app)]">
      <div className="h-9 shrink-0 px-2.5 border-b border-[var(--border-subtle)] bg-[var(--bg-sidebar)] flex items-center gap-1.5">
        <button
          type="button"
          onClick={() => void api.webAction(sessionId, "back").catch(() => {})}
          title="Précédent"
          className="h-6 w-6 rounded inline-flex items-center justify-center text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] cursor-pointer"
        >
          <ArrowLeft className="w-3.5 h-3.5" />
        </button>
        <button
          type="button"
          onClick={() => void api.webAction(sessionId, "forward").catch(() => {})}
          title="Suivant"
          className="h-6 w-6 rounded inline-flex items-center justify-center text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] cursor-pointer"
        >
          <ArrowRight className="w-3.5 h-3.5" />
        </button>
        <button
          type="button"
          onClick={() => void api.webAction(sessionId, "reload").catch(() => {})}
          title="Recharger"
          className="h-6 w-6 rounded inline-flex items-center justify-center text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] cursor-pointer"
        >
          <RotateCw className="w-3.5 h-3.5" />
        </button>

        <input
          value={urlInput}
          onChange={(e) => setUrlInput(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Enter") void navigate();
          }}
          className="flex-1 min-w-0 h-6 px-2.5 rounded bg-[var(--bg-input)] border border-[var(--border-subtle)] font-mono-code text-[11px] text-[var(--text-primary)] focus:border-[var(--accent)] focus:outline-none"
        />

        {isolatedSession && (
          <PillBadge tone="emerald">
            <Lock className="w-3 h-3 shrink-0" />
            Session isolée
          </PillBadge>
        )}
        {ignoreCertErrors && (
          <PillBadge tone="amber">
            <ShieldAlert className="w-3 h-3 shrink-0" />
            Certs ignorés
          </PillBadge>
        )}

        <button
          type="button"
          onClick={() => void api.webAction(sessionId, "open_external").catch(() => {})}
          title="Ouvrir dans le navigateur externe"
          className="h-6 px-2 rounded inline-flex items-center gap-1 text-[11px] text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-surface-hover)] cursor-pointer whitespace-nowrap shrink-0"
        >
          <ExternalLink className="w-3 h-3 shrink-0" />
          Navigateur
        </button>
      </div>

      <div ref={surfaceRef} className="relative flex-1 min-w-0 min-h-0 bg-[var(--bg-app)]">
        {isObscured && (
          <div className="absolute inset-0 z-20 flex flex-col items-center justify-center gap-2 bg-[var(--bg-app)] text-xs text-[var(--text-secondary)]">
            <EyeOff className="w-5 h-5 text-[var(--accent-hover)]" />
            <span>Onglet Web en pause visuelle — fermez le panneau pour reprendre</span>
          </div>
        )}
        {errorMsg && (
          <div className="absolute inset-0 z-20 flex items-center justify-center p-4 text-xs text-rose-400">
            {errorMsg}
          </div>
        )}
      </div>
    </div>
  );
}
