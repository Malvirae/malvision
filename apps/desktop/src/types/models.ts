export type VaultKind = "personal" | "shared";
export type VaultProtection = "none" | "master_password";
export type VaultRuntimeStatus = "unlocked" | "locked" | "missing_file" | "error";

export type UiThemeMode = "dark" | "light";
export type DashboardLayout = "list" | "cards";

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

export type FolderSortMode =
  | "name_asc"
  | "name_desc"
  | "protocol_asc"
  | "last_connected_desc";

export interface Folder {
  id: string;
  vault_id: string;
  parent_id: string | null;
  name: string;
  icon: string | null;
  color: string | null;
  notes_markdown: string;
  sort_order: number;
  sort_mode?: FolderSortMode | null;
  created_at: string;
  updated_at: string;
}

export interface SortFolderResult {
  folders_updated: number;
  connections_affected: number;
  mode: FolderSortMode;
  snapshot: WorkspaceSnapshot;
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
  dashboard_layout: DashboardLayout;
  sidebar_width: number;
  close_to_tray: boolean;
  lock_on_tray_minimize: boolean;
  start_minimized: boolean;
  clipboard_clear_secs: number;
  lock_on_windows_lock: boolean;
  idle_lock_minutes: number;
  confirm_exit_active_sessions: boolean;
  anydesk_path: string | null;
  rustdesk_path: string | null;
  allow_rustdesk_cli_password: boolean;
  rdp_default_keyboard_hook: "local" | "remote" | "fullscreen_only";
  enable_status_probes: boolean;
  status_probe_interval_secs: number;
  status_probe_timeout_ms: number;
  auto_check_updates: boolean;
  last_seen_version: string | null;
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
  lock_on_pc_lock: boolean;
  is_read_only: boolean;
  color: string | null;
  is_personal: boolean;
  has_password: boolean;
  remembered_on_pc: boolean;
  has_admin_guard: boolean;
}

export interface BootstrapState {
  onboarding_completed: boolean;
  is_app_locked: boolean;
  personal_vault_id: string | null;
  vaults: VaultSummary[];
  ui_settings: UiSettings;
  data_dir: string;
  is_portable: boolean;
}

export interface AppInfoDto {
  version: string;
  is_portable: boolean;
  data_dir: string;
  vault_count: number;
  connection_count: number;
  rust_target: string;
  updater_configured: boolean;
  releases_url: string;
  release_notes: string;
}

export interface UpdateCheckResultDto {
  status: string;
  current_version: string;
  latest_version: string | null;
  pub_date: string | null;
  message: string;
  release_notes: string | null;
  html_url: string;
  download_url: string | null;
  asset_name: string | null;
  asset_size: number | null;
  is_portable_asset: boolean;
}

export interface UpdaterProgressEvent {
  downloaded_bytes: number;
  total_bytes: number;
  percent: number;
  stage: "downloading" | "verifying" | "installing" | "relaunching" | string;
}

export interface MergedFolder {
  folder: Folder;
  source_vault_id: string;
  vault_name: string;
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
  vault_name: string;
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
  backup_path: string;
  target_vault_id: string;
}

export interface JsonExportReport {
  folders_exported: number;
  connections_exported: number;
  path: string;
}

export interface JsonImportReport {
  folders_imported: number;
  connections_imported: number;
  tags_created: number;
  snapshot: WorkspaceSnapshot;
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

export * from "./sessions";
export * from "./net";
