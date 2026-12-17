export type VaultKind = "personal" | "shared";
export type VaultProtection = "none" | "master_password";
export type VaultRuntimeStatus = "unlocked" | "locked" | "missing_file" | "error";

export type UiThemeMode = "dark" | "light" | "system";
export type UiDensity = "comfortable" | "compact";

export type Protocol =
  | "rdp"
  | "ssh"
  | "sftp"
  | "ftps"
  | "ftp"
  | "web"
  | "anydesk"
  | "rustdesk";

export type KeyboardHookMode = "on_local" | "on_remote" | "in_full_screen_only";
export type PortForwardKind = "local" | "remote" | "dynamic";
export type CredentialKind = "password" | "ssh_key" | "token";

export interface RdpConfig {
  domain: string | null;
  dynamic_resolution: boolean;
  custom_resolution: [number, number] | null;
  redirect_clipboard: boolean;
  redirect_drives: boolean;
  redirect_audio: boolean;
  redirect_printers: boolean;
  multi_monitor: boolean;
  gateway_host: string | null;
  keyboard_hook_mode: KeyboardHookMode;
}

export interface PortForward {
  kind: PortForwardKind;
  bind_address: string;
  bind_port: number;
  target_host: string | null;
  target_port: number | null;
}

export interface SshConfig {
  private_key_credential_id: string | null;
  private_key_path: string | null;
  jump_host: string | null;
  port_forwards: PortForward[];
  startup_command: string | null;
}

export interface FileTransferConfig {
  initial_remote_path: string | null;
  passive_mode: boolean;
  accept_invalid_certs: boolean;
  timeout_secs: number;
}

export interface WebConfig {
  url: string;
  ignore_cert_errors: boolean;
  isolated_session: boolean;
  custom_user_agent: string | null;
}

export interface ExternalAppConfig {
  remote_id: string;
  custom_args: string | null;
}

export type ProtocolConfig =
  | ({ type: "rdp" } & RdpConfig)
  | ({ type: "ssh" } & SshConfig)
  | ({ type: "file_transfer" } & FileTransferConfig)
  | ({ type: "web" } & WebConfig)
  | ({ type: "external_app" } & ExternalAppConfig);

export interface WolConfig {
  host: string;
  mac: string;
  port: number;
}

export interface Folder {
  id: string;
  vault_id: string;
  parent_id: string | null;
  name: string;
  icon: string | null;
  color: string | null;
  notes_markdown: string;
  sort_order: number;
  created_at: string;
  updated_at: string;
}

export interface Connection {
  id: string;
  vault_id: string;
  folder_id: string | null;
  credential_id: string | null;
  name: string;
  protocol: Protocol;
  host: string;
  port: number | null;
  username: string | null;
  protocol_config: ProtocolConfig;
  wol: WolConfig | null;
  tags: string[];
  icon: string | null;
  color: string | null;
  notes_markdown: string;
  is_priority: boolean;
  created_at: string;
  updated_at: string;
}

export interface Credential {
  id: string;
  vault_id: string;
  name: string;
  kind: CredentialKind;
  username: string;
  domain: string | null;
  has_secret: boolean;
  description: string;
  created_at: string;
  updated_at: string;
}

export interface Tag {
  id: string;
  vault_id: string;
  name: string;
  color: string;
}

export interface Snippet {
  id: string;
  vault_id: string;
  name: string;
  description: string;
  command: string;
  protocol_filter: Protocol | null;
  tags: string[];
  created_at: string;
  updated_at: string;
}

export interface UiSettings {
  theme_mode: UiThemeMode;
  density: UiDensity;
  sidebar_width: number;
  close_to_tray: boolean;
  lock_on_tray_minimize: boolean;
  start_minimized: boolean;
  clipboard_clear_secs: number;
  confirm_exit_active_sessions: boolean;
}

export interface VaultSummary {
  id: string;
  name: string;
  path: string;
  kind: VaultKind;
  protection: VaultProtection;
  status: VaultRuntimeStatus;
  status_error: string | null;
  remember_on_this_pc: boolean;
  is_read_only: boolean;
  color: string | null;
  is_personal: boolean;
}

export interface BootstrapState {
  onboarding_completed: boolean;
  personal_vault_id: string;
  vaults: VaultSummary[];
  ui_settings: UiSettings;
  data_dir: string;
}

export interface MergedFolder {
  folder: Folder;
  source_vault_id: string;
  source_vault_kind: VaultKind;
  is_personal_in_shared: boolean;
  is_orphaned_parent: boolean;
  is_favorite: boolean;
  is_pinned: boolean;
  personal_notes_markdown: string | null;
  custom_color: string | null;
}

export interface MergedConnection {
  connection: Connection;
  source_vault_id: string;
  source_vault_kind: VaultKind;
  is_personal_in_shared: boolean;
  is_orphaned_parent: boolean;
  is_favorite: boolean;
  is_pinned: boolean;
  override_credential_id: string | null;
  personal_notes_markdown: string | null;
  custom_color: string | null;
  last_connected_at: string | null;
  tag_names: string[];
  credential_name: string | null;
  has_inline_secret: boolean;
}

export interface RecentEntry {
  connection_id: string;
  connected_at: string;
}

export interface WorkspaceSnapshot {
  vaults: VaultSummary[];
  folders: MergedFolder[];
  connections: MergedConnection[];
  credentials: Credential[];
  tags: Tag[];
  snippets: Snippet[];
  recent_connections: RecentEntry[];
}

export interface V1ImportReport {
  folders_imported: number;
  credentials_imported: number;
  connections_imported: number;
  personal_overrides_created: number;
  passwords_migrated: number;
  passwords_skipped: string[];
}

export type SessionStatus = "connecting" | "connected" | "disconnected" | "error";

export interface SessionTab {
  session_id: string;
  connection_id: string;
  vault_id: string;
  title: string;
  protocol: Protocol;
  host: string;
  port: number | null;
  username: string | null;
  status: SessionStatus;
  status_detail: string | null;
  window_label: string;
  opened_at: string;
}

export interface OpenSessionResult {
  session: SessionTab;
  snapshot: WorkspaceSnapshot;
}

export interface ViewportBounds {
  x: number;
  y: number;
  width: number;
  height: number;
  visible: boolean;
}

export type HostKeyPromptKind = "unknown" | "mismatch";

export interface HostKeyPromptInfo {
  kind: HostKeyPromptKind;
  host: string;
  port: number;
  algorithm: string;
  fingerprint_sha256: string;
  expected_fingerprint: string | null;
  key_base64: string;
}

export interface TunnelStatusInfo {
  id: string;
  spec: string;
  kind: PortForwardKind;
  active: boolean;
  error: string | null;
  bound_port: number | null;
}

export interface SshStatusEvent {
  status: SessionStatus;
  detail: string | null;
  needs_passphrase: boolean;
}

export interface SshSessionSnapshot {
  connected: boolean;
  status: SessionStatus;
  last_error: string | null;
  needs_passphrase: boolean;
  output_base64: string;
  tunnels: TunnelStatusInfo[];
  pending_host_key: HostKeyPromptInfo | null;
}

export type FileTransferProtocol = "sftp" | "ftps" | "ftp";

export interface FileEntry {
  name: string;
  path: string;
  is_dir: boolean;
  is_symlink: boolean;
  size: number;
  modified_at: string | null;
  permissions: string | null;
}

export type TransferDirection = "upload" | "download";

export type TransferStatus =
  | "queued"
  | "running"
  | "completed"
  | "cancelled"
  | "failed";

export interface TransferProgressEvent {
  transfer_id: string;
  file_name: string;
  direction: TransferDirection;
  transferred_bytes: number;
  total_bytes: number | null;
  bytes_per_sec: number;
  status: TransferStatus;
  error: string | null;
}

export type FileLogLevel = "info" | "warn" | "error";

export interface FileLogEntry {
  timestamp: string;
  level: FileLogLevel;
  message: string;
}

export interface FileConnectResult {
  initial_remote_path: string;
  initial_local_path: string;
  is_encrypted: boolean;
  protocol: FileTransferProtocol;
}

export interface FileStatusEvent {
  status: SessionStatus;
  detail: string | null;
  needs_passphrase: boolean;
  needs_password: boolean;
}

export interface FileSessionSnapshot {
  connected: boolean;
  status: SessionStatus;
  last_error: string | null;
  needs_passphrase: boolean;
  needs_password: boolean;
  is_encrypted: boolean;
  protocol: FileTransferProtocol;
  initial_remote_path: string;
  initial_local_path: string;
  pending_host_key: HostKeyPromptInfo | null;
  logs: FileLogEntry[];
}

export interface RemoteDownloadEntry {
  path: string;
  is_dir: boolean;
}

export interface ExternalEditUploadedEvent {
  remote_path: string;
  file_name: string;
}
