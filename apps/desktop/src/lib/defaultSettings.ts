import type { UiSettings } from "../types/models";

export const DEFAULT_UI_SETTINGS: UiSettings = {
  theme_mode: "dark",
  dashboard_layout: "list",
  sidebar_width: 296,
  close_to_tray: false,
  lock_on_tray_minimize: false,
  start_minimized: false,
  clipboard_clear_secs: 20,
  lock_on_windows_lock: true,
  idle_lock_minutes: 15,
  confirm_exit_active_sessions: true,
  anydesk_path: null,
  rustdesk_path: null,
  allow_rustdesk_cli_password: false,
  rdp_default_keyboard_hook: "remote",
  enable_status_probes: true,
  status_probe_interval_secs: 60,
  status_probe_timeout_ms: 1800,
  auto_check_updates: true,
  last_seen_version: null,
};
