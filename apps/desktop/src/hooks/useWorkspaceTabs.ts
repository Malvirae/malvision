import { useCallback, useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { api } from "../lib/api";
import {
  HOME_TAB_ID,
  type LayoutMode,
  type PaneState,
  closeSplitState,
  openSplitWithPickerState,
  placeTabInPane,
  splitWithExplicitPairState,
  swapPanesState,
  syncPanesWithMainSessions,
} from "../lib/paneLayout";
import {
  getExternalRemoteId,
  isExternalAppProtocol,
  shouldThrottleExternalLaunch,
} from "../utils/externalLaunchGuard";
import type { MergedConnection, SessionTab, WorkspaceSnapshot } from "../types/models";
import type { ToastTone } from "./useToasts";

export { HOME_TAB_ID, type LayoutMode, type PaneState };

interface UseWorkspaceTabsArgs {
  applyWorkspace: (ws: WorkspaceSnapshot) => void;
  pushToast: (title: string, tone?: ToastTone, detail?: string) => void;
}

export function useWorkspaceTabs({ applyWorkspace, pushToast }: UseWorkspaceTabsArgs) {
  const externalLaunchTimestampsRef = useRef<Map<string, number>>(new Map());
  const [sessions, setSessions] = useState<SessionTab[]>([]);
  const [layoutMode, setLayoutMode] = useState<LayoutMode>("single");
  const [splitRatio, setSplitRatio] = useState(0.5);
  const [focusedPaneIndex, setFocusedPaneIndex] = useState<0 | 1>(0);
  const [panes, setPanes] = useState<[PaneState, PaneState]>([
    { tabs: [HOME_TAB_ID], activeTabId: HOME_TAB_ID },
    { tabs: [], activeTabId: "" },
  ]);

  const syncWithSessions = useCallback((nextSessions: SessionTab[]) => {
    setSessions(nextSessions);
    const mainIds = new Set(
      nextSessions.filter((s) => s.window_label === "main").map((s) => s.session_id),
    );
    setPanes((prev) => syncPanesWithMainSessions(prev, mainIds));
  }, []);

  useEffect(() => {
    void api.listSessions().then(syncWithSessions).catch(() => {});

    const unlistenSessions = listen<SessionTab[]>("sessions:changed", (ev) => {
      syncWithSessions(ev.payload);
    });
    const unlistenFocus = listen<string>("session:focus", (ev) => {
      const targetId = ev.payload;
      setPanes((prev) => {
        if (prev[1].tabs.includes(targetId)) {
          setFocusedPaneIndex(1);
          return [prev[0], { ...prev[1], activeTabId: targetId }];
        }
        const nextTabs = prev[0].tabs.includes(targetId)
          ? prev[0].tabs
          : [...prev[0].tabs, targetId];
        setFocusedPaneIndex(0);
        return [{ tabs: nextTabs, activeTabId: targetId }, prev[1]];
      });
    });

    return () => {
      void unlistenSessions.then((fn) => fn());
      void unlistenFocus.then((fn) => fn());
    };
  }, [syncWithSessions]);

  const openSessionForConnection = useCallback(
    async (item: MergedConnection, explicitTargetPane?: 0 | 1) => {
      if (isExternalAppProtocol(item.connection.protocol)) {
        const appLabel = item.connection.protocol === "anydesk" ? "AnyDesk" : "RustDesk";
        if (
          shouldThrottleExternalLaunch(
            externalLaunchTimestampsRef.current,
            item.connection.id,
            Date.now(),
            800,
          )
        ) {
          return;
        }
        try {
          const res = await api.externalLaunchConnection(item.connection.id);
          applyWorkspace(res.snapshot);
          const remoteId = res.remote_id || getExternalRemoteId(item);
          const detail =
            res.password_mode === "clipboard_recommended" && res.clipboard_clear_secs
              ? `PID ${res.pid} · Mot de passe copié (${res.clipboard_clear_secs}s)`
              : res.password_mode === "stdin_pipe"
                ? `PID ${res.pid} · Mot de passe transmis via stdin`
                : res.password_mode === "cli_opt_in"
                  ? `PID ${res.pid} · Mot de passe transmis automatiquement`
                  : `PID ${res.pid}`;
          pushToast(`${appLabel} lancé — ${item.connection.name} (${remoteId})`, "success", detail);
        } catch (err) {
          pushToast(`Échec lancement ${appLabel}`, "error", String(err));
        }
        return;
      }
      try {
        const res = await api.openSession(item.connection.id);
        applyWorkspace(res.snapshot);
        const newId = res.session.session_id;
        const targetPane =
          explicitTargetPane ?? (layoutMode === "single" ? 0 : focusedPaneIndex);
        setSessions((prev) => [...prev.filter((s) => s.session_id !== newId), res.session]);
        setPanes((prev) => {
          const next: [PaneState, PaneState] = [
            { tabs: [...prev[0].tabs], activeTabId: prev[0].activeTabId },
            { tabs: [...prev[1].tabs], activeTabId: prev[1].activeTabId },
          ];
          if (!next[targetPane].tabs.includes(newId)) {
            next[targetPane].tabs.push(newId);
          }
          next[targetPane].activeTabId = newId;
          return next;
        });
        setFocusedPaneIndex(targetPane);
      } catch (err) {
        pushToast("Impossible d'ouvrir la session", "error", String(err));
      }
    },
    [applyWorkspace, focusedPaneIndex, layoutMode, pushToast],
  );

  const closeTab = useCallback(
    async (tabId: string) => {
      if (tabId === HOME_TAB_ID) return;
      try {
        const next = await api.closeSession(tabId);
        syncWithSessions(next);
      } catch (err) {
        pushToast("Erreur fermeture onglet", "error", String(err));
      }
    },
    [pushToast, syncWithSessions],
  );

  const closeOtherTabs = useCallback(
    async (paneIndex: 0 | 1, keepTabId: string) => {
      const toClose = panes[paneIndex].tabs.filter((t) => t !== HOME_TAB_ID && t !== keepTabId);
      for (const id of toClose) {
        try {
          const next = await api.closeSession(id);
          syncWithSessions(next);
        } catch {
          // Continue closing remaining tabs cleanly.
        }
      }
    },
    [panes, syncWithSessions],
  );

  const duplicateSessionTab = useCallback(
    async (sessionId: string) => {
      try {
        const res = await api.duplicateSession(sessionId);
        applyWorkspace(res.snapshot);
        const newId = res.session.session_id;
        setPanes((prev) => {
          const paneIdx = prev[1].tabs.includes(sessionId) ? 1 : 0;
          const next: [PaneState, PaneState] = [
            { tabs: [...prev[0].tabs], activeTabId: prev[0].activeTabId },
            { tabs: [...prev[1].tabs], activeTabId: prev[1].activeTabId },
          ];
          next[paneIdx].tabs.push(newId);
          next[paneIdx].activeTabId = newId;
          return next;
        });
      } catch (err) {
        pushToast("Erreur duplication session", "error", String(err));
      }
    },
    [applyWorkspace, pushToast],
  );

  const reconnectSessionTab = useCallback(
    async (sessionId: string) => {
      try {
        const updated = await api.reconnectSession(sessionId);
        setSessions((prev) => prev.map((s) => (s.session_id === sessionId ? updated : s)));
        pushToast("Session prête", "info", `${updated.title} (${updated.host})`);
      } catch (err) {
        pushToast("Erreur reconnexion", "error", String(err));
      }
    },
    [pushToast],
  );

  const detachTabToWindow = useCallback(
    async (sessionId: string) => {
      if (sessionId === HOME_TAB_ID) return;
      try {
        await api.detachSessionToWindow(sessionId);
        const list = await api.listSessions();
        syncWithSessions(list);
      } catch (err) {
        pushToast("Impossible de détacher l'onglet", "error", String(err));
      }
    },
    [pushToast, syncWithSessions],
  );

  const focusTab = useCallback((paneIndex: 0 | 1, tabId: string) => {
    setFocusedPaneIndex(paneIndex);
    setPanes((prev) => {
      const next: [PaneState, PaneState] = [
        { ...prev[0], tabs: [...prev[0].tabs] },
        { ...prev[1], tabs: [...prev[1].tabs] },
      ];
      if (next[paneIndex].tabs.includes(tabId)) {
        next[paneIndex].activeTabId = tabId;
      }
      return next;
    });
  }, []);

  const focusSessionById = useCallback((sessionId: string) => {
    setPanes((prev) => {
      if (prev[1].tabs.includes(sessionId)) {
        setFocusedPaneIndex(1);
        return [prev[0], { ...prev[1], activeTabId: sessionId }];
      }
      if (prev[0].tabs.includes(sessionId)) {
        setFocusedPaneIndex(0);
        return [{ ...prev[0], activeTabId: sessionId }, prev[1]];
      }
      return prev;
    });
  }, []);

  const moveTabToPane = useCallback((tabId: string, targetPane: 0 | 1) => {
    setPanes((prev) => placeTabInPane(prev, tabId, targetPane));
    setFocusedPaneIndex(targetPane);
  }, []);

  const splitWithMode = useCallback(
    (
      mode: "split-horizontal" | "split-vertical",
      primaryTabId?: string,
      secondaryTabId?: string,
    ) => {
      setLayoutMode(mode);
      setPanes((prev) => {
        if (secondaryTabId) {
          return splitWithExplicitPairState(prev, primaryTabId, secondaryTabId);
        }
        return openSplitWithPickerState(prev, primaryTabId, !primaryTabId && layoutMode !== "single");
      });
      if (!secondaryTabId) {
        setFocusedPaneIndex(1);
      }
    },
    [layoutMode],
  );

  const closeSplit = useCallback(() => {
    setLayoutMode("single");
    setFocusedPaneIndex(0);
    setPanes((prev) => closeSplitState(prev));
  }, []);

  const toggleSplitHorizontal = useCallback(() => {
    if (layoutMode === "split-horizontal") {
      closeSplit();
    } else if (layoutMode === "split-vertical") {
      setLayoutMode("split-horizontal");
    } else {
      splitWithMode("split-horizontal");
    }
  }, [closeSplit, layoutMode, splitWithMode]);

  const toggleSplitVertical = useCallback(() => {
    if (layoutMode === "split-vertical") {
      closeSplit();
    } else if (layoutMode === "split-horizontal") {
      setLayoutMode("split-vertical");
    } else {
      splitWithMode("split-vertical");
    }
  }, [closeSplit, layoutMode, splitWithMode]);

  const switchSplitOrientation = useCallback(() => {
    setLayoutMode((prev) =>
      prev === "split-horizontal" ? "split-vertical" : "split-horizontal",
    );
  }, []);

  const swapPanes = useCallback(() => {
    setPanes((prev) => swapPanesState(prev));
  }, []);

  const openSplitPickerInPane1 = useCallback(() => {
    setFocusedPaneIndex(1);
    setPanes((prev) => [prev[0], { ...prev[1], activeTabId: "" }]);
  }, []);

  const cycleActiveTab = useCallback(
    (delta: 1 | -1) => {
      const pane = panes[focusedPaneIndex];
      if (pane.tabs.length <= 1) return;
      const idx = pane.tabs.indexOf(pane.activeTabId);
      const nextIdx = (Math.max(0, idx) + delta + pane.tabs.length) % pane.tabs.length;
      focusTab(focusedPaneIndex, pane.tabs[nextIdx]);
    },
    [focusTab, focusedPaneIndex, panes],
  );

  const selectTabByNumber = useCallback(
    (oneBasedIndex: number) => {
      const pane = panes[focusedPaneIndex];
      const target = pane.tabs[oneBasedIndex - 1];
      if (target) focusTab(focusedPaneIndex, target);
    },
    [focusTab, focusedPaneIndex, panes],
  );

  return {
    sessions,
    panes,
    layoutMode,
    splitRatio,
    setSplitRatio,
    focusedPaneIndex,
    setFocusedPaneIndex,
    openSessionForConnection,
    closeTab,
    closeOtherTabs,
    duplicateSessionTab,
    reconnectSessionTab,
    detachTabToWindow,
    focusTab,
    focusSessionById,
    moveTabToPane,
    splitWithMode,
    closeSplit,
    toggleSplitHorizontal,
    toggleSplitVertical,
    switchSplitOrientation,
    swapPanes,
    openSplitPickerInPane1,
    cycleActiveTab,
    selectTabByNumber,
  };
}
