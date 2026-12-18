export type InstallerMode = "install" | "update" | "uninstall";

export interface InstallerContext {
  mode: InstallerMode;
  version: string;
  is_upgrade: boolean;
  existing_version: string | null;
  default_install_dir: string;
  user_data_dir: string;
  start_with_windows: boolean;
  auto_start_update: boolean;
}

export interface InstallOptions {
  install_dir: string;
  create_desktop_shortcut: boolean;
  create_start_menu_shortcut: boolean;
  start_with_windows: boolean;
}

export interface ProgressEvent {
  percent: number;
  step_label: string;
  step_index: number;
}
