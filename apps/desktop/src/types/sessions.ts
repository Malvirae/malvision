export type SessionStatus = "connecting" | "connected" | "disconnected" | "error";

export interface FileEntry {
  name: string;
  path: string;
  is_dir: boolean;
  is_symlink: boolean;
  size: number;
  modified_at: string | null;
  permissions: string | null;
}

export type FileTransferProtocol = "sftp" | "ftps" | "ftp";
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
  pending_host_key: import("./models").HostKeyPromptInfo | null;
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

export interface RdpBounds {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface RdpStatusEvent {
  status: SessionStatus;
  detail: string | null;
  disconnect_code: number | null;
  fullscreen: boolean;
}

export interface RdpSessionSnapshot {
  active: boolean;
  status: SessionStatus;
  last_error: string | null;
  disconnect_code: number | null;
  fullscreen: boolean;
  window_label: string;
}

export interface NativeMstscLaunchResult {
  pid: number;
  host: string;
  port: number;
  credential_injected: boolean;
}

export interface WebBounds {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface WebNavEvent {
  url: string;
  isolated_session: boolean;
  ignore_cert_errors: boolean;
}

export interface WebSessionSnapshot {
  open: boolean;
  window_label: string;
  current_url: string;
  isolated_session: boolean;
  ignore_cert_errors: boolean;
}

export interface DetectedExternalApps {
  anydesk_path: string | null;
  rustdesk_path: string | null;
}

export type ExternalAppKind = "any_desk" | "rust_desk";
export type ExternalPasswordMode =
  | "stdin_pipe"
  | "clipboard_recommended"
  | "cli_opt_in"
  | "none";

export interface ExternalLaunchResult {
  kind: ExternalAppKind;
  pid: number;
  executable_path: string;
  remote_id: string;
  password_mode: ExternalPasswordMode;
  clipboard_clear_secs: number | null;
}

export interface DirectExternalLaunchResult extends ExternalLaunchResult {
  snapshot: import("./models").WorkspaceSnapshot;
}
