import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { api } from "./lib/api";
import { DEFAULT_UI_SETTINGS } from "./lib/defaultSettings";
import { useAppFilters } from "./hooks/useAppFilters";
import { useAppOverlayState } from "./hooks/useAppOverlayState";
import { useAppUpdater } from "./hooks/useAppUpdater";
import { useKeyboardShortcuts } from "./hooks/useKeyboardShortcuts";
import { useNetworkProbes } from "./hooks/useNetworkProbes";
import { useTheme } from "./hooks/useTheme";
import { useToasts } from "./hooks/useToasts";
import { useWorkspace } from "./hooks/useWorkspace";
import { useWorkspaceActions } from "./hooks/useWorkspaceActions";
import { HOME_TAB_ID, useWorkspaceTabs } from "./hooks/useWorkspaceTabs";
import type { DashboardLayout, UiThemeMode } from "./types/models";
import { AmbientBackdrop } from "./components/layout/AmbientBackdrop";
import { Titlebar } from "./components/layout/Titlebar";
import { Sidebar } from "./components/layout/Sidebar";
import { MainWorkspaceArea } from "./components/layout/MainWorkspaceArea";
import { StatusBar } from "./components/layout/StatusBar";
import { ContextMenu } from "./components/tree/ContextMenu";
import { OnboardingWizard } from "./components/onboarding/OnboardingWizard";
import { AppLockScreen } from "./components/lock/AppLockScreen";
import { AppModals } from "./components/modals/AppModals";
import { ExitConfirmModal } from "./components/modals/ExitConfirmModal";
import { ToastContainer } from "./components/ui/ToastContainer";

export function App() {
  const { toasts, pushToast, dismissToast } = useToasts();
  const {
    bootstrap,
    workspace,
    isAppLocked,
    setIsAppLocked,
    lockApplication,
    applyWorkspace,
    reloadAll,
    loading,
    lastSyncAt,
    updateUiSettings,
  } = useWorkspace(pushToast);

  const settings = bootstrap?.ui_settings ?? DEFAULT_UI_SETTINGS;
  useTheme(settings.theme_mode);
  const writableVaults = useMemo(
    () => workspace.vaults.filter((v) => v.status === "unlocked" && !v.is_read_only),
    [workspace.vaults],
  );

  const [sidebarWidthPreview, setSidebarWidthPreview] = useState<number | null>(null);
  const [sidebarCollapsed, setSidebarCollapsed] = useState(false);

  const searchInputRef = useRef<HTMLInputElement>(null);
  const tabs = useWorkspaceTabs({ applyWorkspace, pushToast });

  const filters = useAppFilters({ workspace, focusTab: tabs.focusTab });
  const overlays = useAppOverlayState(filters.selectedFolderId);
  const actions = useWorkspaceActions({
    workspace,
    selectedConnectionId: filters.selectedConnectionId,
    selectedFolderId: filters.selectedFolderId,
    setSelectedConnectionId: filters.setSelectedConnectionId,
    setSelectedFolderId: filters.setSelectedFolderId,
    setExpandedIds: filters.setExpandedIds,
    applyWorkspace,
    reloadAll,
    pushToast,
  });

  const net = useNetworkProbes({
    connections: workspace.connections,
    pushToast,
    onLaunchConnection: (item) => void tabs.openSessionForConnection(item),
  });

  const selectedConnection = useMemo(
    () =>
      workspace.connections.find((c) => c.connection.id === filters.selectedConnectionId) ?? null,
    [workspace.connections, filters.selectedConnectionId],
  );

  const handleChangeDashboardLayout = useCallback(
    (dashboard_layout: DashboardLayout) => {
      void updateUiSettings({ ...settings, dashboard_layout });
    },
    [settings, updateUiSettings],
  );

  const handleToggleTheme = useCallback(() => {
    const next: UiThemeMode = settings.theme_mode === "dark" ? "light" : "dark";
    void updateUiSettings({ ...settings, theme_mode: next });
  }, [settings, updateUiSettings]);

  const unlockedCount = useMemo(
    () => workspace.vaults.filter((v) => v.status === "unlocked").length,
    [workspace.vaults],
  );
  const viewState =
    workspace.vaults.length === 0 ? "onboarding" : isAppLocked || unlockedCount === 0 ? "locked" : "cockpit";
  const isHomeTab = (id: string | null) => !id || id === HOME_TAB_ID;
  const isHomeVisible =
    tabs.layoutMode === "single" ? isHomeTab(tabs.panes[0].activeTabId) : tabs.panes.every((p) => isHomeTab(p.activeTabId));
  const updater = useAppUpdater({
    ready: Boolean(bootstrap && !loading),
    viewState,
    canAutoOpenModal: viewState === "cockpit" && isHomeVisible && !overlays.isAnyModalOpen,
    settings, updateUiSettings, pushToast,
  });
  const effectivePersonalVaultId = bootstrap?.personal_vault_id ?? writableVaults[0]?.id ?? workspace.vaults[0]?.id ?? "";

  useEffect(() => {
    if (viewState !== "cockpit") {
      void api.rdpSetVisibleSessions("main", []).catch(() => {});
      void api.webSetVisibleSessions("main", []).catch(() => {});
    }
  }, [viewState]);

  useKeyboardShortcuts({
    enabled: viewState === "cockpit",
    onOpenPalette: () => overlays.setPaletteOpen(true),
    onFocusSearch: () => {
      setSidebarCollapsed(false);
      window.setTimeout(() => searchInputRef.current?.focus(), 10);
    },
    onNewConnection: () => overlays.openNewConnection(),
    onOpenSettings: () => overlays.setSettingsOpen(true),
    onLockApp: lockApplication,
    onToggleSidebar: () => setSidebarCollapsed((c) => !c),
    onToggleSplit: tabs.toggleSplitHorizontal,
    onCloseActiveTab: () => {
      const activeId = tabs.panes[tabs.focusedPaneIndex].activeTabId;
      if (activeId && activeId !== HOME_TAB_ID) {
        void tabs.closeTab(activeId);
      }
    },
    onCycleTab: tabs.cycleActiveTab,
    onSelectTabNumber: tabs.selectTabByNumber,
    onEscape: overlays.closeOverlaysOnEscape,
  });

  if (loading || !bootstrap) {
    return (
      <div className="obsidian-shell h-screen w-screen flex items-center justify-center text-xs text-[var(--text-secondary)]">
        <AmbientBackdrop />
        <span className="relative z-10">Chargement de Malvision 2.0…</span>
      </div>
    );
  }

  return (
    <div className="obsidian-shell h-screen w-screen flex flex-col p-2.5 gap-2.5 text-[var(--text-primary)] overflow-hidden">
      <AmbientBackdrop />
      <Titlebar
        appVersion={updater.appVersion}
        vaults={workspace.vaults}
        themeMode={settings.theme_mode}
        isPortable={bootstrap.is_portable}
        minimal={viewState !== "cockpit"}
        sidebarCollapsed={sidebarCollapsed}
        onToggleSidebar={() => setSidebarCollapsed((c) => !c)}
        onOpenPalette={() => overlays.setPaletteOpen(true)}
        onClickVault={() => overlays.setVaultsOpen(true)}
        onToggleTheme={handleToggleTheme}
        onLockApp={lockApplication}
        onOpenSettings={() => overlays.setSettingsOpen(true)}
        availableUpdateVersion={updater.availableUpdate?.latest_version ?? null}
        onOpenUpdateModal={() => updater.setModalOpen(true)}
      />

      {viewState === "onboarding" ? (
        <OnboardingWizard
          onCompleted={reloadAll}
          onError={(msg) => pushToast("Action impossible", "error", msg)}
          onSuccess={(msg, detail) => pushToast(msg, "success", detail)}
        />
      ) : viewState === "locked" ? (
        <AppLockScreen
          vaults={workspace.vaults}
          onUnlocked={(ws) => {
            applyWorkspace(ws);
            if (ws.vaults.some((v) => v.status === "unlocked")) {
              setIsAppLocked(false);
            }
          }}
          onError={(msg) => pushToast("Déverrouillage impossible", "error", msg)}
        />
      ) : (
        <>
          <div className="relative z-10 flex-1 min-h-0 flex gap-2.5">
            {!sidebarCollapsed && (
              <Sidebar
                width={sidebarWidthPreview ?? settings.sidebar_width}
                onWidthPreview={setSidebarWidthPreview}
                onWidthCommit={(next) => {
                  setSidebarWidthPreview(null);
                  void updateUiSettings({ ...settings, sidebar_width: Math.round(next) });
                }}
                searchInputRef={searchInputRef}
                filter={filters.filter}
                onFilterChange={filters.handleFilterChange}
                folders={workspace.folders}
                connections={workspace.connections}
                vaults={workspace.vaults}
                expandedIds={filters.expandedIds}
                probeStatuses={net.statuses}
                isScanningProbes={net.isScanning}
                onRefreshProbes={() => void net.refreshAll()}
                selectedConnectionId={filters.selectedConnectionId}
                selectedFolderId={filters.selectedFolderId}
                onToggleExpand={filters.handleToggleExpand}
                onExpandAll={() => filters.setExpandedIds(new Set(workspace.folders.map((f) => f.folder.id)))}
                onCollapseAll={() => filters.setExpandedIds(new Set())}
                onSelectFolder={filters.handleSelectFolder}
                onSelectConnection={filters.handleSelectConnection}
                onLaunchConnection={(item) => void tabs.openSessionForConnection(item)}
                onContextMenuFolder={(item, x, y) => overlays.setContextMenu({ kind: "folder", item, x, y })}
                onContextMenuConnection={(item, x, y) => overlays.setContextMenu({ kind: "connection", item, x, y })}
                onMoveItem={(payload, target) => void actions.handleMoveItem(payload, target)}
                onNewConnection={() => overlays.openNewConnection()}
                onNewFolder={() => overlays.openNewFolder()}
                onOpenVaults={() => overlays.setVaultsOpen(true)}
                onOpenCredentials={() => overlays.setCredentialsOpen(true)}
                onOpenSnippets={() => overlays.setSnippetsOpen(true)}
                onOpenSettings={() => overlays.setSettingsOpen(true)}
              />
            )}

            <MainWorkspaceArea
              workspace={workspace}
              writableVaults={writableVaults}
              probeStatuses={net.statuses}
              wolWatches={net.wolWatches}
              onlineCount={net.onlineCount}
              offlineCount={net.offlineCount}
              isScanningProbes={net.isScanning}
              onRefreshProbes={() => void net.refreshAll()}
              dashboardLayout={settings.dashboard_layout}
              onChangeDashboardLayout={handleChangeDashboardLayout}
              clipboardClearSecs={settings.clipboard_clear_secs}
              personalVaultId={effectivePersonalVaultId}
              isObscured={overlays.isAnyModalOpen || updater.modalOpen || updater.whatsNewOpen}
              selectedConnection={selectedConnection}
              selectedConnectionId={filters.selectedConnectionId}
              selectedFolderId={filters.selectedFolderId}
              selectedTag={filters.selectedTag}
              sessions={tabs.sessions}
              panes={tabs.panes}
              layoutMode={tabs.layoutMode}
              splitRatio={tabs.splitRatio}
              focusedPaneIndex={tabs.focusedPaneIndex}
              onRatioChange={tabs.setSplitRatio}
              onFocusPane={tabs.setFocusedPaneIndex}
              onSelectTab={filters.handleSelectTab}
              onCloseTab={(sid) => void tabs.closeTab(sid)}
              onCloseOtherTabs={(p, keep) => void tabs.closeOtherTabs(p, keep)}
              onDuplicateSession={(sid) => void tabs.duplicateSessionTab(sid)}
              onReconnectSession={(sid) => void tabs.reconnectSessionTab(sid)}
              onDetachSession={(sid) => void tabs.detachTabToWindow(sid)}
              onMoveTabToPane={tabs.moveTabToPane}
              onSplitMode={tabs.splitWithMode}
              onToggleSplitHorizontal={tabs.toggleSplitHorizontal}
              onToggleSplitVertical={tabs.toggleSplitVertical}
              onSwapPanes={tabs.swapPanes}
              onSwitchOrientation={tabs.switchSplitOrientation}
              onOpenSplitPicker={tabs.openSplitPickerInPane1}
              onCloseSplit={tabs.closeSplit}
              onOpenPalette={() => overlays.setPaletteOpen(true)}
              onClearFolderFilter={() => filters.setSelectedFolderId(null)}
              onSelectTag={filters.setSelectedTag}
              onToggleTag={filters.handleToggleTag}
              onClearTagFilter={() => filters.setSelectedTag(null)}
              onResetAllFilters={filters.resetDashboardFilters}
              onSelectConnection={filters.handleSelectConnection}
              onLaunchConnection={(item) => void tabs.openSessionForConnection(item)}
              onLaunchConnectionInPane={(item, pane) => void tabs.openSessionForConnection(item, pane)}
              onToggleFavorite={(id, cur) => void actions.handleToggleOverrideFlag("connection", id, "is_favorite", cur)}
              onCopyHost={actions.handleCopyHost}
              onCopyPassword={(id) => void actions.handleCopyPassword(id)}
              onSendWol={(item) => void actions.handleSendWol(item)}
              onProbeOne={(id) => void net.probeOne(id)}
              onOpenNetworkDiag={overlays.openNetworkDiag}
              onWakeAndWait={(item) => void net.wakeAndWait(item)}
              onCancelWake={(id) => void net.cancelWake(id)}
              onNewConnection={() => overlays.openNewConnection()}
              onContextMenuConnection={(item, x, y) => overlays.setContextMenu({ kind: "connection", item, x, y })}
              onSavePersonalNotes={actions.handleSavePersonalNotes}
              onSaveSharedNotes={actions.handleSaveSharedNotes}
              onCreateSshSnippet={actions.handleCreateSshSnippet}
              onNotify={pushToast}
              onOpenSettings={() => overlays.setSettingsOpen(true)}
              onEditConnection={overlays.openEditConnection}
              onDuplicateConnection={(id) => void actions.handleDuplicateConnection(id)}
              onMoveToVault={(id, targetId) => void actions.handleMoveConnectionToVault(id, targetId)}
              onDuplicateToVault={(id, targetId) => void actions.handleDuplicateConnectionToVault(id, targetId)}
              onDeleteConnection={(item) => void actions.handleDeleteConnection(item)}
            />
          </div>

          <StatusBar
            vaults={workspace.vaults}
            connectionCount={workspace.connections.length}
            onlineCount={net.onlineCount}
            offlineCount={net.offlineCount}
            isScanningProbes={net.isScanning}
            onRefreshProbes={() => void net.refreshAll()}
            lastSyncAt={lastSyncAt}
            onRefreshSync={() => void actions.handleRefreshSync()}
          />

          <ContextMenu
            menu={overlays.contextMenu}
            clipboardClearSecs={settings.clipboard_clear_secs}
            writableVaults={writableVaults}
            onClose={() => overlays.setContextMenu(null)}
            onConnect={(item) => void tabs.openSessionForConnection(item)}
            onTogglePin={(kind, id, cur) => void actions.handleToggleOverrideFlag(kind, id, "is_pinned", cur)}
            onToggleFavorite={(kind, id, cur) => void actions.handleToggleOverrideFlag(kind, id, "is_favorite", cur)}
            onSendWol={(item) => void actions.handleSendWol(item)}
            onWakeAndWait={(item) => void net.wakeAndWait(item)}
            onProbeConnection={(id) => void net.probeOne(id)}
            onOpenNetworkDiag={overlays.openNetworkDiag}
            onCopyHost={actions.handleCopyHost}
            onCopyPassword={(id) => void actions.handleCopyPassword(id)}
            onDuplicateConnection={(id) => void actions.handleDuplicateConnection(id)}
            onMoveToVault={(id, targetId) => void actions.handleMoveConnectionToVault(id, targetId)}
            onDuplicateToVault={(id, targetId) => void actions.handleDuplicateConnectionToVault(id, targetId)}
            onEditConnection={overlays.openEditConnection}
            onDeleteConnection={(item) => void actions.handleDeleteConnection(item)}
            onNewConnectionInFolder={overlays.openNewConnection}
            onNewSubfolder={overlays.openNewFolder}
            onEditFolder={overlays.openEditFolder}
            onDeleteFolder={(item) => void actions.handleDeleteFolder(item)}
          />

          <AppModals
            bootstrap={bootstrap}
            effectivePersonalVaultId={effectivePersonalVaultId}
            workspace={workspace}
            sessions={tabs.sessions}
            settings={settings}
            paletteOpen={overlays.paletteOpen}
            vaultsOpen={overlays.vaultsOpen}
            credentialsOpen={overlays.credentialsOpen}
            snippetsOpen={overlays.snippetsOpen}
            settingsOpen={overlays.settingsOpen}
            unlockTarget={overlays.unlockTarget}
            diagTarget={overlays.diagTarget}
            connModalState={overlays.connModalState}
            folderModalState={overlays.folderModalState}
            onClosePalette={() => overlays.setPaletteOpen(false)}
            onCloseVaults={() => overlays.setVaultsOpen(false)}
            onCloseCredentials={() => overlays.setCredentialsOpen(false)}
            onCloseSnippets={() => overlays.setSnippetsOpen(false)}
            onCloseSettings={() => overlays.setSettingsOpen(false)}
            onCloseUnlock={() => overlays.setUnlockTarget(null)}
            onCloseDiag={() => overlays.setDiagTarget(null)}
            onCloseConnModal={() => overlays.setConnModalState((s) => ({ ...s, open: false }))}
            onCloseFolderModal={() => overlays.setFolderModalState((s) => ({ ...s, open: false }))}
            onOpenVaults={() => overlays.setVaultsOpen(true)}
            onOpenUnlock={overlays.setUnlockTarget}
            onOpenSettings={() => overlays.setSettingsOpen(true)}
            onNewConnection={() => overlays.openNewConnection()}
            onToggleTheme={handleToggleTheme}
            onLockApp={lockApplication}
            onSelectFolder={filters.handleSelectFolderFromPalette}
            onSelectTag={filters.handleToggleTag}
            onFocusSession={tabs.focusSessionById}
            onLaunchConnection={(item) => void tabs.openSessionForConnection(item)}
            onImportV1={() => void actions.handleImportV1Action()}
            onOpenNetworkDiag={() => overlays.openNetworkDiag(selectedConnection)}
            onRefreshProbes={() => void net.refreshAll()}
            onCopyAddress={actions.handleCopyHost}
            onSaveSettings={updateUiSettings}
            applyWorkspace={applyWorkspace}
            reloadAll={reloadAll}
            pushToast={pushToast}
            updater={updater}
          />
        </>
      )}

      <ExitConfirmModal
        open={overlays.exitPromptCount !== null}
        activeSessionCount={overlays.exitPromptCount ?? 0}
        onCancel={() => overlays.setExitPromptCount(null)}
        onConfirmQuit={() => void api.confirmQuitApp()}
      />

      <ToastContainer toasts={toasts} onDismiss={dismissToast} />
    </div>
  );
}
