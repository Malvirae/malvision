import { useCallback, useMemo, useRef, useState } from "react";
import type { TreeFilter } from "./lib/tree";
import { useKeyboardShortcuts } from "./hooks/useKeyboardShortcuts";
import { useTheme } from "./hooks/useTheme";
import { useToasts } from "./hooks/useToasts";
import { useWorkspace } from "./hooks/useWorkspace";
import { useWorkspaceActions } from "./hooks/useWorkspaceActions";
import type { MergedConnection, MergedFolder, UiThemeMode, VaultSummary } from "./types/models";
import { Titlebar } from "./components/layout/Titlebar";
import { Sidebar } from "./components/layout/Sidebar";
import { StatusBar } from "./components/layout/StatusBar";
import { ContextMenu, type ContextMenuState } from "./components/tree/ContextMenu";
import { HomeDashboard } from "./components/workspace/HomeDashboard";
import { ConnectionInspector } from "./components/workspace/ConnectionInspector";
import { OnboardingView } from "./components/onboarding/OnboardingView";
import { AppModals } from "./components/modals/AppModals";
import { ToastContainer } from "./components/ui/ToastContainer";

export function App() {
  const { toasts, pushToast, dismissToast } = useToasts();
  const {
    bootstrap,
    setBootstrap,
    workspace,
    applyWorkspace,
    reloadAll,
    loading,
    lastSyncAt,
    updateUiSettings,
  } = useWorkspace(pushToast);

  const settings = bootstrap?.ui_settings ?? {
    theme_mode: "dark" as const,
    density: "comfortable" as const,
    sidebar_width: 296,
    close_to_tray: false,
    lock_on_tray_minimize: false,
    start_minimized: false,
    clipboard_clear_secs: 20,
  };
  useTheme(settings.theme_mode, settings.density);
  const writableVaults = useMemo(
    () => workspace.vaults.filter((v) => v.status === "unlocked" && !v.is_read_only),
    [workspace.vaults],
  );

  const [sidebarWidthPreview, setSidebarWidthPreview] = useState<number | null>(null);
  const [filter, setFilter] = useState<TreeFilter>({ query: "", scope: "all", protocol: "all" });
  const [expandedIds, setExpandedIds] = useState<Set<string>>(new Set());
  const [selectedConnectionId, setSelectedConnectionId] = useState<string | null>(null);
  const [selectedFolderId, setSelectedFolderId] = useState<string | null>(null);
  const [contextMenu, setContextMenu] = useState<ContextMenuState>(null);

  const [paletteOpen, setPaletteOpen] = useState(false);
  const [vaultsOpen, setVaultsOpen] = useState(false);
  const [credentialsOpen, setCredentialsOpen] = useState(false);
  const [snippetsOpen, setSnippetsOpen] = useState(false);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [unlockTarget, setUnlockTarget] = useState<VaultSummary | null>(null);

  const [connModalState, setConnModalState] = useState<{
    open: boolean;
    editing: MergedConnection | null;
    folderId: string | null;
    vaultId: string | null;
  }>({ open: false, editing: null, folderId: null, vaultId: null });

  const [folderModalState, setFolderModalState] = useState<{
    open: boolean;
    editing: MergedFolder | null;
    parentId: string | null;
    vaultId: string | null;
  }>({ open: false, editing: null, parentId: null, vaultId: null });

  const searchInputRef = useRef<HTMLInputElement>(null);

  const actions = useWorkspaceActions({
    workspace,
    selectedConnectionId,
    selectedFolderId,
    setSelectedConnectionId,
    setSelectedFolderId,
    setExpandedIds,
    applyWorkspace,
    reloadAll,
    pushToast,
  });

  const selectedConnection = useMemo(
    () =>
      workspace.connections.find((c) => c.connection.id === selectedConnectionId) ?? null,
    [workspace.connections, selectedConnectionId],
  );

  const handleToggleDensity = useCallback(() => {
    const next = settings.density === "comfortable" ? "compact" : "comfortable";
    void updateUiSettings({ ...settings, density: next });
  }, [settings, updateUiSettings]);

  const handleCycleTheme = useCallback(() => {
    const order: UiThemeMode[] = ["dark", "light", "system"];
    const next = order[(order.indexOf(settings.theme_mode) + 1) % order.length];
    void updateUiSettings({ ...settings, theme_mode: next });
  }, [settings, updateUiSettings]);

  useKeyboardShortcuts({
    onOpenPalette: () => setPaletteOpen(true),
    onFocusSearch: () => searchInputRef.current?.focus(),
    onNewConnection: () =>
      setConnModalState({
        open: true,
        editing: null,
        folderId: selectedFolderId,
        vaultId: null,
      }),
    onOpenSettings: () => setSettingsOpen(true),
    onEscape: () => {
      setContextMenu(null);
      setPaletteOpen(false);
    },
  });

  if (loading || !bootstrap) {
    return (
      <div className="h-screen w-screen flex items-center justify-center bg-[var(--bg-app)] text-xs text-[var(--text-secondary)]">
        Chargement de Malvision 2.0…
      </div>
    );
  }

  return (
    <div className="h-screen w-screen flex flex-col bg-[var(--bg-app)] text-[var(--text-primary)] overflow-hidden">
      <Titlebar
        vaults={workspace.vaults}
        themeMode={settings.theme_mode}
        density={settings.density}
        onOpenPalette={() => setPaletteOpen(true)}
        onClickVault={(v) => (v.status === "locked" ? setUnlockTarget(v) : setVaultsOpen(true))}
        onToggleDensity={handleToggleDensity}
        onCycleTheme={handleCycleTheme}
        onOpenSettings={() => setSettingsOpen(true)}
      />

      <div className="flex-1 min-h-0 flex">
        {!bootstrap.onboarding_completed ? (
          <OnboardingView
            onCompleted={reloadAll}
            onError={(msg) => pushToast("Action impossible", "error", msg)}
            onSuccess={(msg, detail) => pushToast(msg, "success", detail)}
          />
        ) : (
          <>
            <Sidebar
              width={sidebarWidthPreview ?? settings.sidebar_width}
              density={settings.density}
              onWidthPreview={setSidebarWidthPreview}
              onWidthCommit={(next) => {
                setSidebarWidthPreview(null);
                void updateUiSettings({ ...settings, sidebar_width: Math.round(next) });
              }}
              searchInputRef={searchInputRef}
              filter={filter}
              onFilterChange={setFilter}
              folders={workspace.folders}
              connections={workspace.connections}
              expandedIds={expandedIds}
              selectedConnectionId={selectedConnectionId}
              selectedFolderId={selectedFolderId}
              onToggleExpand={(id) =>
                setExpandedIds((prev) => {
                  const next = new Set(prev);
                  if (next.has(id)) next.delete(id);
                  else next.add(id);
                  return next;
                })
              }
              onExpandAll={() =>
                setExpandedIds(new Set(workspace.folders.map((f) => f.folder.id)))
              }
              onCollapseAll={() => setExpandedIds(new Set())}
              onSelectFolder={setSelectedFolderId}
              onSelectConnection={setSelectedConnectionId}
              onLaunchConnection={(item) => void actions.handleLaunchConnection(item)}
              onContextMenuFolder={(item, x, y) => setContextMenu({ kind: "folder", item, x, y })}
              onContextMenuConnection={(item, x, y) =>
                setContextMenu({ kind: "connection", item, x, y })
              }
              onMoveItem={(payload, target) => void actions.handleMoveItem(payload, target)}
              onNewConnection={() =>
                setConnModalState({
                  open: true,
                  editing: null,
                  folderId: selectedFolderId,
                  vaultId: null,
                })
              }
              onNewFolder={() =>
                setFolderModalState({
                  open: true,
                  editing: null,
                  parentId: selectedFolderId,
                  vaultId: null,
                })
              }
              onOpenVaults={() => setVaultsOpen(true)}
              onOpenCredentials={() => setCredentialsOpen(true)}
              onOpenSnippets={() => setSnippetsOpen(true)}
              onOpenSettings={() => setSettingsOpen(true)}
            />

            <HomeDashboard
              density={settings.density}
              vaults={workspace.vaults}
              folders={workspace.folders}
              connections={workspace.connections}
              recentEntries={workspace.recent_connections}
              selectedConnectionId={selectedConnectionId}
              selectedFolderId={selectedFolderId}
              onClearFolderFilter={() => setSelectedFolderId(null)}
              onSelectConnection={setSelectedConnectionId}
              onLaunchConnection={(item) => void actions.handleLaunchConnection(item)}
              onToggleFavorite={(id, cur) =>
                void actions.handleToggleOverrideFlag("connection", id, "is_favorite", cur)
              }
              onCopyHost={actions.handleCopyHost}
              onCopyPassword={(id) => void actions.handleCopyPassword(id)}
              onSendWol={(item) => void actions.handleSendWol(item)}
              onNewConnection={() =>
                setConnModalState({
                  open: true,
                  editing: null,
                  folderId: selectedFolderId,
                  vaultId: null,
                })
              }
              onContextMenuConnection={(item, x, y) =>
                setContextMenu({ kind: "connection", item, x, y })
              }
            />

            <ConnectionInspector
              item={selectedConnection}
              vault={workspace.vaults.find((v) => v.id === selectedConnection?.source_vault_id)}
              otherVaults={writableVaults.filter(
                (v) => v.id !== selectedConnection?.source_vault_id,
              )}
              density={settings.density}
              clipboardClearSecs={settings.clipboard_clear_secs}
              onClose={() => setSelectedConnectionId(null)}
              onConnect={(item) => void actions.handleLaunchConnection(item)}
              onSendWol={(item) => void actions.handleSendWol(item)}
              onCopyHost={actions.handleCopyHost}
              onCopyPassword={(id) => void actions.handleCopyPassword(id)}
              onToggleFavorite={(id, cur) =>
                void actions.handleToggleOverrideFlag("connection", id, "is_favorite", cur)
              }
              onTogglePin={(id, cur) =>
                void actions.handleToggleOverrideFlag("connection", id, "is_pinned", cur)
              }
              onSavePersonalNotes={actions.handleSavePersonalNotes}
              onSaveSharedNotes={actions.handleSaveSharedNotes}
              onEdit={(item) =>
                setConnModalState({
                  open: true,
                  editing: item,
                  folderId: item.connection.folder_id,
                  vaultId: item.source_vault_id,
                })
              }
              onDuplicate={(id) => void actions.handleDuplicateConnection(id)}
              onMoveToVault={(id, targetId) =>
                void actions.handleMoveConnectionToVault(id, targetId)
              }
              onDuplicateToVault={(id, targetId) =>
                void actions.handleDuplicateConnectionToVault(id, targetId)
              }
              onDelete={(item) => void actions.handleDeleteConnection(item)}
            />
          </>
        )}
      </div>

      <StatusBar
        vaults={workspace.vaults}
        connectionCount={workspace.connections.length}
        density={settings.density}
        lastSyncAt={lastSyncAt}
        onRefreshSync={() => void actions.handleRefreshSync()}
      />

      <ContextMenu
        menu={contextMenu}
        clipboardClearSecs={settings.clipboard_clear_secs}
        writableVaults={writableVaults}
        onClose={() => setContextMenu(null)}
        onConnect={(item) => void actions.handleLaunchConnection(item)}
        onTogglePin={(kind, id, cur) =>
          void actions.handleToggleOverrideFlag(kind, id, "is_pinned", cur)
        }
        onToggleFavorite={(kind, id, cur) =>
          void actions.handleToggleOverrideFlag(kind, id, "is_favorite", cur)
        }
        onSendWol={(item) => void actions.handleSendWol(item)}
        onCopyHost={actions.handleCopyHost}
        onCopyPassword={(id) => void actions.handleCopyPassword(id)}
        onDuplicateConnection={(id) => void actions.handleDuplicateConnection(id)}
        onMoveToVault={(id, targetId) =>
          void actions.handleMoveConnectionToVault(id, targetId)
        }
        onDuplicateToVault={(id, targetId) =>
          void actions.handleDuplicateConnectionToVault(id, targetId)
        }
        onEditConnection={(item) =>
          setConnModalState({
            open: true,
            editing: item,
            folderId: item.connection.folder_id,
            vaultId: item.source_vault_id,
          })
        }
        onDeleteConnection={(item) => void actions.handleDeleteConnection(item)}
        onNewConnectionInFolder={(folderId, vaultId) =>
          setConnModalState({ open: true, editing: null, folderId, vaultId })
        }
        onNewSubfolder={(parentId, vaultId) =>
          setFolderModalState({ open: true, editing: null, parentId, vaultId })
        }
        onEditFolder={(item) =>
          setFolderModalState({
            open: true,
            editing: item,
            parentId: item.folder.parent_id,
            vaultId: item.source_vault_id,
          })
        }
        onDeleteFolder={(item) => void actions.handleDeleteFolder(item)}
      />

      <AppModals
        bootstrap={bootstrap}
        workspace={workspace}
        settings={settings}
        paletteOpen={paletteOpen}
        vaultsOpen={vaultsOpen}
        credentialsOpen={credentialsOpen}
        snippetsOpen={snippetsOpen}
        settingsOpen={settingsOpen}
        unlockTarget={unlockTarget}
        connModalState={connModalState}
        folderModalState={folderModalState}
        onClosePalette={() => setPaletteOpen(false)}
        onCloseVaults={() => setVaultsOpen(false)}
        onCloseCredentials={() => setCredentialsOpen(false)}
        onCloseSnippets={() => setSnippetsOpen(false)}
        onCloseSettings={() => setSettingsOpen(false)}
        onCloseUnlock={() => setUnlockTarget(null)}
        onCloseConnModal={() => setConnModalState((s) => ({ ...s, open: false }))}
        onCloseFolderModal={() => setFolderModalState((s) => ({ ...s, open: false }))}
        onOpenVaults={() => setVaultsOpen(true)}
        onOpenUnlock={setUnlockTarget}
        onOpenSettings={() => setSettingsOpen(true)}
        onNewConnection={() =>
          setConnModalState({
            open: true,
            editing: null,
            folderId: selectedFolderId,
            vaultId: null,
          })
        }
        onToggleTheme={handleCycleTheme}
        onToggleDensity={handleToggleDensity}
        onSelectFolder={(folderId) => {
          setSelectedFolderId(folderId);
          setExpandedIds((prev) => new Set(prev).add(folderId));
        }}
        onLaunchConnection={(item) => void actions.handleLaunchConnection(item)}
        onImportV1={() => void actions.handleImportV1Action()}
        onSaveSettings={updateUiSettings}
        applyWorkspace={applyWorkspace}
        reloadAll={reloadAll}
        setBootstrap={setBootstrap}
        pushToast={pushToast}
      />

      <ToastContainer toasts={toasts} onDismiss={dismissToast} />
    </div>
  );
}
