import { invoke } from "@tauri-apps/api/core";
import { open, save } from "@tauri-apps/plugin-dialog";
import type {
  AppInfoDto,
  BootstrapState,
  DetectedExternalApps,
  DirectExternalLaunchResult,
  FileConnectResult,
  FileEntry,
  FileLogEntry,
  FileSessionSnapshot,
  FolderSortMode,
  JsonExportReport,
  JsonImportReport,
  NativeMstscLaunchResult,
  OpenSessionResult,
  RdpBounds,
  RdpSessionSnapshot,
  RemoteDownloadEntry,
  SessionTab,
  SortFolderResult,
  SshSessionSnapshot,
  TunnelStatusInfo,
  UiSettings,
  UpdateCheckResultDto,
  V1ImportReport,
  VaultSummary,
  WebBounds,
  WebSessionSnapshot,
  WorkspaceSnapshot,
} from "../types/models";
import type {
  ChangeVaultSecurityRequest,
  ClipboardTargetRequest,
  CreateConnectionRequest,
  CreateCredentialRequest,
  CreateFolderRequest,
  CreateSnippetRequest,
  CreateVaultRequest,
  DeleteFolderRequest,
  ImportV1Request,
  MoveFolderRequest,
  OpenVaultRequest,
  PersonalOverrideRequest,
  SetVaultAdminGuardRequest,
  SetVaultRememberRequest,
  UnlockVaultRequest,
  UpdateConnectionRequest,
  UpdateCredentialRequest,
  UpdateFolderRequest,
  UpdateSnippetRequest,
  UpsertTagRequest,
} from "../types/requests";

export const api = {
  getBootstrapState: () => invoke<BootstrapState>("get_bootstrap_state"),
  setOnboardingCompleted: (completed: boolean) =>
    invoke<BootstrapState>("set_onboarding_completed", { completed }),
  getWorkspace: () => invoke<WorkspaceSnapshot>("get_workspace"),
  refreshVaults: () => invoke<WorkspaceSnapshot>("refresh_vaults"),

  createVault: (req: CreateVaultRequest) => invoke<VaultSummary[]>("create_vault", { req }),
  openExistingVault: (req: OpenVaultRequest) =>
    invoke<VaultSummary[]>("open_existing_vault", { req }),
  unlockVault: (req: UnlockVaultRequest) => invoke<WorkspaceSnapshot>("unlock_vault", { req }),
  unlockUnprotectedVaults: () => invoke<WorkspaceSnapshot>("unlock_unprotected_vaults"),
  dismissAppLock: () => invoke<WorkspaceSnapshot>("dismiss_app_lock"),
  lockVault: (vaultId: string) => invoke<WorkspaceSnapshot>("lock_vault", { vaultId }),
  lockAllVaults: () => invoke<WorkspaceSnapshot>("lock_all_vaults"),
  removeVault: (vaultId: string) => invoke<WorkspaceSnapshot>("remove_vault", { vaultId }),
  changeVaultSecurity: (req: ChangeVaultSecurityRequest) =>
    invoke<VaultSummary[]>("change_vault_security", { req }),
  setVaultRememberOnPc: (req: SetVaultRememberRequest) =>
    invoke<VaultSummary[]>("set_vault_remember_on_pc", { req }),
  setVaultLockOnPcLock: (vaultId: string, enabled: boolean) =>
    invoke<VaultSummary[]>("set_vault_lock_on_pc_lock", { vaultId, enabled }),
  setVaultAdminGuard: (req: SetVaultAdminGuardRequest) =>
    invoke<VaultSummary[]>("set_vault_admin_guard", { req }),
  importV1Database: (req: ImportV1Request) =>
    invoke<V1ImportReport>("import_v1_database", { req }),
  restoreVaultBackup: (
    vaultId: string,
    backupPath: string,
    adminPassword: string | null = null,
  ) =>
    invoke<WorkspaceSnapshot>("restore_vault_backup", {
      vaultId,
      backupPath,
      adminPassword,
    }),
  openBackupFolder: (backupPath: string) =>
    invoke<void>("open_backup_folder", { backupPath }),

  createFolder: (req: CreateFolderRequest) =>
    invoke<WorkspaceSnapshot>("create_folder", { req }),
  updateFolder: (req: UpdateFolderRequest) =>
    invoke<WorkspaceSnapshot>("update_folder", { req }),
  moveFolder: (req: MoveFolderRequest) => invoke<WorkspaceSnapshot>("move_folder", { req }),
  deleteFolder: (req: DeleteFolderRequest) =>
    invoke<WorkspaceSnapshot>("delete_folder", { req }),
  sortFolderRecursive: (
    vaultId: string,
    folderId: string,
    mode: FolderSortMode,
    adminPassword: string | null = null,
  ) =>
    invoke<SortFolderResult>("sort_folder_recursive", {
      vaultId,
      folderId,
      mode,
      adminPassword,
    }),

  createConnection: (req: CreateConnectionRequest) =>
    invoke<WorkspaceSnapshot>("create_connection", { req }),
  updateConnection: (req: UpdateConnectionRequest) =>
    invoke<WorkspaceSnapshot>("update_connection", { req }),
  moveConnection: (id: string, folderId: string | null) =>
    invoke<WorkspaceSnapshot>("move_connection", { req: { id, folder_id: folderId } }),
  duplicateConnection: (id: string, newName: string | null = null) =>
    invoke<WorkspaceSnapshot>("duplicate_connection", { req: { id, new_name: newName } }),
  moveConnectionToVault: (
    id: string,
    targetVaultId: string,
    targetFolderId: string | null = null,
  ) =>
    invoke<WorkspaceSnapshot>("move_connection_to_vault", {
      req: { id, target_vault_id: targetVaultId, target_folder_id: targetFolderId },
    }),
  duplicateConnectionToVault: (
    id: string,
    targetVaultId: string,
    targetFolderId: string | null = null,
  ) =>
    invoke<WorkspaceSnapshot>("duplicate_connection_to_vault", {
      req: { id, target_vault_id: targetVaultId, target_folder_id: targetFolderId },
    }),
  deleteConnection: (id: string) => invoke<WorkspaceSnapshot>("delete_connection", { id }),
  upsertPersonalOverride: (req: PersonalOverrideRequest) =>
    invoke<WorkspaceSnapshot>("upsert_personal_override", { req }),
  recordConnectionLaunch: (id: string) =>
    invoke<WorkspaceSnapshot>("record_connection_launch", { id }),

  createCredential: (req: CreateCredentialRequest) =>
    invoke<WorkspaceSnapshot>("create_credential", { req }),
  updateCredential: (req: UpdateCredentialRequest) =>
    invoke<WorkspaceSnapshot>("update_credential", { req }),
  deleteCredential: (id: string) => invoke<WorkspaceSnapshot>("delete_credential", { id }),

  upsertTag: (req: UpsertTagRequest) => invoke<WorkspaceSnapshot>("upsert_tag", { req }),
  deleteTag: (id: string) => invoke<WorkspaceSnapshot>("delete_tag", { id }),

  createSnippet: (req: CreateSnippetRequest) =>
    invoke<WorkspaceSnapshot>("create_snippet", { req }),
  updateSnippet: (req: UpdateSnippetRequest) =>
    invoke<WorkspaceSnapshot>("update_snippet", { req }),
  deleteSnippet: (id: string) => invoke<WorkspaceSnapshot>("delete_snippet", { id }),

  copySecretToClipboard: (req: ClipboardTargetRequest) =>
    invoke<{ clear_after_secs: number }>("copy_secret_to_clipboard", { req }),

  getUiSettings: () => invoke<UiSettings>("get_ui_settings"),
  updateUiSettings: (settings: UiSettings) =>
    invoke<UiSettings>("update_ui_settings", { settings }),

  openSession: (connectionId: string) =>
    invoke<OpenSessionResult>("open_session", { connectionId }),
  listSessions: () => invoke<SessionTab[]>("list_sessions"),
  closeSession: (sessionId: string) =>
    invoke<SessionTab[]>("close_session", { sessionId }),
  duplicateSession: (sessionId: string) =>
    invoke<OpenSessionResult>("duplicate_session", { sessionId }),
  reconnectSession: (sessionId: string) =>
    invoke<SessionTab>("reconnect_session", { sessionId }),
  detachSessionToWindow: (sessionId: string) =>
    invoke<SessionTab>("detach_session_to_window", { sessionId }),
  reattachSessionToMain: (sessionId: string) =>
    invoke<SessionTab>("reattach_session_to_main", { sessionId }),
  confirmQuitApp: () => invoke<void>("confirm_quit_app"),

  sshConnect: (
    sessionId: string,
    cols: number,
    rows: number,
    passphraseOverride: string | null = null,
  ) =>
    invoke<SshSessionSnapshot>("ssh_connect", {
      sessionId,
      cols,
      rows,
      passphraseOverride,
    }),
  sshSendInput: (sessionId: string, dataBase64: string) =>
    invoke<void>("ssh_send_input", { sessionId, dataBase64 }),
  sshResize: (sessionId: string, cols: number, rows: number) =>
    invoke<void>("ssh_resize", { sessionId, cols, rows }),
  sshRespondHostKey: (sessionId: string, accept: boolean, remember: boolean) =>
    invoke<void>("ssh_respond_host_key", { sessionId, accept, remember }),
  sshDisconnect: (sessionId: string) =>
    invoke<void>("ssh_disconnect", { sessionId }),
  sshGetTunnels: (sessionId: string) =>
    invoke<TunnelStatusInfo[]>("ssh_get_tunnels", { sessionId }),

  filesConnect: (
    sessionId: string,
    passphraseOverride: string | null = null,
    passwordOverride: string | null = null,
  ) =>
    invoke<FileConnectResult>("files_connect", {
      sessionId,
      passphraseOverride,
      passwordOverride,
    }),
  filesGetSnapshot: (sessionId: string) =>
    invoke<FileSessionSnapshot | null>("files_get_snapshot", { sessionId }),
  filesRespondHostKey: (sessionId: string, accept: boolean, remember: boolean) =>
    invoke<boolean>("files_respond_host_key", { sessionId, accept, remember }),
  filesDisconnect: (sessionId: string) =>
    invoke<void>("files_disconnect", { sessionId }),
  filesGetLogs: (sessionId: string) =>
    invoke<FileLogEntry[]>("files_get_logs", { sessionId }),
  filesListLocalDrives: () => invoke<string[]>("files_list_local_drives"),
  filesListLocal: (path: string) => invoke<FileEntry[]>("files_list_local", { path }),
  filesLocalMkdir: (parent: string, name: string) =>
    invoke<void>("files_local_mkdir", { parent, name }),
  filesLocalRename: (from: string, newName: string) =>
    invoke<void>("files_local_rename", { from, newName }),
  filesLocalDelete: (paths: string[]) => invoke<void>("files_local_delete", { paths }),
  filesListRemote: (sessionId: string, path: string) =>
    invoke<FileEntry[]>("files_list_remote", { sessionId, path }),
  filesRemoteMkdir: (sessionId: string, path: string) =>
    invoke<void>("files_remote_mkdir", { sessionId, path }),
  filesRemoteRename: (sessionId: string, from: string, to: string) =>
    invoke<void>("files_remote_rename", { sessionId, from, to }),
  filesRemoteDelete: (sessionId: string, path: string, isDir: boolean) =>
    invoke<void>("files_remote_delete", { sessionId, path, isDir }),
  filesUpload: (sessionId: string, localPaths: string[], remoteDir: string) =>
    invoke<void>("files_upload", { sessionId, localPaths, remoteDir }),
  filesDownload: (
    sessionId: string,
    remoteEntries: RemoteDownloadEntry[],
    localDir: string,
  ) => invoke<void>("files_download", { sessionId, remoteEntries, localDir }),
  filesCancelTransfer: (sessionId: string, transferId: string) =>
    invoke<boolean>("files_cancel_transfer", { sessionId, transferId }),
  filesReadRemoteText: (sessionId: string, remotePath: string) =>
    invoke<string>("files_read_remote_text", { sessionId, remotePath }),
  filesWriteRemoteText: (sessionId: string, remotePath: string, content: string) =>
    invoke<void>("files_write_remote_text", { sessionId, remotePath, content }),
  filesOpenExternalEditor: (sessionId: string, remotePath: string) =>
    invoke<string>("files_open_external_editor", { sessionId, remotePath }),

  rdpConnect: (
    sessionId: string,
    windowLabel: string,
    bounds: RdpBounds,
  ) =>
    invoke<RdpSessionSnapshot>("rdp_connect", {
      sessionId,
      windowLabel,
      bounds,
    }),
  rdpLaunchNativeMstsc: (sessionId: string) =>
    invoke<NativeMstscLaunchResult>("rdp_launch_native_mstsc", { sessionId }),
  rdpSyncBounds: (
    sessionId: string,
    windowLabel: string,
    bounds: RdpBounds,
    visible: boolean,
  ) => invoke<void>("rdp_sync_bounds", { sessionId, windowLabel, bounds, visible }),
  rdpSendAction: (
    sessionId: string,
    action: "ctrl_alt_del" | "ctrl_alt_end" | "fullscreen" | "focus",
  ) => invoke<void>("rdp_send_action", { sessionId, action }),
  rdpDisconnect: (sessionId: string) =>
    invoke<void>("rdp_disconnect", { sessionId }),
  rdpGetSnapshot: (sessionId: string) =>
    invoke<RdpSessionSnapshot | null>("rdp_get_snapshot", { sessionId }),
  rdpSetVisibleSessions: (windowLabel: string, visibleSessionIds: string[]) =>
    invoke<void>("rdp_set_visible_sessions", { windowLabel, visibleSessionIds }),
  focusMainWebview: (windowLabel: string = "main") =>
    invoke<void>("focus_main_webview", { windowLabel }),

  webOpen: (
    sessionId: string,
    windowLabel: string,
    bounds: WebBounds,
    visible: boolean,
  ) => invoke<WebSessionSnapshot>("web_open", { sessionId, windowLabel, bounds, visible }),
  webSyncBounds: (
    sessionId: string,
    windowLabel: string,
    bounds: WebBounds,
    visible: boolean,
  ) => invoke<void>("web_sync_bounds", { sessionId, windowLabel, bounds, visible }),
  webNavigate: (sessionId: string, url: string) =>
    invoke<string>("web_navigate", { sessionId, url }),
  webAction: (
    sessionId: string,
    action: "back" | "forward" | "reload" | "open_external",
  ) => invoke<void>("web_action", { sessionId, action }),
  webClose: (sessionId: string) => invoke<void>("web_close", { sessionId }),
  webGetSnapshot: (sessionId: string) =>
    invoke<WebSessionSnapshot | null>("web_get_snapshot", { sessionId }),
  webSetVisibleSessions: (windowLabel: string, visibleSessionIds: string[]) =>
    invoke<void>("web_set_visible_sessions", { windowLabel, visibleSessionIds }),

  detectExternalApps: () => invoke<DetectedExternalApps>("detect_external_apps"),
  externalLaunchConnection: (connectionId: string) =>
    invoke<DirectExternalLaunchResult>("external_launch_connection", { connectionId }),

  appGetInfo: () => invoke<AppInfoDto>("app_get_info"),
  appOpenDataDir: () => invoke<void>("app_open_data_dir"),
  appOpenExternalUrl: (url: string) => invoke<void>("app_open_external_url", { url }),
  appCheckUpdates: () => invoke<UpdateCheckResultDto>("app_check_updates"),
  appDownloadAndInstallUpdate: () => invoke<void>("app_download_and_install_update"),
  appExportDiagnostics: () => invoke<string>("app_export_diagnostics"),

  exportVaultBackup: (vaultId: string, destinationPath: string) =>
    invoke<string>("export_vault_backup", { vaultId, destinationPath }),
  exportConnectionsJson: (vaultId: string | null, destinationPath: string) =>
    invoke<JsonExportReport>("export_connections_json", { vaultId, destinationPath }),
  importConnectionsJson: (sourcePath: string, targetVaultId: string | null) =>
    invoke<JsonImportReport>("import_connections_json", { sourcePath, targetVaultId }),
};

export async function pickVaultToOpen(): Promise<string | null> {
  const res = await open({
    title: "Ouvrir un coffre Malvision",
    multiple: false,
    filters: [{ name: "Coffre Malvision", extensions: ["mvault"] }],
  });
  return typeof res === "string" ? res : null;
}

export async function pickVaultSavePath(defaultName = "equipe.mvault"): Promise<string | null> {
  const res = await save({
    title: "Emplacement du nouveau coffre",
    defaultPath: defaultName,
    filters: [{ name: "Coffre Malvision", extensions: ["mvault"] }],
  });
  return res ?? null;
}

export async function pickV1DbFile(): Promise<string | null> {
  const res = await open({
    title: "Sélectionner une base Malvision v1",
    multiple: false,
    filters: [{ name: "Base SQLite Malvision v1", extensions: ["db", "sqlite"] }],
  });
  return typeof res === "string" ? res : null;
}

export async function pickPrivateKeyFile(): Promise<string | null> {
  const res = await open({
    title: "Sélectionner une clé privée SSH",
    multiple: false,
  });
  return typeof res === "string" ? res : null;
}

export async function pickExecutableFile(title: string): Promise<string | null> {
  const res = await open({
    title,
    multiple: false,
    filters: [{ name: "Exécutable Windows", extensions: ["exe"] }],
  });
  return typeof res === "string" ? res : null;
}

export async function pickBackupSavePath(defaultName = "malvision-backup.mvault"): Promise<string | null> {
  const res = await save({
    title: "Exporter une sauvegarde de coffre",
    defaultPath: defaultName,
    filters: [{ name: "Coffre Malvision", extensions: ["mvault"] }],
  });
  return res ?? null;
}

export async function pickJsonSavePath(defaultName = "malvision-connexions.json"): Promise<string | null> {
  const res = await save({
    title: "Exporter le catalogue JSON (sans secrets)",
    defaultPath: defaultName,
    filters: [{ name: "Catalogue JSON", extensions: ["json"] }],
  });
  return res ?? null;
}

export async function pickJsonFileToOpen(): Promise<string | null> {
  const res = await open({
    title: "Importer un catalogue JSON Malvision",
    multiple: false,
    filters: [{ name: "Catalogue JSON", extensions: ["json"] }],
  });
  return typeof res === "string" ? res : null;
}
