import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { netApi } from "../lib/netApi";
import type {
  HostProbeResult,
  MergedConnection,
  WolOnlineEvent,
  WolWaitTick,
  WolWatchState,
} from "../types/models";
import type { ToastAction, ToastTone } from "./useToasts";

export function useNetworkProbes({
  connections,
  pushToast,
  onLaunchConnection,
}: {
  connections: MergedConnection[];
  pushToast: (
    title: string,
    tone?: ToastTone,
    detail?: string,
    durationMs?: number,
    action?: ToastAction,
  ) => void;
  onLaunchConnection: (item: MergedConnection) => void;
}) {
  const [statuses, setStatuses] = useState<Map<string, HostProbeResult>>(new Map());
  const [isScanning, setIsScanning] = useState(false);
  const [wolWatches, setWolWatches] = useState<Map<string, WolWatchState>>(new Map());

  const connectionsRef = useRef(connections);
  connectionsRef.current = connections;
  const onLaunchRef = useRef(onLaunchConnection);
  onLaunchRef.current = onLaunchConnection;
  const pushToastRef = useRef(pushToast);
  pushToastRef.current = pushToast;
  const wolUnlistenersRef = useRef<Map<string, UnlistenFn[]>>(new Map());

  const cleanupWolListeners = useCallback((connectionId: string) => {
    const list = wolUnlistenersRef.current.get(connectionId);
    if (list) {
      for (const fn of list) fn();
      wolUnlistenersRef.current.delete(connectionId);
    }
  }, []);

  useEffect(() => {
    let active = true;
    void netApi
      .getProbeStatuses()
      .then((list) => {
        if (!active) return;
        const next = new Map<string, HostProbeResult>();
        for (const r of list) next.set(r.connection_id, r);
        setStatuses(next);
      })
      .catch(() => {});

    const unlisten = listen<HostProbeResult[]>("net:probe-results", (ev) => {
      if (!active) return;
      setStatuses((prev) => {
        const next = new Map(prev);
        for (const r of ev.payload) next.set(r.connection_id, r);
        return next;
      });
    });

    const mapRef = wolUnlistenersRef.current;
    return () => {
      active = false;
      void unlisten.then((fn) => fn());
      for (const fns of mapRef.values()) {
        for (const fn of fns) fn();
      }
      mapRef.clear();
    };
  }, []);

  const refreshAll = useCallback(async () => {
    setIsScanning(true);
    try {
      const res = await netApi.probeAllNow();
      setStatuses((prev) => {
        const next = new Map(prev);
        for (const r of res) next.set(r.connection_id, r);
        return next;
      });
    } catch (err) {
      pushToastRef.current("Erreur scan réseau", "error", String(err));
    } finally {
      setIsScanning(false);
    }
  }, []);

  const probeOne = useCallback(async (connectionId: string) => {
    setStatuses((prev) => {
      const next = new Map(prev);
      const existing = prev.get(connectionId);
      next.set(connectionId, {
        connection_id: connectionId,
        state: "checking",
        latency_ms: existing?.latency_ms ?? null,
        checked_at: new Date().toISOString(),
        detail: null,
      });
      return next;
    });
    try {
      const res = await netApi.probeConnection(connectionId);
      setStatuses((prev) => {
        const next = new Map(prev);
        next.set(connectionId, res);
        return next;
      });
    } catch (err) {
      pushToastRef.current("Sonde impossible", "error", String(err));
    }
  }, []);

  const cancelWake = useCallback(
    async (connectionId: string) => {
      cleanupWolListeners(connectionId);
      setWolWatches((prev) => {
        const next = new Map(prev);
        next.delete(connectionId);
        return next;
      });
      await netApi.wolCancelWait(connectionId).catch(() => {});
    },
    [cleanupWolListeners],
  );

  const wakeAndWait = useCallback(
    async (item: MergedConnection) => {
      const connId = item.connection.id;
      cleanupWolListeners(connId);

      setWolWatches((prev) => {
        const next = new Map(prev);
        next.set(connId, {
          waiting: true,
          elapsedSecs: 0,
          attempt: 1,
          detail: "Magic Packet envoyé…",
        });
        return next;
      });

      const uProg = await listen<WolWaitTick>(`net:wol-progress:${connId}`, (ev) => {
        const tick = ev.payload;
        if (!tick.online && tick.attempt === 0) {
          cleanupWolListeners(connId);
          setWolWatches((prev) => {
            const next = new Map(prev);
            next.delete(connId);
            return next;
          });
          if (tick.detail && !tick.detail.includes("annulé")) {
            pushToastRef.current("Wake-on-LAN", "info", `${item.connection.name} : ${tick.detail}`);
          }
          return;
        }
        setWolWatches((prev) => {
          const next = new Map(prev);
          next.set(connId, {
            waiting: true,
            elapsedSecs: tick.elapsed_secs,
            attempt: tick.attempt,
            detail: tick.detail,
          });
          return next;
        });
      });

      const uOnline = await listen<WolOnlineEvent>(`net:wol-online:${connId}`, (ev) => {
        cleanupWolListeners(connId);
        setWolWatches((prev) => {
          const next = new Map(prev);
          next.delete(connId);
          return next;
        });
        const lat = ev.payload.latency_ms !== null ? ` (${ev.payload.latency_ms} ms)` : "";
        const targetConn = connectionsRef.current.find((c) => c.connection.id === connId) ?? item;
        pushToastRef.current(
          `${ev.payload.name} est en ligne${lat}`,
          "success",
          `${ev.payload.host}:${ev.payload.port} répond désormais.`,
          12_000,
          {
            label: "Connecter",
            onClick: () => onLaunchRef.current(targetConn),
          },
        );
      });

      wolUnlistenersRef.current.set(connId, [uProg, uOnline]);

      try {
        await netApi.wolWakeAndWait(connId);
        pushToastRef.current(
          "Wake-on-LAN",
          "info",
          `Paquet Wake-on-LAN envoyé à ${item.connection.name} — attente du réveil en cours…`,
        );
      } catch (err) {
        cleanupWolListeners(connId);
        setWolWatches((prev) => {
          const next = new Map(prev);
          next.delete(connId);
          return next;
        });
        pushToastRef.current("Échec Wake-on-LAN", "error", String(err));
      }
    },
    [cleanupWolListeners],
  );

  const { onlineCount, offlineCount } = useMemo(() => {
    let online = 0;
    let offline = 0;
    for (const c of connections) {
      const st = statuses.get(c.connection.id)?.state;
      if (st === "online") online += 1;
      else if (st === "offline") offline += 1;
    }
    return { onlineCount: online, offlineCount: offline };
  }, [connections, statuses]);

  return {
    statuses,
    isScanning,
    wolWatches,
    onlineCount,
    offlineCount,
    refreshAll,
    probeOne,
    wakeAndWait,
    cancelWake,
  };
}
