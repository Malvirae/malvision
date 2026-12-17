import { useCallback, useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { api } from "../lib/api";
import type { MergedConnection, SessionTab, WorkspaceSnapshot } from "../types/models";
import type { ToastTone } from "./useToasts";

export const HOME_TAB_ID = "home";

export type LayoutMode = "single" | "split-horizontal" | "split-vertical";

export interface PaneState {
  tabs: string[];
  activeTabId: string;
}

interface UseWorkspaceTabsArgs {
  applyWorkspace: (ws: WorkspaceSnapshot) => void;
  pushToast: (title: string, tone?: ToastTone, detail?: string) => void;
}

export function useWorkspaceTabs({ applyWorkspace, pushToast }: UseWorkspaceTabsArgs) {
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
    setPanes((prev) => {
      const filterTabs = (tabs: string[], includeHome: boolean) => {
        const cleaned = tabs.filter((t) => (t === HOME_TAB_ID ? includeHome : mainIds.has(t)));
        if (includeHome && !cleaned.includes(HOME_TAB_ID)) {
          cleaned.unshift(HOME_TAB_ID);
        }
        return cleaned;
      };
      const p0Tabs = filterTabs(prev[0].tabs, true);
      const p1Tabs = filterTabs(prev[1].tabs, false);

      // Ensure any newly arrived main-window session not in either pane is appended to pane 0.
      for (const id of mainIds) {
        if (!p0Tabs.includes(id) && !p1Tabs.includes(id)) {
          p0Tabs.push(id);
        }
      }

      const p0Active = p0Tabs.includes(prev[0].activeTabId)
        ? prev[0].activeTabId
        : p0Tabs[p0Tabs.length - 1] ?? HOME_TAB_ID;
      const p1Active = p1Tabs.includes(prev[1].activeTabId)
        ? prev[1].activeTabId
        : p1Tabs[p1Tabs.length - 1] ?? "";

      return [
        { tabs: p0Tabs, activeTabId: p0Active },
        { tabs: p1Tabs, activeTabId: p1Active },
      ];
    });
  }, []);

  useEffect(() => {
    void api.listSessions().then(syncWithSessions).catch(() => {});

    const unlistenSessions = listen<SessionTab[]>("sessions:changed", (ev) => {
      syncWithSessions(ev.payload);
    });
    const unlistenFocus = listen<string>("session:focus", (ev) => {
      const targetId = ev.payload;
      setPanes((prev) => {
        const p0Has = prev[0].tabs.includes(targetId);
        const p1Has = prev[1].tabs.includes(targetId);
        if (p1Has) {
          setFocusedPaneIndex(1);
          return [prev[0], { ...prev[1], activeTabId: targetId }];
        }
        const nextTabs = p0Has ? prev[0].tabs : [...prev[0].tabs, targetId];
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
    async (item: MergedConnection) => {
      try {
        const res = await api.openSession(item.connection.id);
        applyWorkspace(res.snapshot);
        const newId = res.session.session_id;
        const targetPane = layoutMode === "single" ? 0 : focusedPaneIndex;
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

  const focusTab = useCallback(
    (paneIndex: 0 | 1, tabId: string) => {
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
    },
    [],
  );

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
    if (tabId === HOME_TAB_ID && targetPane === 1) return;
    setPanes((prev) => {
      const otherPane = targetPane === 0 ? 1 : 0;
      const sourceTabs = prev[otherPane].tabs.filter((t) => t !== tabId);
      const targetTabs = prev[targetPane].tabs.includes(tabId)
        ? [...prev[targetPane].tabs]
        : [...prev[targetPane].tabs, tabId];
      const sourceActive = sourceTabs.includes(prev[otherPane].activeTabId)
        ? prev[otherPane].activeTabId
        : sourceTabs[sourceTabs.length - 1] ?? (otherPane === 0 ? HOME_TAB_ID : "");
      const next: [PaneState, PaneState] = [
        { tabs: [], activeTabId: "" },
        { tabs: [], activeTabId: "" },
      ];
      next[otherPane] = { tabs: sourceTabs, activeTabId: sourceActive };
      next[targetPane] = { tabs: targetTabs, activeTabId: tabId };
      return next;
    });
    setFocusedPaneIndex(targetPane);
  }, []);

  const splitWithMode = useCallback(
    (mode: "split-horizontal" | "split-vertical", tabId?: string) => {
      setLayoutMode(mode);
      setPanes((prev) => {
        if (tabId && tabId !== HOME_TAB_ID) {
          const p0Tabs = prev[0].tabs.filter((t) => t !== tabId);
          const p1Tabs = prev[1].tabs.includes(tabId) ? [...prev[1].tabs] : [...prev[1].tabs, tabId];
          const p0Active = p0Tabs.includes(prev[0].activeTabId)
            ? prev[0].activeTabId
            : p0Tabs[p0Tabs.length - 1] ?? HOME_TAB_ID;
          return [
            { tabs: p0Tabs, activeTabId: p0Active },
            { tabs: p1Tabs, activeTabId: tabId },
          ];
        }
        // If splitting without specifying a tab, keep pane 1 as-is if non-empty or move last session.
        if (prev[1].tabs.length > 0) return prev;
        const movable = prev[0].tabs.find((t) => t !== HOME_TAB_ID && t === prev[0].activeTabId)
          ?? prev[0].tabs.find((t) => t !== HOME_TAB_ID);
        if (!movable) return prev;
        const p0Tabs = prev[0].tabs.filter((t) => t !== movable);
        return [
          { tabs: p0Tabs, activeTabId: p0Tabs[p0Tabs.length - 1] ?? HOME_TAB_ID },
          { tabs: [movable], activeTabId: movable },
        ];
      });
    },
    [],
  );

  const closeSplit = useCallback(() => {
    setLayoutMode("single");
    setFocusedPaneIndex(0);
    setPanes((prev) => {
      const merged = [...prev[0].tabs];
      for (const t of prev[1].tabs) {
        if (!merged.includes(t)) merged.push(t);
      }
      return [
        { tabs: merged, activeTabId: prev[0].activeTabId || HOME_TAB_ID },
        { tabs: [], activeTabId: "" },
      ];
    });
  }, []);

  const toggleSplitHorizontal = useCallback(() => {
    if (layoutMode === "split-horizontal") {
      closeSplit();
    } else {
      splitWithMode("split-horizontal");
    }
  }, [closeSplit, layoutMode, splitWithMode]);

  const toggleSplitVertical = useCallback(() => {
    if (layoutMode === "split-vertical") {
      closeSplit();
    } else {
      splitWithMode("split-vertical");
    }
  }, [closeSplit, layoutMode, splitWithMode]);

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
    cycleActiveTab,
    selectTabByNumber,
  };
}
