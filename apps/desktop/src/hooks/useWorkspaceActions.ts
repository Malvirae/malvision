import { useCallback, useState } from "react";
import { api, pickV1DbFile } from "../lib/api";
import type { PendingAdminSort } from "../components/modals/AdminSortModal";
import type { DragPayload } from "../components/tree/TreeNode";
import type { ToastTone } from "./useToasts";
import { FOLDER_SORT_MODE_LABELS } from "../utils/sortNames";
import type {
  FolderSortMode,
  MergedConnection,
  MergedFolder,
  WorkspaceSnapshot,
} from "../types/models";

interface UseWorkspaceActionsArgs {
  workspace: WorkspaceSnapshot;
  selectedConnectionId: string | null;
  selectedFolderId: string | null;
  setSelectedConnectionId: (id: string | null) => void;
  setSelectedFolderId: (id: string | null) => void;
  setExpandedIds: React.Dispatch<React.SetStateAction<Set<string>>>;
  applyWorkspace: (ws: WorkspaceSnapshot) => void;
  reloadAll: () => Promise<void>;
  pushToast: (title: string, tone?: ToastTone, detail?: string) => void;
}

export function useWorkspaceActions({
  workspace,
  selectedConnectionId,
  selectedFolderId,
  setSelectedConnectionId,
  setSelectedFolderId,
  setExpandedIds,
  applyWorkspace,
  reloadAll,
  pushToast,
}: UseWorkspaceActionsArgs) {
  const [pendingAdminSort, setPendingAdminSort] = useState<PendingAdminSort | null>(null);

  const handleLaunchConnection = useCallback(
    async (item: MergedConnection) => {
      setSelectedConnectionId(item.connection.id);
      try {
        const ws = await api.recordConnectionLaunch(item.connection.id);
        applyWorkspace(ws);
        pushToast(
          `Prêt pour « ${item.connection.name} »`,
          "info",
          "Prêt pour l'ouverture de session — moteur d'onglets en Phase 5–8",
        );
      } catch (err) {
        pushToast("Erreur lancement", "error", String(err));
      }
    },
    [applyWorkspace, pushToast, setSelectedConnectionId],
  );

  const handleToggleOverrideFlag = useCallback(
    async (
      kind: "connection" | "folder",
      id: string,
      field: "is_favorite",
      current: boolean,
    ) => {
      const existingConn =
        kind === "connection"
          ? workspace.connections.find((c) => c.connection.id === id)
          : undefined;
      const existingFolder =
        kind === "folder" ? workspace.folders.find((f) => f.folder.id === id) : undefined;
      const item = existingConn ?? existingFolder;
      if (!item) return;

      try {
        const nextVal = !current;
        const ws = await api.upsertPersonalOverride({
          target_kind: kind,
          target_id: id,
          is_favorite: field === "is_favorite" ? nextVal : item.is_favorite,
          is_pinned: false,
          override_credential_id: existingConn?.override_credential_id ?? null,
          personal_notes_markdown: item.personal_notes_markdown,
          custom_color: item.custom_color,
        });
        applyWorkspace(ws);
      } catch (err) {
        pushToast("Erreur mise à jour perso", "error", String(err));
      }
    },
    [applyWorkspace, pushToast, workspace.connections, workspace.folders],
  );

  const handleCopyHost = useCallback(
    (host: string) => {
      void navigator.clipboard.writeText(host);
      pushToast("Hôte copié", "success", host);
    },
    [pushToast],
  );

  const handleCopyPassword = useCallback(
    async (connId: string) => {
      try {
        const res = await api.copySecretToClipboard({
          kind: "connection_secret",
          connection_id: connId,
        });
        pushToast(
          "Secret copié dans le presse-papiers",
          "success",
          `Effacement automatique dans ${res.clear_after_secs} s.`,
        );
      } catch (err) {
        pushToast("Aucun secret à copier", "warning", String(err));
      }
    },
    [pushToast],
  );

  const handleMoveItem = useCallback(
    async (payload: DragPayload, targetFolderId: string | null) => {
      try {
        const ws =
          payload.kind === "connection"
            ? await api.moveConnection(payload.id, targetFolderId)
            : await api.moveFolder({
                id: payload.id,
                new_parent_id: targetFolderId,
                sort_order: 0,
              });
        applyWorkspace(ws);
        if (targetFolderId) {
          setExpandedIds((prev) => new Set(prev).add(targetFolderId));
        }
      } catch (err) {
        pushToast("Déplacement refusé", "error", String(err));
      }
    },
    [applyWorkspace, pushToast, setExpandedIds],
  );

  const handleDeleteConnection = useCallback(
    async (item: MergedConnection) => {
      try {
        const ws = await api.deleteConnection(item.connection.id);
        if (selectedConnectionId === item.connection.id) setSelectedConnectionId(null);
        applyWorkspace(ws);
        pushToast("Connexion supprimée", "info", item.connection.name);
      } catch (err) {
        pushToast("Erreur suppression", "error", String(err));
      }
    },
    [applyWorkspace, pushToast, selectedConnectionId, setSelectedConnectionId],
  );

  const handleSortFolder = useCallback(
    async (
      item: MergedFolder,
      mode: FolderSortMode,
      adminPassword: string | null = null,
    ): Promise<boolean> => {
      const vault = workspace.vaults.find((v) => v.id === item.source_vault_id);
      if (vault?.kind === "shared" && vault.has_admin_guard && !adminPassword) {
        setPendingAdminSort({ folder: item, mode });
        return false;
      }
      try {
        const res = await api.sortFolderRecursive(
          item.source_vault_id,
          item.folder.id,
          mode,
          adminPassword,
        );
        applyWorkspace(res.snapshot);
        const subCount = Math.max(0, res.folders_updated - 1);
        const detail =
          subCount > 0
            ? `${subCount} sous-dossier${subCount > 1 ? "s" : ""}`
            : "Dossier sans sous-dossier";
        pushToast(
          `Dossier « ${item.folder.name} » trié par ${FOLDER_SORT_MODE_LABELS[mode]}`,
          "success",
          detail,
        );
        return true;
      } catch (err) {
        pushToast("Tri impossible", "error", String(err));
        return false;
      }
    },
    [applyWorkspace, pushToast, workspace.vaults],
  );

  const confirmAdminSort = useCallback(
    async (adminPassword: string) => {
      if (!pendingAdminSort) return;
      const ok = await handleSortFolder(
        pendingAdminSort.folder,
        pendingAdminSort.mode,
        adminPassword,
      );
      if (ok) setPendingAdminSort(null);
    },
    [handleSortFolder, pendingAdminSort],
  );

  const cancelAdminSort = useCallback(() => setPendingAdminSort(null), []);

  const handleDeleteFolder = useCallback(
    async (item: MergedFolder) => {
      try {
        const ws = await api.deleteFolder({
          id: item.folder.id,
          mode: "promote_children_to_parent",
        });
        if (selectedFolderId === item.folder.id) setSelectedFolderId(null);
        applyWorkspace(ws);
        pushToast("Dossier supprimé (contenu conservé)", "info", item.folder.name);
      } catch (err) {
        pushToast("Erreur suppression dossier", "error", String(err));
      }
    },
    [applyWorkspace, pushToast, selectedFolderId, setSelectedFolderId],
  );

  const handleImportV1Action = useCallback(async () => {
    const path = await pickV1DbFile();
    if (!path) return;
    try {
      const r = await api.importV1Database({ v1_db_path: path, target_vault_id: null });
      await reloadAll();
      pushToast(
        "Import v1 terminé",
        "success",
        `${r.connections_imported} connexions, ${r.passwords_migrated} secrets migrés. Sauvegarde créée avant import.`,
      );
    } catch (err) {
      pushToast("Erreur import v1", "error", String(err));
    }
  }, [pushToast, reloadAll]);

  const handleSavePersonalNotes = useCallback(
    async (item: MergedConnection, notes: string) => {
      const ws = await api.upsertPersonalOverride({
        target_kind: "connection",
        target_id: item.connection.id,
        is_favorite: item.is_favorite,
        is_pinned: false,
        override_credential_id: item.override_credential_id,
        personal_notes_markdown: notes,
        custom_color: item.custom_color,
      });
      applyWorkspace(ws);
      pushToast("Notes personnelles enregistrées", "success");
    },
    [applyWorkspace, pushToast],
  );

  const handleSaveSharedNotes = useCallback(
    async (item: MergedConnection, notes: string) => {
      const ws = await api.updateConnection({
        ...item.connection,
        secret_patch: { mode: "keep" },
        notes_markdown: notes,
      });
      applyWorkspace(ws);
      pushToast("Notes enregistrées", "success");
    },
    [applyWorkspace, pushToast],
  );

  const handleMoveConnectionToVault = useCallback(
    async (connId: string, targetVaultId: string, targetFolderId: string | null = null) => {
      try {
        const ws = await api.moveConnectionToVault(connId, targetVaultId, targetFolderId);
        applyWorkspace(ws);
        pushToast("Connexion déplacée vers le coffre cible", "success");
      } catch (err) {
        pushToast("Impossible de déplacer la connexion", "error", String(err));
      }
    },
    [applyWorkspace, pushToast],
  );

  const handleDuplicateConnectionToVault = useCallback(
    async (connId: string, targetVaultId: string, targetFolderId: string | null = null) => {
      try {
        const ws = await api.duplicateConnectionToVault(connId, targetVaultId, targetFolderId);
        applyWorkspace(ws);
        pushToast("Connexion dupliquée vers le coffre cible", "success");
      } catch (err) {
        pushToast("Impossible de dupliquer la connexion", "error", String(err));
      }
    },
    [applyWorkspace, pushToast],
  );

  const handleDuplicateConnection = useCallback(
    async (connId: string) => {
      try {
        const ws = await api.duplicateConnection(connId);
        applyWorkspace(ws);
        pushToast("Connexion dupliquée", "success");
      } catch (err) {
        pushToast("Erreur duplication", "error", String(err));
      }
    },
    [applyWorkspace, pushToast],
  );

  const handleRefreshSync = useCallback(async () => {
    try {
      const ws = await api.refreshVaults();
      applyWorkspace(ws);
      pushToast("Synchronisation effectuée", "success");
    } catch (err) {
      pushToast("Erreur sync", "error", String(err));
    }
  }, [applyWorkspace, pushToast]);

  const handleCreateSshSnippet = useCallback(
    async (vaultId: string, name: string, command: string) => {
      const ws = await api.createSnippet({
        vault_id: vaultId,
        name,
        description: "",
        command,
        protocol_filter: "ssh",
        tags: [],
      });
      applyWorkspace(ws);
      pushToast("Snippet SSH créé", "success", name);
    },
    [applyWorkspace, pushToast],
  );

  return {
    handleLaunchConnection,
    handleToggleOverrideFlag,
    handleCopyHost,
    handleCopyPassword,
    handleMoveItem,
    handleDeleteConnection,
    handleSortFolder,
    pendingAdminSort,
    confirmAdminSort,
    cancelAdminSort,
    handleDeleteFolder,
    handleImportV1Action,
    handleSavePersonalNotes,
    handleSaveSharedNotes,
    handleMoveConnectionToVault,
    handleDuplicateConnectionToVault,
    handleDuplicateConnection,
    handleRefreshSync,
    handleCreateSshSnippet,
  };
}
