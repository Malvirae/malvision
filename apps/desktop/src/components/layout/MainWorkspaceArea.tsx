import { useMemo, useState } from "react";
import { Columns2, Plus, X } from "lucide-react";
import type { LayoutMode, PaneState } from "../../hooks/useWorkspaceTabs";
import { HOME_TAB_ID } from "../../hooks/useWorkspaceTabs";
import type {
  MergedConnection,
  SessionTab,
  UiDensity,
  VaultSummary,
  WorkspaceSnapshot,
} from "../../types/models";
import { Button } from "../ui/Button";
import { SplitContainer } from "../tabs/SplitContainer";
import { TabBar } from "../tabs/TabBar";
import { TabContextMenu, type TabContextMenuState } from "../tabs/TabContextMenu";
import { SessionViewport } from "../tabs/SessionViewport";
import { ConnectionInspector } from "../workspace/ConnectionInspector";
import { HomeDashboard } from "../workspace/HomeDashboard";

interface MainWorkspaceAreaProps {
  workspace: WorkspaceSnapshot;
  writableVaults: VaultSummary[];
  density: UiDensity;
  clipboardClearSecs: number;
  personalVaultId: string;
  isObscured: boolean;
  selectedConnection: MergedConnection | null;
  selectedConnectionId: string | null;
  selectedFolderId: string | null;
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
  onSplitMode: (mode: "split-horizontal" | "split-vertical", tabId?: string) => void;
  onToggleSplitHorizontal: () => void;
  onToggleSplitVertical: () => void;
  onCloseSplit: () => void;
  onOpenPalette: () => void;
  onClearFolderFilter: () => void;
  onSelectConnection: (id: string | null) => void;
  onLaunchConnection: (item: MergedConnection) => void;
  onToggleFavorite: (id: string, current: boolean) => void;
  onCopyHost: (host: string) => void;
  onCopyPassword: (connId: string) => void;
  onSendWol: (item: MergedConnection) => void;
  onNewConnection: () => void;
  onContextMenuConnection: (item: MergedConnection, x: number, y: number) => void;
  onSavePersonalNotes: (item: MergedConnection, notes: string) => Promise<void>;
  onSaveSharedNotes: (item: MergedConnection, notes: string) => Promise<void>;
  onCreateSshSnippet: (name: string, command: string) => Promise<void>;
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
  density,
  clipboardClearSecs,
  personalVaultId,
  isObscured,
  selectedConnection,
  selectedConnectionId,
  selectedFolderId,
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
  onCloseSplit,
  onOpenPalette,
  onClearFolderFilter,
  onSelectConnection,
  onLaunchConnection,
  onToggleFavorite,
  onCopyHost,
  onCopyPassword,
  onSendWol,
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
          onCloseSplit={paneIndex === 1 ? onCloseSplit : undefined}
          onOpenPalette={onOpenPalette}
        />

        {paneIndex === 1 && !activeSession ? (
          <EmptySplitDropzone
            onDropTab={(tabId) => onMoveTabToPane(tabId, 1)}
            onOpenPalette={onOpenPalette}
            onCloseSplit={onCloseSplit}
          />
        ) : activeTabId === HOME_TAB_ID || !activeSession ? (
          <div className="flex-1 min-w-0 min-h-0 flex">
            <HomeDashboard
              density={density}
              vaults={workspace.vaults}
              folders={workspace.folders}
              connections={workspace.connections}
              recentEntries={workspace.recent_connections}
              selectedConnectionId={selectedConnectionId}
              selectedFolderId={selectedFolderId}
              onClearFolderFilter={onClearFolderFilter}
              onSelectConnection={onSelectConnection}
              onLaunchConnection={onLaunchConnection}
              onToggleFavorite={onToggleFavorite}
              onCopyHost={onCopyHost}
              onCopyPassword={onCopyPassword}
              onSendWol={onSendWol}
              onNewConnection={onNewConnection}
              onContextMenuConnection={onContextMenuConnection}
            />
            <ConnectionInspector
              item={selectedConnection}
              vault={workspace.vaults.find((v) => v.id === selectedConnection?.source_vault_id)}
              otherVaults={writableVaults.filter(
                (v) => v.id !== selectedConnection?.source_vault_id,
              )}
              density={density}
              clipboardClearSecs={clipboardClearSecs}
              onClose={() => onSelectConnection(null)}
              onConnect={onLaunchConnection}
              onSendWol={onSendWol}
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
          </div>
        ) : (
          <SessionViewport
            session={activeSession}
            connection={
              workspace.connections.find(
                (c) => c.connection.id === activeSession.connection_id,
              ) ?? null
            }
            vault={workspace.vaults.find((v) => v.id === activeSession.vault_id)}
            snippets={workspace.snippets}
            personalVaultId={personalVaultId}
            clipboardClearSecs={clipboardClearSecs}
            isObscured={isObscured || Boolean(tabMenu)}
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

  return (
    <>
      <SplitContainer
        layoutMode={layoutMode}
        splitRatio={splitRatio}
        focusedPaneIndex={focusedPaneIndex}
        onRatioChange={onRatioChange}
        onFocusPane={onFocusPane}
        primaryPane={renderPane(0)}
        secondaryPane={renderPane(1)}
      />

      <TabContextMenu
        menu={tabMenu}
        layoutMode={layoutMode}
        onClose={() => setTabMenu(null)}
        onDuplicate={onDuplicateSession}
        onMoveToOtherPane={onMoveTabToPane}
        onSplitMode={(mode, tabId) => onSplitMode(mode, tabId)}
        onDetach={onDetachSession}
        onCloseOthers={onCloseOtherTabs}
        onCloseTab={onCloseTab}
      />
    </>
  );
}

function EmptySplitDropzone({
  onDropTab,
  onOpenPalette,
  onCloseSplit,
}: {
  onDropTab: (tabId: string) => void;
  onOpenPalette: () => void;
  onCloseSplit: () => void;
}) {
  const [dragOver, setDragOver] = useState(false);

  return (
    <div
      onDragOver={(e) => {
        if (e.dataTransfer.types.includes("application/malvision-tab")) {
          e.preventDefault();
          setDragOver(true);
        }
      }}
      onDragLeave={() => setDragOver(false)}
      onDrop={(e) => {
        setDragOver(false);
        const raw = e.dataTransfer.getData("application/malvision-tab");
        if (!raw) return;
        try {
          const parsed = JSON.parse(raw) as { tabId?: string };
          if (parsed.tabId) onDropTab(parsed.tabId);
        } catch {
          // ignore
        }
      }}
      className={`flex-1 min-h-0 flex flex-col items-center justify-center p-6 text-center transition-colors ${
        dragOver ? "bg-[var(--accent-soft)]/50 ring-2 ring-inset ring-[var(--accent)]" : ""
      }`}
    >
      <div className="max-w-sm rounded-xl border border-dashed border-[var(--border-strong)] bg-[var(--bg-surface)]/70 p-6 flex flex-col items-center gap-3">
        <div className="w-9 h-9 rounded-lg bg-[var(--accent-soft)] text-[var(--accent-hover)] flex items-center justify-center">
          <Columns2 className="w-4 h-4" />
        </div>
        <p className="text-xs text-[var(--text-secondary)] leading-relaxed">
          Glissez un onglet de session ici ou lancez une connexion dans ce panneau
        </p>
        <div className="flex items-center gap-2 mt-1">
          <Button size="xs" variant="primary" icon={<Plus className="w-3 h-3" />} onClick={onOpenPalette}>
            Ouvrir (Ctrl+K)
          </Button>
          <Button size="xs" variant="ghost" icon={<X className="w-3 h-3" />} onClick={onCloseSplit}>
            Fermer le split
          </Button>
        </div>
      </div>
    </div>
  );
}
