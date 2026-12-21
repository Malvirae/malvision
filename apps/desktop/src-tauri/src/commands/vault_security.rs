use std::fmt;

use malvision_core::VaultId;
use malvision_crypto::{KdfParams, MIN_VAULT_PASSWORD_LEN, SecretString, WindowsDpapiSealer};
use malvision_vault::VaultSecurityChange;
use serde::Deserialize;
use tauri::State;

use crate::dto::{VaultSummaryDto, build_vault_summaries};
use crate::state::AppState;

const ERR_REMOVE_FORBIDDEN: &str =
    "Impossible de supprimer le mot de passe d'un coffre protégé (minimum 8 caractères requis).";

#[derive(Deserialize)]
pub struct ChangeVaultSecurityRequest {
    pub vault_id: VaultId,
    pub mode: String,
    #[serde(default)]
    pub current_password: Option<String>,
    #[serde(default)]
    pub new_password: Option<String>,
    #[serde(default)]
    pub admin_password: Option<String>,
    #[serde(default)]
    pub remember_on_this_pc: Option<bool>,
}

impl fmt::Debug for ChangeVaultSecurityRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ChangeVaultSecurityRequest")
            .field("vault_id", &self.vault_id)
            .field("mode", &self.mode)
            .field(
                "current_password",
                &self.current_password.as_ref().map(|_| "[REDACTED]"),
            )
            .field(
                "new_password",
                &self.new_password.as_ref().map(|_| "[REDACTED]"),
            )
            .field(
                "admin_password",
                &self.admin_password.as_ref().map(|_| "[REDACTED]"),
            )
            .field("remember_on_this_pc", &self.remember_on_this_pc)
            .finish()
    }
}

#[derive(Debug, Deserialize)]
pub struct SetVaultRememberRequest {
    pub vault_id: VaultId,
    pub remember: bool,
}

#[derive(Deserialize)]
pub struct SetVaultAdminGuardRequest {
    pub vault_id: VaultId,
    pub current_password: String,
    #[serde(default)]
    pub current_admin_password: Option<String>,
    pub new_admin_password: String,
}

impl fmt::Debug for SetVaultAdminGuardRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SetVaultAdminGuardRequest")
            .field("vault_id", &self.vault_id)
            .field("current_password", &"[REDACTED]")
            .field(
                "current_admin_password",
                &self.current_admin_password.as_ref().map(|_| "[REDACTED]"),
            )
            .field("new_admin_password", &"[REDACTED]")
            .finish()
    }
}

fn validate_security_change_request(
    req: &ChangeVaultSecurityRequest,
) -> Result<VaultSecurityChange, String> {
    match req.mode.as_str() {
        "remove" => Err(ERR_REMOVE_FORBIDDEN.to_string()),
        "enable" => {
            let pw = req
                .new_password
                .as_deref()
                .filter(|s| s.chars().count() >= MIN_VAULT_PASSWORD_LEN)
                .ok_or_else(|| {
                    "Le mot de passe maître doit contenir au moins 8 caractères.".to_string()
                })?;
            Ok(VaultSecurityChange::Enable {
                new_password: SecretString::new(pw.to_string()),
            })
        }
        "change" => {
            let current = req
                .current_password
                .as_deref()
                .filter(|s| !s.is_empty())
                .ok_or_else(|| "Le mot de passe actuel est obligatoire.".to_string())?;
            let new_pw = req
                .new_password
                .as_deref()
                .filter(|s| s.chars().count() >= MIN_VAULT_PASSWORD_LEN)
                .ok_or_else(|| ERR_REMOVE_FORBIDDEN.to_string())?;
            let admin_pw = req
                .admin_password
                .as_deref()
                .filter(|s| !s.is_empty())
                .map(|s| SecretString::new(s.to_string()));
            Ok(VaultSecurityChange::Change {
                current_password: SecretString::new(current.to_string()),
                new_password: SecretString::new(new_pw.to_string()),
                admin_password: admin_pw,
            })
        }
        other => Err(format!("mode de sécurité inconnu '{other}'")),
    }
}

#[tauri::command]
pub fn change_vault_security(
    req: ChangeVaultSecurityRequest,
    state: State<'_, AppState>,
) -> Result<Vec<VaultSummaryDto>, String> {
    let change = validate_security_change_request(&req)?;
    let mut mgr = state.lock_manager()?;
    let remember = req
        .remember_on_this_pc
        .unwrap_or_else(|| mgr.is_remembered_on_pc(req.vault_id));
    let sealer = WindowsDpapiSealer;
    mgr.update_vault_security(
        req.vault_id,
        change,
        KdfParams::default_production(),
        remember,
        &sealer,
    )
    .map_err(|e| e.to_string())?;
    Ok(build_vault_summaries(&mgr))
}

#[tauri::command]
pub fn set_vault_remember_on_pc(
    req: SetVaultRememberRequest,
    state: State<'_, AppState>,
) -> Result<Vec<VaultSummaryDto>, String> {
    let mut mgr = state.lock_manager()?;
    let sealer = WindowsDpapiSealer;
    mgr.set_vault_remember_on_pc(req.vault_id, req.remember, None, &sealer)
        .map_err(|e| e.to_string())?;
    Ok(build_vault_summaries(&mgr))
}

#[tauri::command]
pub fn set_vault_lock_on_pc_lock(
    vault_id: VaultId,
    enabled: bool,
    state: State<'_, AppState>,
) -> Result<Vec<VaultSummaryDto>, String> {
    let mut mgr = state.lock_manager()?;
    mgr.set_vault_lock_on_pc_lock(vault_id, enabled)
        .map_err(|e| e.to_string())?;
    Ok(build_vault_summaries(&mgr))
}

#[tauri::command]
pub fn set_vault_admin_guard(
    req: SetVaultAdminGuardRequest,
    state: State<'_, AppState>,
) -> Result<Vec<VaultSummaryDto>, String> {
    if req.current_password.is_empty() {
        return Err("Le mot de passe maître actuel est obligatoire.".to_string());
    }
    if req.new_admin_password.chars().count() < MIN_VAULT_PASSWORD_LEN {
        return Err("Le mot de passe Administrateur doit contenir au moins 8 caractères.".into());
    }
    let mut mgr = state.lock_manager()?;
    let current_master = SecretString::new(req.current_password);
    let current_admin = req
        .current_admin_password
        .filter(|s| !s.is_empty())
        .map(SecretString::new);
    let new_admin = SecretString::new(req.new_admin_password);
    mgr.set_vault_admin_guard(
        req.vault_id,
        &current_master,
        current_admin.as_ref(),
        &new_admin,
        KdfParams::default_production(),
    )
    .map_err(|e| e.to_string())?;
    Ok(build_vault_summaries(&mgr))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forbids_remove_mode_and_short_passwords() {
        let vid = VaultId::new();
        let rm = ChangeVaultSecurityRequest {
            vault_id: vid,
            mode: "remove".into(),
            current_password: None,
            new_password: None,
            admin_password: None,
            remember_on_this_pc: None,
        };
        assert_eq!(
            validate_security_change_request(&rm).unwrap_err(),
            ERR_REMOVE_FORBIDDEN
        );

        let short = ChangeVaultSecurityRequest {
            vault_id: vid,
            mode: "change".into(),
            current_password: Some("OldValid#1".into()),
            new_password: Some("short".into()),
            admin_password: None,
            remember_on_this_pc: None,
        };
        assert_eq!(
            validate_security_change_request(&short).unwrap_err(),
            ERR_REMOVE_FORBIDDEN
        );

        let missing_current = ChangeVaultSecurityRequest {
            vault_id: vid,
            mode: "change".into(),
            current_password: None,
            new_password: Some("NewValid#2026".into()),
            admin_password: None,
            remember_on_this_pc: None,
        };
        assert!(validate_security_change_request(&missing_current).is_err());

        let valid = ChangeVaultSecurityRequest {
            vault_id: vid,
            mode: "change".into(),
            current_password: Some("OldValid#1".into()),
            new_password: Some("NewValid#2026".into()),
            admin_password: Some("AdminGuard#1".into()),
            remember_on_this_pc: Some(false),
        };
        assert!(validate_security_change_request(&valid).is_ok());
    }
}
