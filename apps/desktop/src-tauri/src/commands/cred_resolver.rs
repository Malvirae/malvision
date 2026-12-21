use malvision_core::{Connection, ConnectionId, CredentialId, CredentialKind, OverrideTarget};
use malvision_crypto::SecretString;
use malvision_vault::VaultManager;
use tauri::{AppHandle, Emitter, Manager};
use uuid::Uuid;

use crate::sessions::SessionStatus;
use crate::state::AppState;

pub struct ResolvedSessionConnection {
    pub connection: Connection,
    pub username: String,
    pub linked_username: Option<String>,
    pub linked_domain: Option<String>,
    pub is_personal_override: bool,
    pub password: Option<SecretString>,
    pub key_pem: Option<SecretString>,
}

pub fn emit_sessions_changed(app: &AppHandle) {
    let state = app.state::<AppState>();
    let list = state.lock_sessions().ok().map(|reg| reg.list_sessions());
    if let Some(sessions) = list {
        let _ = app.emit("sessions:changed", sessions);
    }
}

pub fn update_session_status(
    app: &AppHandle,
    session_id: Uuid,
    status: SessionStatus,
    detail: Option<String>,
) {
    let state = app.state::<AppState>();
    if let Ok(mut reg) = state.lock_sessions() {
        let _ = reg.update_status(session_id, status, detail);
    }
    emit_sessions_changed(app);
}

pub fn resolve_session_connection(
    session_id: Uuid,
    default_username: &str,
    state: &AppState,
) -> Result<(ResolvedSessionConnection, Option<SecretString>), String> {
    let conn_id = {
        let reg = state.lock_sessions()?;
        reg.get(session_id)
            .map(|s| s.connection_id)
            .ok_or_else(|| "Session introuvable".to_string())?
    };

    let mgr = state.lock_manager()?;
    resolve_connection_from_manager(&mgr, conn_id, default_username)
}

pub(crate) fn resolve_connection_from_manager(
    mgr: &VaultManager,
    conn_id: ConnectionId,
    default_username: &str,
) -> Result<(ResolvedSessionConnection, Option<SecretString>), String> {
    let vault_id = mgr
        .find_connection_vault(conn_id)
        .map_err(|e| e.to_string())?;
    let conn = mgr
        .store(vault_id)
        .map_err(|e| e.to_string())?
        .get_connection(conn_id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "Connexion introuvable".to_string())?;

    let override_cred_id = mgr
        .personal_vault_id()
        .and_then(|pid| mgr.store(pid).ok())
        .and_then(|p| {
            p.get_personal_override(OverrideTarget::Connection(conn_id))
                .ok()
        })
        .flatten()
        .and_then(|ov| ov.override_credential_id);

    let is_personal_override = override_cred_id.is_some();
    let linked_cred = override_cred_id.or(conn.credential_id).and_then(|cid| {
        let v_id = mgr.find_credential_vault(cid).ok()?;
        mgr.store(v_id).ok()?.get_credential(cid).ok().flatten()
    });

    let effective_secret = mgr
        .resolve_effective_secret(conn_id)
        .map_err(|e| e.to_string())?;

    let mut password: Option<SecretString> = None;
    let mut key_pem: Option<SecretString> = None;

    if let Some(eff) = effective_secret {
        let is_ssh_key_cred = match eff.source {
            malvision_vault::SecretSource::PersonalOverride(cid)
            | malvision_vault::SecretSource::ConnectionCredential(cid) => mgr
                .store(eff.source_vault_id)
                .ok()
                .and_then(|s| s.get_credential(cid).ok().flatten())
                .is_some_and(|c| c.kind == CredentialKind::SshKey),
            malvision_vault::SecretSource::ConnectionInline(_) => false,
        };
        if is_ssh_key_cred {
            key_pem = Some(eff.secret);
        } else {
            password = Some(eff.secret);
        }
    }

    let extra_ssh_key = if let malvision_core::ProtocolConfig::Ssh(ref ssh_cfg) =
        conn.protocol_config
        && let Some(pk_cred_id) = ssh_cfg.private_key_credential_id
    {
        decrypt_credential_by_id(mgr, pk_cred_id)
    } else {
        None
    };

    let linked_username = linked_cred
        .as_ref()
        .map(|c| c.username.trim().to_string())
        .filter(|u| !u.is_empty());
    let linked_domain = linked_cred
        .as_ref()
        .and_then(|c| c.domain.as_deref())
        .map(|d| d.trim().to_string())
        .filter(|d| !d.is_empty());

    let username = if is_personal_override {
        linked_username
            .clone()
            .or_else(|| conn.username.clone().filter(|u| !u.trim().is_empty()))
    } else {
        conn.username
            .clone()
            .filter(|u| !u.trim().is_empty())
            .or_else(|| linked_username.clone())
    }
    .unwrap_or_else(|| default_username.to_string());

    Ok((
        ResolvedSessionConnection {
            connection: conn,
            username,
            linked_username,
            linked_domain,
            is_personal_override,
            password,
            key_pem,
        },
        extra_ssh_key,
    ))
}

fn decrypt_credential_by_id(
    mgr: &malvision_vault::VaultManager,
    cred_id: CredentialId,
) -> Option<SecretString> {
    mgr.decrypt_credential_secret(cred_id)
        .ok()
        .flatten()
        .map(|(_, s)| s)
}
