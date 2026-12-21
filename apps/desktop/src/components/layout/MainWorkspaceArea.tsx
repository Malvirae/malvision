import { useEffect, useMemo, useRef, useState } from "react";
import type { LayoutMode, PaneState } from "../../hooks/useWorkspaceTabs";
import { HOME_TAB_ID } from "../../hooks/useWorkspaceTabs";
import { api } from "../../lib/api";
import { makeVisibleSessionsKey } from "../../utils/boundsGuard";
import type {
  DashboardLayout,
  HostProbeResult,
  MergedConnection,
  SessionTab,
  VaultSummary,
  WolWatchState,
  WorkspaceSnapshot,
} from "../../types/models";
import { SplitContainer } from "../tabs/SplitContainer";
import { SplitPickerPane } from "../tabs/SplitPickerPane";
import { TabBar } from "../tabs/TabBar";
import { TabContextMenu, type TabContextMenuState } from "../tabs/TabContextMenu";
import { SessionViewport } from "../tabs/SessionViewport";
import { ConnectionInspector } from "../workspace/ConnectionInspector";
import { HomeDashboard } from "../workspace/HomeDashboard";

interface MainWorkspaceAreaProps {
  workspace: WorkspaceSnapshot;
  writableVaults: VaultSummary[];
  probeStatuses: Map<string, HostProbeResult>;
  wolWatches: Map<string, WolWatchState>;
  onlineCount: number;
  offlineCount: number;
  isScanningProbes: boolean;
  onRefreshProbes: () => void;
  dashboardLayout: DashboardLayout;
  onChangeDashboardLayout: (next: DashboardLayout) => void;
  clipboardClearSecs: number;
  personalVaultId: string;
  isObscured: boolean;
  selectedConnection: MergedConnection | null;
  selectedConnectionId: string | null;
  selectedFolderId: string | null;
  selectedTag: string | null;
  sessions: SessionTab[];
  panes: [PaneState, PaneState];
  layoutMode: LayoutMode;
  splitRatio: number;
  focusedPaneIndex: 0 | 1;
  onRatioChange: (r: number) => void;
  onFocusPane: (p: 0 | 1) => void;
  onSelectTab: (pane: 0 | 1, tabId: string) => void;
  onCloseTab: (tabId: string) => void;
  onCloseOtherTabs: (pane: 0 | 1, keepTabId: string) => void;
  onDuplicateSession: (sessionId: string) => void;
  onReconnectSession: (sessionId: string) => void;
  onDetachSession: (sessionId: string) => void;
  onMoveTabToPane: (tabId: string, targetPane: 0 | 1) => void;
  onSplitMode: (
    mode: "split-horizontal" | "split-vertical",
    primaryTabId?: string,
    secondaryTabId?: string,
  ) => void;
  onToggleSplitHorizontal: () => void;
  onToggleSplitVertical: () => void;
  onSwapPanes: () => void;
  onSwitchOrientation: () => void;
  onOpenSplitPicker: () => void;
  onCloseSplit: () => void;
  onOpenPalette: () => void;
  onClearFolderFilter: () => void;
  onSelectTag: (tag: string | null) => void;
  onToggleTag: (tag: string) => void;
  onClearTagFilter: () => void;
  onResetAllFilters: () => void;
  onSelectConnection: (id: string | null) => void;
  onLaunchConnection: (item: MergedConnection) => void;
  onLaunchConnectionInPane: (item: MergedConnection, paneIndex: 0 | 1) => void;
  onToggleFavorite: (id: string, current: boolean) => void;
  onCopyHost: (host: string) => void;
  onCopyPassword: (connId: string) => void;
  onSendWol: (item: MergedConnection) => void;
  onProbeOne: (connId: string) => void;
  onOpenNetworkDiag: (item: MergedConnection) => void;
  onCancelWake: (connId: string) => void;
  onNewConnection: () => void;
  onContextMenuConnection: (item: MergedConnection, x: number, y: number) => void;
  onSavePersonalNotes: (item: MergedConnection, notes: string) => Promise<void>;
  onSaveSharedNotes: (item: MergedConnection, notes: string) => Promise<void>;
  onCreateSshSnippet: (vaultId: string, name: string, command: string) => Promise<void>;
  onOpenSettings: () => void;
  onNotify: (title: string, tone: "info" | "success" | "error", detail?: string) => void;
  onEditConnection: (item: MergedConnection) => void;
  onDuplicateConnection: (id: string) => void;
  onMoveToVault: (connId: string, targetVaultId: string) => void;
  onDuplicateToVault: (connId: string, targetVaultId: string) => void;
  onDeleteConnection: (item: MergedConnection) => void;
}

export function MainWorkspaceArea({
  workspace,
  writableVaults,
  probeStatuses,
  wolWatches,
  onlineCount,
  offlineCount,
  isScanningProbes,
  onRefreshProbes,
  dashboardLayout,
  onChangeDashboardLayout,
  clipboardClearSecs,
  personalVaultId,
  isObscured,
  selectedConnection,
  selectedConnectionId,
  selectedFolderId,
  selectedTag,
  sessions,
  panes,
  layoutMode,
  splitRatio,
  focusedPaneIndex,
  onRatioChange,
  onFocusPane,
  onSelectTab,
  onCloseTab,
  onCloseOtherTabs,
  onDuplicateSession,
  onReconnectSession,
  onDetachSession,
  onMoveTabToPane,
  onSplitMode,
  onToggleSplitHorizontal,
  onToggleSplitVertical,
  onSwapPanes,
  onSwitchOrientation,
  onOpenSplitPicker,
  onCloseSplit,
  onOpenPalette,
  onClearFolderFilter,
  onSelectTag,
  onToggleTag,
  onClearTagFilter,
  onResetAllFilters,
  onSelectConnection,
  onLaunchConnection,
  onLaunchConnectionInPane,
  onToggleFavorite,
  onCopyHost,
  onCopyPassword,
  onSendWol,
  onProbeOne,
  onOpenNetworkDiag,
  onCancelWake,
  onNewConnection,
  onContextMenuConnection,
  onSavePersonalNotes,
  onSaveSharedNotes,
  onCreateSshSnippet,
  onOpenSettings,
  onNotify,
  onEditConnection,
  onDuplicateConnection,
  onMoveToVault,
  onDuplicateToVault,
  onDeleteConnection,
}: MainWorkspaceAreaProps) {
  const [tabMenu, setTabMenu] = useState<TabContextMenuState | null>(null);

  const sessionsMap = useMemo(
    () => new Map(sessions.map((s) => [s.session_id, s])),
    [sessions],
  );

  const pane0Active = panes[0].activeTabId;
  const pane1Active = layoutMode !== "single" ? panes[1].activeTabId : "";
  const effectiveObscured = isObscured || Boolean(tabMenu);
  const lastRdpVisKeyRef = useRef<string | null>(null);
  const lastWebVisKeyRef = useRef<string | null>(null);

  // Réconciliation centralisée & dédoublonnée : masque tout hôte RDP/Web inactif ou recouvert sans IPC redondant.
  useEffect(() => {
    const visibleIds = effectiveObscured
      ? []
      : [pane0Active, pane1Active].filter((id) => id && id !== HOME_TAB_ID);
    const visibleRdpIds = visibleIds.filter((id) => sessionsMap.get(id)?.protocol === "rdp");
    const visibleWebIds = visibleIds.filter((id) => sessionsMap.get(id)?.protocol === "web");
    const rdpKey = makeVisibleSessionsKey(effectiveObscured, visibleRdpIds);
    const webKey = makeVisibleSessionsKey(effectiveObscured, visibleWebIds);
    const rdpChanged = lastRdpVisKeyRef.current !== rdpKey;
    const webChanged = lastWebVisKeyRef.current !== webKey;
    if (!rdpChanged && !webChanged) return;

    const tasks: Promise<unknown>[] = [];
    if (rdpChanged) {
      lastRdpVisKeyRef.current = rdpKey;
      tasks.push(api.rdpSetVisibleSessions("main", visibleRdpIds));
    }
    if (webChanged) {
      lastWebVisKeyRef.current = webKey;
      tasks.push(api.webSetVisibleSessions("main", visibleWebIds));
    }
    if (effectiveObscured) {
      void Promise.allSettled(tasks).then(() => api.focusMainWebview("main").catch(() => {}));
    } else {
      void Promise.allSettled(tasks);
    }
  }, [effectiveObscured, pane0Active, pane1Active, sessionsMap]);

  const pickerSessions = useMemo(
    () => sessions.filter((s) => s.window_label === "main" && s.session_id !== pane0Active),
    [pane0Active, sessions],
  );

  const renderPane = (paneIndex: 0 | 1) => {
    const pane = panes[paneIndex];
    const activeTabId = pane.activeTabId;
    const activeSession =
      activeTabId && activeTabId !== HOME_TAB_ID ? sessionsMap.get(activeTabId) ?? null : null;

    return (
      <div className="flex-1 min-w-0 min-h-0 flex flex-col">
        <TabBar
          paneIndex={paneIndex}
          tabs={pane.tabs}
          activeTabId={activeTabId}
          sessionsMap={sessionsMap}
          layoutMode={layoutMode}
          isFocused={focusedPaneIndex === paneIndex}
          onSelectTab={(tabId) => onSelectTab(paneIndex, tabId)}
          onCloseTab={onCloseTab}
          onContextMenuTab={(tabId, x, y) => setTabMenu({ tabId, paneIndex, x, y })}
          onDropTabFromOtherPane={(tabId) => onMoveTabToPane(tabId, paneIndex)}
          onSplitHorizontal={onToggleSplitHorizontal}
          onSplitVertical={onToggleSplitVertical}
          onSwapPanes={onSwapPanes}
          onSwitchOrientation={onSwitchOrientation}
          onOpenSplitPicker={onOpenSplitPicker}
          onCloseSplit={paneIndex === 1 ? onCloseSplit : undefined}
          onOpenPalette={onOpenPalette}
        />

        {paneIndex === 1 && !activeSession ? (
          <SplitPickerPane
            layoutMode={layoutMode}
            openSessions={pickerSessions}
            connections={workspace.connections}
            hasPane1Tabs={pane.tabs.length > 0}
            onPickExistingSession={(sid) => onMoveTabToPane(sid, 1)}
            onOpenConnectionInPane={(item) => onLaunchConnectionInPane(item, 1)}
            onDropTab={(tabId) => onMoveTabToPane(tabId, 1)}
            onCancelPicker={pane.tabs[0] ? () => onSelectTab(1, pane.tabs[0]) : undefined}
            onCloseSplit={onCloseSplit}
          />
        ) : activeTabId === HOME_TAB_ID || !activeSession ? (
          <HomeDashboard
            dashboardLayout={dashboardLayout}
            onChangeDashboardLayout={onChangeDashboardLayout}
            vaults={workspace.vaults}
            folders={workspace.folders}
            connections={workspace.connections}
            probeStatuses={probeStatuses}
            onlineCount={onlineCount}
            offlineCount={offlineCount}
            isScanningProbes={isScanningProbes}
            onRefreshProbes={onRefreshProbes}
            recentEntries={workspace.recent_connections}
            selectedConnectionId={selectedConnectionId}
            selectedFolderId={selectedFolderId}
            selectedTag={selectedTag}
            onClearFolderFilter={onClearFolderFilter}
            onSelectTag={onSelectTag}
            onToggleTag={onToggleTag}
            onClearTagFilter={onClearTagFilter}
            onResetAllFilters={onResetAllFilters}
            onSelectConnection={onSelectConnection}
            onLaunchConnection={onLaunchConnection}
            onToggleFavorite={onToggleFavorite}
            onCopyHost={onCopyHost}
            onCopyPassword={onCopyPassword}
            onSendWol={onSendWol}
            onNewConnection={onNewConnection}
            onContextMenuConnection={onContextMenuConnection}
          />
        ) : (
          <SessionViewport
            session={activeSession}
            connection={
              workspace.connections.find(
                (c) => c.connection.id === activeSession.connection_id,
              ) ?? null
            }
            vault={workspace.vaults.find((v) => v.id === activeSession.vault_id)}
            vaults={workspace.vaults}
            snippets={workspace.snippets}
            personalVaultId={personalVaultId}
            clipboardClearSecs={clipboardClearSecs}
            isObscured={effectiveObscured}
            onCopyHost={onCopyHost}
            onCopyPassword={onCopyPassword}
            onSendWol={onSendWol}
            onReconnect={onReconnectSession}
            onSplitHorizontal={(sid) => onSplitMode("split-horizontal", sid)}
            onDetach={onDetachSession}
            onClose={onCloseTab}
            onSavePersonalNotes={onSavePersonalNotes}
            onSaveSharedNotes={onSaveSharedNotes}
            onCreateSshSnippet={onCreateSshSnippet}
            onOpenSettings={onOpenSettings}
            onNotify={onNotify}
          />
        )}
      </div>
    );
  };

  const showInspectorIsland =
    Boolean(selectedConnection) &&
    (pane0Active === HOME_TAB_ID || (layoutMode !== "single" && pane1Active === HOME_TAB_ID));

  return (
    <div className="flex-1 min-w-0 min-h-0 flex gap-2.5">
      <div className="lg-island flex-1 min-w-0 min-h-0 flex flex-col rounded-[22px] overflow-hidden">
        <SplitContainer
          layoutMode={layoutMode}
          splitRatio={splitRatio}
          focusedPaneIndex={focusedPaneIndex}
          onRatioChange={onRatioChange}
          onFocusPane={onFocusPane}
          primaryPane={renderPane(0)}
          secondaryPane={renderPane(1)}
        />
      </div>

      {showInspectorIsland && selectedConnection && (
        <ConnectionInspector
          item={selectedConnection}
          probe={probeStatuses.get(selectedConnection.connection.id)}
          wolWatch={wolWatches.get(selectedConnection.connection.id)}
          vault={workspace.vaults.find((v) => v.id === selectedConnection.source_vault_id)}
          otherVaults={writableVaults.filter(
            (v) => v.id !== selectedConnection.source_vault_id,
          )}
          clipboardClearSecs={clipboardClearSecs}
          selectedTag={selectedTag}
          onClickTag={onToggleTag}
          onClose={() => onSelectConnection(null)}
          onConnect={onLaunchConnection}
          onSendWol={onSendWol}
          onProbeOne={onProbeOne}
          onOpenNetworkDiag={onOpenNetworkDiag}
          onCancelWake={onCancelWake}
          onCopyHost={onCopyHost}
          onCopyPassword={onCopyPassword}
          onToggleFavorite={onToggleFavorite}
          onSavePersonalNotes={onSavePersonalNotes}
          onSaveSharedNotes={onSaveSharedNotes}
          onEdit={onEditConnection}
          onDuplicate={onDuplicateConnection}
          onMoveToVault={onMoveToVault}
          onDuplicateToVault={onDuplicateToVault}
          onDelete={onDeleteConnection}
        />
      )}

      <TabContextMenu
        menu={tabMenu}
        layoutMode={layoutMode}
        openSessions={sessions}
        onClose={() => setTabMenu(null)}
        onDuplicate={onDuplicateSession}
        onMoveToOtherPane={onMoveTabToPane}
        onSplitWithSession={(mode, p, s) => onSplitMode(mode, p, s)}
        onSplitWithPicker={(mode, p) => onSplitMode(mode, p)}
        onDetach={onDetachSession}
        onCloseOthers={onCloseOtherTabs}
        onCloseTab={onCloseTab}
      />
    </div>
  );
}
