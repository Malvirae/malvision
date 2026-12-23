import { api } from "../../lib/api";
import type { ToastTone } from "../../hooks/useToasts";
import type {
  BootstrapState,
  MergedConnection,
  MergedFolder,
  NetworkDiagTarget,
  SessionTab,
  Snippet,
  UiSettings,
  UpdateCheckResultDto,
  UpdaterProgressEvent,
  VaultSummary,
  WorkspaceSnapshot,
} from "../../types/models";
import { UnlockVaultModal } from "../onboarding/UnlockVaultModal";
import { CommandPalette } from "../palette/CommandPalette";
import { AdminSortModal, type PendingAdminSort } from "./AdminSortModal";
import { ConnectionModal } from "./ConnectionModal";
import { CredentialsModal } from "./CredentialsModal";
import { FolderModal } from "./FolderModal";
import { NetworkDiagnosticsModal } from "./NetworkDiagnosticsModal";
import { SettingsModal } from "./SettingsModal";
import { SnippetsModal } from "./SnippetsModal";
import { UpdateModal } from "./UpdateModal";
import { VaultsModal } from "./VaultsModal";
import { WhatsNewModal } from "./WhatsNewModal";

export interface AppModalsUpdaterProps {
  availableUpdate: UpdateCheckResultDto | null;
  modalOpen: boolean;
  whatsNewOpen: boolean;
  openWhatsNew: () => void;
  closeWhatsNew: () => void;
  appVersion: string;
  currentReleaseNotes: string;
  releasesUrl: string;
  installing: boolean;
  progress: UpdaterProgressEvent | null;
  installError: string | null;
  closeModal: () => void;
  checkNow: () => Promise<UpdateCheckResultDto>;
  installUpdate: () => Promise<void>;
}

interface AppModalsProps {
  bootstrap: BootstrapState;
  effectivePersonalVaultId: string;
  workspace: WorkspaceSnapshot;
  sessions: SessionTab[];
  settings: UiSettings;
  paletteOpen: boolean;
  vaultsOpen: boolean;
  credentialsOpen: boolean;
  snippetsOpen: boolean;
  settingsOpen: boolean;
  unlockTarget: VaultSummary | null;
  diagTarget: NetworkDiagTarget | null;
  pendingAdminSort: PendingAdminSort | null;
  onCancelAdminSort: () => void;
  onConfirmAdminSort: (adminPassword: string) => Promise<void>;
  connModalState: {
    open: boolean;
    editing: MergedConnection | null;
    folderId: string | null;
    vaultId: string | null;
  };
  folderModalState: {
    open: boolean;
    editing: MergedFolder | null;
    parentId: string | null;
    vaultId: string | null;
  };
  onClosePalette: () => void;
  onCloseVaults: () => void;
  onCloseCredentials: () => void;
  onCloseSnippets: () => void;
  onCloseSettings: () => void;
  onCloseUnlock: () => void;
  onCloseDiag: () => void;
  onCloseConnModal: () => void;
  onCloseFolderModal: () => void;
  onOpenVaults: () => void;
  onOpenUnlock: (v: VaultSummary) => void;
  onOpenSettings: () => void;
  onNewConnection: () => void;
  onToggleTheme: () => void;
  onLockApp: () => void;
  onSelectFolder: (folderId: string) => void;
  onSelectTag: (tagName: string) => void;
  onFocusSession: (sessionId: string) => void;
  onLaunchConnection: (item: MergedConnection) => void;
  onImportV1: () => void;
  onOpenNetworkDiag: () => void;
  onRefreshProbes: () => void;
  onCopyAddress: (addr: string) => void;
  onSaveSettings: (next: UiSettings) => Promise<void>;
  applyWorkspace: (ws: WorkspaceSnapshot) => void;
  reloadAll: () => Promise<void>;
  pushToast: (title: string, tone?: ToastTone, detail?: string) => void;
  updater: AppModalsUpdaterProps;
}

export function AppModals({
  bootstrap,
  effectivePersonalVaultId,
  workspace,
  sessions,
  settings,
  paletteOpen,
  vaultsOpen,
  credentialsOpen,
  snippetsOpen,
  settingsOpen,
  unlockTarget,
  diagTarget,
  pendingAdminSort,
  onCancelAdminSort,
  onConfirmAdminSort,
  connModalState,
  folderModalState,
  onClosePalette,
  onCloseVaults,
  onCloseCredentials,
  onCloseSnippets,
  onCloseSettings,
  onCloseUnlock,
  onCloseDiag,
  onCloseConnModal,
  onCloseFolderModal,
  onOpenVaults,
  onOpenUnlock,
  onOpenSettings,
  onNewConnection,
  onToggleTheme,
  onLockApp,
  onSelectFolder,
  onSelectTag,
  onFocusSession,
  onLaunchConnection,
  onImportV1,
  onOpenNetworkDiag,
  onRefreshProbes,
  onCopyAddress,
  onSaveSettings,
  applyWorkspace,
  reloadAll,
  pushToast,
  updater,
}: AppModalsProps) {
  return (
    <>
      <ConnectionModal
        open={connModalState.open}
        editing={connModalState.editing}
        initialFolderId={connModalState.folderId}
        initialVaultId={connModalState.vaultId}
        personalVaultId={effectivePersonalVaultId}
        vaults={workspace.vaults}
        folders={workspace.folders}
        credentials={workspace.credentials}
        tags={workspace.tags}
        onClose={onCloseConnModal}
        onCreate={async (req) => {
          applyWorkspace(await api.createConnection(req));
          pushToast("Connexion créée", "success", req.name);
        }}
        onUpdate={async (req) => {
          applyWorkspace(await api.updateConnection(req));
          pushToast("Connexion mise à jour", "success", req.name);
        }}
        onError={(msg) => pushToast("Erreur d'enregistrement", "error", msg)}
        onMoveToVault={async (id, targetVaultId, folderId) => {
          applyWorkspace(await api.moveConnectionToVault(id, targetVaultId, folderId));
        }}
        onQuickCreateTag={async (vaultId, name) => {
          const ws = await api.upsertTag({ id: null, vault_id: vaultId, name, color: "#6366F1" });
          applyWorkspace(ws);
          const created = ws.tags.find(
            (t) => t.vault_id === vaultId && t.name.toLowerCase() === name.trim().toLowerCase(),
          );
          return created?.id ?? null;
        }}
      />

      <FolderModal
        open={folderModalState.open}
        editing={folderModalState.editing}
        initialParentId={folderModalState.parentId}
        initialVaultId={folderModalState.vaultId}
        personalVaultId={effectivePersonalVaultId}
        vaults={workspace.vaults}
        folders={workspace.folders}
        onClose={onCloseFolderModal}
        onCreate={async (req) => {
          applyWorkspace(await api.createFolder(req));
          pushToast("Dossier créé", "success", req.name);
        }}
        onUpdate={async (req) => {
          applyWorkspace(await api.updateFolder(req));
          pushToast("Dossier mis à jour", "success", req.name);
        }}
        onError={(msg) => pushToast("Erreur d'enregistrement", "error", msg)}
      />

      <CredentialsModal
        open={credentialsOpen}
        credentials={workspace.credentials}
        vaults={workspace.vaults}
        personalVaultId={effectivePersonalVaultId}
        onClose={onCloseCredentials}
        onCreate={async (req) => {
          applyWorkspace(await api.createCredential(req));
          pushToast("Identifiant créé", "success", req.name);
        }}
        onUpdate={async (req) => {
          applyWorkspace(await api.updateCredential(req));
          pushToast("Identifiant mis à jour", "success", req.name);
        }}
        onDelete={async (id) => {
          applyWorkspace(await api.deleteCredential(id));
          pushToast("Identifiant supprimé", "info");
        }}
        onCopySecret={(id) =>
          void api
            .copySecretToClipboard({ kind: "credential_secret", credential_id: id })
            .then((r) => pushToast("Secret copié", "success", `Effacé dans ${r.clear_after_secs} s.`))
            .catch((e) => pushToast("Erreur copie", "error", String(e)))
        }
      />

      <VaultsModal
        open={vaultsOpen}
        vaults={workspace.vaults}
        globalWinLockEnabled={settings.lock_on_windows_lock}
        onClose={onCloseVaults}
        onRefresh={reloadAll}
        onOpenUnlock={onOpenUnlock}
        onToast={pushToast}
      />

      <SnippetsModal
        open={snippetsOpen}
        snippets={workspace.snippets}
        vaults={workspace.vaults}
        personalVaultId={effectivePersonalVaultId}
        onClose={onCloseSnippets}
        onCreate={async (req) => {
          applyWorkspace(await api.createSnippet(req));
          pushToast("Snippet créé", "success", req.name);
        }}
        onUpdate={async (req) => {
          applyWorkspace(await api.updateSnippet(req));
          pushToast("Snippet mis à jour", "success", req.name);
        }}
        onDelete={async (id) => {
          applyWorkspace(await api.deleteSnippet(id));
          pushToast("Snippet supprimé", "info");
        }}
        onCopyCommand={(cmd) => {
          void navigator.clipboard.writeText(cmd);
          pushToast("Commande copiée", "success");
        }}
      />

      <SettingsModal
        open={settingsOpen}
        appVersion={updater.appVersion}
        settings={settings}
        vaults={workspace.vaults}
        personalVaultId={effectivePersonalVaultId}
        dataDir={bootstrap.data_dir}
        isPortable={bootstrap.is_portable}
        onClose={onCloseSettings}
        onSave={onSaveSettings}
        onDataMutated={reloadAll}
        onCheckUpdatesNow={() => updater.checkNow()}
        onOpenWhatsNew={updater.openWhatsNew}
        onToast={pushToast}
      />

      <UpdateModal
        open={updater.modalOpen}
        update={updater.availableUpdate}
        installing={updater.installing}
        progress={updater.progress}
        error={updater.installError}
        onLater={updater.closeModal}
        onInstall={() => void updater.installUpdate()}
      />

      <WhatsNewModal
        open={updater.whatsNewOpen}
        version={updater.appVersion}
        notes={updater.currentReleaseNotes}
        releasesUrl={updater.releasesUrl}
        onClose={updater.closeWhatsNew}
      />

      <NetworkDiagnosticsModal
        open={Boolean(diagTarget)}
        target={diagTarget}
        onClose={onCloseDiag}
        onCopyAddress={onCopyAddress}
      />

      <AdminSortModal
        pending={pendingAdminSort}
        onCancel={onCancelAdminSort}
        onConfirm={onConfirmAdminSort}
      />

      <UnlockVaultModal
        vault={unlockTarget}
        onClose={onCloseUnlock}
        onUnlock={async (vaultId, password, remember) => {
          const ws = await api.unlockVault({
            vault_id: vaultId,
            password,
            remember_on_this_pc: remember,
          });
          applyWorkspace(ws);
          pushToast("Coffre déverrouillé", "success");
        }}
      />

      <CommandPalette
        open={paletteOpen}
        sessions={sessions}
        connections={workspace.connections}
        folders={workspace.folders}
        snippets={workspace.snippets}
        onClose={onClosePalette}
        onFocusSession={onFocusSession}
        onLaunchConnection={onLaunchConnection}
        onSelectFolder={onSelectFolder}
        onSelectTag={onSelectTag}
        onCopySnippet={(s: Snippet) => {
          void navigator.clipboard.writeText(s.command);
          pushToast("Snippet copié", "success", s.name);
        }}
        onNewConnection={onNewConnection}
        onToggleTheme={onToggleTheme}
        onOpenVaults={onOpenVaults}
        onLockAllVaults={onLockApp}
        onImportV1={onImportV1}
        onOpenNetworkDiag={onOpenNetworkDiag}
        onRefreshProbes={onRefreshProbes}
        onOpenSettings={onOpenSettings}
      />
    </>
  );
}
