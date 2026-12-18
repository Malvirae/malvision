import { useCallback, useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import type { ContextMenuState } from "../components/tree/ContextMenu";
import { extractDiagTarget } from "../lib/netApi";
import type {
  MergedConnection,
  MergedFolder,
  NetworkDiagTarget,
  VaultSummary,
} from "../types/models";

export interface ConnectionModalState {
  open: boolean;
  editing: MergedConnection | null;
  folderId: string | null;
  vaultId: string | null;
}

export interface FolderModalState {
  open: boolean;
  editing: MergedFolder | null;
  parentId: string | null;
  vaultId: string | null;
}

export function useAppOverlayState(selectedFolderId: string | null) {
  const [contextMenu, setContextMenu] = useState<ContextMenuState>(null);
  const [paletteOpen, setPaletteOpen] = useState(false);
  const [vaultsOpen, setVaultsOpen] = useState(false);
  const [credentialsOpen, setCredentialsOpen] = useState(false);
  const [snippetsOpen, setSnippetsOpen] = useState(false);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [unlockTarget, setUnlockTarget] = useState<VaultSummary | null>(null);
  const [diagTarget, setDiagTarget] = useState<NetworkDiagTarget | null>(null);
  const [exitPromptCount, setExitPromptCount] = useState<number | null>(null);

  const [connModalState, setConnModalState] = useState<ConnectionModalState>({
    open: false,
    editing: null,
    folderId: null,
    vaultId: null,
  });

  const [folderModalState, setFolderModalState] = useState<FolderModalState>({
    open: false,
    editing: null,
    parentId: null,
    vaultId: null,
  });

  useEffect(() => {
    const unlistenExit = listen<number>("app:confirm-exit", (ev) => {
      setExitPromptCount(ev.payload);
    });
    return () => {
      void unlistenExit.then((fn) => fn());
    };
  }, []);

  const isAnyModalOpen =
    paletteOpen ||
    vaultsOpen ||
    credentialsOpen ||
    snippetsOpen ||
    settingsOpen ||
    Boolean(contextMenu) ||
    Boolean(unlockTarget) ||
    Boolean(diagTarget) ||
    connModalState.open ||
    folderModalState.open ||
    exitPromptCount !== null;

  const openNewConnection = useCallback(
    (folderId: string | null = selectedFolderId, vaultId: string | null = null) =>
      setConnModalState({ open: true, editing: null, folderId, vaultId }),
    [selectedFolderId],
  );

  const openEditConnection = useCallback(
    (item: MergedConnection) =>
      setConnModalState({
        open: true,
        editing: item,
        folderId: item.connection.folder_id,
        vaultId: item.source_vault_id,
      }),
    [],
  );

  const openNewFolder = useCallback(
    (parentId: string | null = selectedFolderId, vaultId: string | null = null) =>
      setFolderModalState({ open: true, editing: null, parentId, vaultId }),
    [selectedFolderId],
  );

  const openEditFolder = useCallback(
    (item: MergedFolder) =>
      setFolderModalState({
        open: true,
        editing: item,
        parentId: item.folder.parent_id,
        vaultId: item.source_vault_id,
      }),
    [],
  );

  const closeOverlaysOnEscape = useCallback(() => {
    setContextMenu(null);
    setPaletteOpen(false);
  }, []);

  const openNetworkDiag = useCallback(
    (item?: MergedConnection | null) => {
      if (item) {
        setDiagTarget(extractDiagTarget(item));
      } else {
        setDiagTarget({ host: "1.1.1.1", port: 443 });
      }
    },
    [],
  );

  return {
    contextMenu,
    setContextMenu,
    paletteOpen,
    setPaletteOpen,
    vaultsOpen,
    setVaultsOpen,
    credentialsOpen,
    setCredentialsOpen,
    snippetsOpen,
    setSnippetsOpen,
    settingsOpen,
    setSettingsOpen,
    unlockTarget,
    setUnlockTarget,
    diagTarget,
    setDiagTarget,
    openNetworkDiag,
    exitPromptCount,
    setExitPromptCount,
    connModalState,
    setConnModalState,
    folderModalState,
    setFolderModalState,
    isAnyModalOpen,
    openNewConnection,
    openEditConnection,
    openNewFolder,
    openEditFolder,
    closeOverlaysOnEscape,
  };
}
