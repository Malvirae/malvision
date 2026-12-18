export const HOME_TAB_ID = "home";

export type LayoutMode = "single" | "split-horizontal" | "split-vertical";

export interface PaneState {
  tabs: string[];
  activeTabId: string;
}

export function syncPanesWithMainSessions(
  prev: [PaneState, PaneState],
  mainIds: Set<string>,
): [PaneState, PaneState] {
  const filterTabs = (tabs: string[], includeHome: boolean) => {
    const cleaned = tabs.filter((t) => (t === HOME_TAB_ID ? includeHome : mainIds.has(t)));
    if (includeHome && !cleaned.includes(HOME_TAB_ID)) {
      cleaned.unshift(HOME_TAB_ID);
    }
    return cleaned;
  };
  const p0Tabs = filterTabs(prev[0].tabs, true);
  const p1Tabs = filterTabs(prev[1].tabs, false);

  for (const id of mainIds) {
    if (!p0Tabs.includes(id) && !p1Tabs.includes(id)) {
      p0Tabs.push(id);
    }
  }

  const p0Active = p0Tabs.includes(prev[0].activeTabId)
    ? prev[0].activeTabId
    : p0Tabs[p0Tabs.length - 1] ?? HOME_TAB_ID;
  const p1Active =
    prev[1].activeTabId === ""
      ? ""
      : p1Tabs.includes(prev[1].activeTabId)
        ? prev[1].activeTabId
        : p1Tabs[p1Tabs.length - 1] ?? "";

  return [
    { tabs: p0Tabs, activeTabId: p0Active },
    { tabs: p1Tabs, activeTabId: p1Active },
  ];
}

export function placeTabInPane(
  prev: [PaneState, PaneState],
  tabId: string,
  targetPane: 0 | 1,
): [PaneState, PaneState] {
  if (tabId === HOME_TAB_ID && targetPane === 1) return prev;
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
}

export function openSplitWithPickerState(
  prev: [PaneState, PaneState],
  primaryTabId?: string,
  preserveExistingPane1 = false,
): [PaneState, PaneState] {
  let pane0 = { tabs: [...prev[0].tabs], activeTabId: prev[0].activeTabId };
  let pane1 = { tabs: [...prev[1].tabs], activeTabId: prev[1].activeTabId };

  if (primaryTabId) {
    if (pane1.tabs.includes(primaryTabId) && primaryTabId !== HOME_TAB_ID) {
      const moved = placeTabInPane([pane0, pane1], primaryTabId, 0);
      pane0 = moved[0];
      pane1 = moved[1];
    } else if (pane0.tabs.includes(primaryTabId)) {
      pane0.activeTabId = primaryTabId;
    }
  }

  return [
    pane0,
    {
      tabs: pane1.tabs,
      activeTabId: preserveExistingPane1 && pane1.activeTabId ? pane1.activeTabId : "",
    },
  ];
}

export function splitWithExplicitPairState(
  prev: [PaneState, PaneState],
  primaryTabId: string | undefined,
  secondaryTabId: string,
): [PaneState, PaneState] {
  if (secondaryTabId === HOME_TAB_ID) return prev;
  let state: [PaneState, PaneState] = [
    { tabs: [...prev[0].tabs], activeTabId: prev[0].activeTabId },
    { tabs: [...prev[1].tabs], activeTabId: prev[1].activeTabId },
  ];
  if (primaryTabId && primaryTabId !== secondaryTabId) {
    state = placeTabInPane(state, primaryTabId, 0);
  }
  return placeTabInPane(state, secondaryTabId, 1);
}

export function swapPanesState(prev: [PaneState, PaneState]): [PaneState, PaneState] {
  const p0Sessions = prev[0].tabs.filter((t) => t !== HOME_TAB_ID);
  const p1Sessions = prev[1].tabs.filter((t) => t !== HOME_TAB_ID);
  const nextP0Tabs = [HOME_TAB_ID, ...p1Sessions];
  const nextP1Tabs = [...p0Sessions];

  const nextP0Active =
    prev[1].activeTabId && nextP0Tabs.includes(prev[1].activeTabId)
      ? prev[1].activeTabId
      : p1Sessions[0] ?? HOME_TAB_ID;
  const nextP1Active =
    prev[0].activeTabId !== HOME_TAB_ID && nextP1Tabs.includes(prev[0].activeTabId)
      ? prev[0].activeTabId
      : p0Sessions[0] ?? "";

  return [
    { tabs: nextP0Tabs, activeTabId: nextP0Active },
    { tabs: nextP1Tabs, activeTabId: nextP1Active },
  ];
}

export function closeSplitState(prev: [PaneState, PaneState]): [PaneState, PaneState] {
  const merged = [...prev[0].tabs];
  for (const t of prev[1].tabs) {
    if (!merged.includes(t)) merged.push(t);
  }
  return [
    { tabs: merged, activeTabId: prev[0].activeTabId || HOME_TAB_ID },
    { tabs: [], activeTabId: "" },
  ];
}
