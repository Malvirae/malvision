import type {
  CredentialKind,
  Protocol,
  ProtocolConfig,
  VaultKind,
  WolConfig,
} from "./models";

export type SecretPatch =
  | { mode: "keep" }
  | { mode: "clear" }
  | { mode: "set"; value: string };

export interface CreateVaultRequest {
  path: string | null;
  name: string;
  kind: VaultKind;
  password: string;
  admin_password?: string | null;
  remember_on_this_pc: boolean;
  color: string | null;
}

export interface OpenVaultRequest {
  path: string;
  read_only: boolean;
  remember_on_this_pc: boolean;
  color: string | null;
  password?: string | null;
}

export interface UnlockVaultRequest {
  vault_id: string;
  password: string;
  remember_on_this_pc: boolean;
  dismiss_app_lock?: boolean;
  unlock_unprotected_others?: boolean;
}

export interface ChangeVaultSecurityRequest {
  vault_id: string;
  mode: "enable" | "change";
  current_password?: string | null;
  new_password: string;
  admin_password?: string | null;
  remember_on_this_pc?: boolean | null;
}

export interface SetVaultRememberRequest {
  vault_id: string;
  remember: boolean;
}

export interface SetVaultAdminGuardRequest {
  vault_id: string;
  current_password: string;
  current_admin_password?: string | null;
  new_admin_password: string;
}

export interface ImportV1Request {
  v1_db_path: string;
  target_vault_id: string | null;
}

export interface CreateFolderRequest {
  vault_id: string;
  parent_id: string | null;
  name: string;
  icon: string | null;
  color: string | null;
  notes_markdown: string;
  sort_order: number;
}

export interface UpdateFolderRequest {
  id: string;
  parent_id: string | null;
  name: string;
  icon: string | null;
  color: string | null;
  notes_markdown: string;
  sort_order: number;
}

export interface MoveFolderRequest {
  id: string;
  new_parent_id: string | null;
  sort_order: number;
}

export interface DeleteFolderRequest {
  id: string;
  mode: "delete_children" | "promote_children_to_parent";
}

export interface CreateConnectionRequest {
  vault_id: string;
  folder_id: string | null;
  credential_id: string | null;
  name: string;
  protocol: Protocol;
  host: string;
  port: number | null;
  username: string | null;
  inline_secret: string | null;
  protocol_config: ProtocolConfig;
  wol: WolConfig | null;
  tags: string[];
  icon: string | null;
  color: string | null;
  notes_markdown: string;
  is_priority: boolean;
}

export interface UpdateConnectionRequest {
  id: string;
  folder_id: string | null;
  credential_id: string | null;
  name: string;
  protocol: Protocol;
  host: string;
  port: number | null;
  username: string | null;
  secret_patch: SecretPatch;
  protocol_config: ProtocolConfig;
  wol: WolConfig | null;
  tags: string[];
  icon: string | null;
  color: string | null;
  notes_markdown: string;
  is_priority: boolean;
}

export interface PersonalOverrideRequest {
  target_kind: "connection" | "folder";
  target_id: string;
  is_favorite: boolean;
  is_pinned: boolean;
  override_credential_id: string | null;
  personal_notes_markdown: string | null;
  custom_color: string | null;
}

export interface CreateCredentialRequest {
  vault_id: string;
  name: string;
  kind: CredentialKind;
  username: string;
  domain: string | null;
  secret: string | null;
  description: string;
}

export interface UpdateCredentialRequest {
  id: string;
  name: string;
  kind: CredentialKind;
  username: string;
  domain: string | null;
  secret_patch: SecretPatch;
  description: string;
}

export interface UpsertTagRequest {
  id: string | null;
  vault_id: string;
  name: string;
  color: string;
}

export interface CreateSnippetRequest {
  vault_id: string;
  name: string;
  description: string;
  command: string;
  protocol_filter: Protocol | null;
  tags: string[];
}

export interface UpdateSnippetRequest {
  id: string;
  name: string;
  description: string;
  command: string;
  protocol_filter: Protocol | null;
  tags: string[];
}

export type ClipboardTargetRequest =
  | { kind: "connection_secret"; connection_id: string }
  | { kind: "credential_secret"; credential_id: string };
