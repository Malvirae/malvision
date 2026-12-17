use std::path::Path;
use std::sync::Arc;

use malvision_crypto::SecretString;
use russh::client::{AuthResult, Handle, KeyboardInteractiveAuthResponse};
use russh::keys::{PrivateKeyWithHashAlg, decode_secret_key, load_secret_key};

use crate::error::{ProtocolError, ProtocolResult};
use crate::ssh::handler::MalvisionSshHandler;
use crate::ssh::types::SshAuth;

pub async fn authenticate_handle(
    handle: &mut Handle<MalvisionSshHandler>,
    username: &str,
    auth: &SshAuth,
) -> ProtocolResult<()> {
    match auth {
        SshAuth::Password(pw) => try_password_or_kbd(handle, username, pw).await,
        SshAuth::PrivateKeyPem { pem, passphrase } => {
            try_key_pem(handle, username, pem, passphrase.as_ref()).await
        }
        SshAuth::PrivateKeyFile { path, passphrase } => {
            try_key_file(handle, username, path, passphrase.as_ref()).await
        }
        SshAuth::Auto {
            password,
            key_pem,
            key_path,
            passphrase,
        } => {
            let mut key_err: Option<ProtocolError> = None;
            if let Some(pem) = key_pem {
                match try_key_pem(handle, username, pem, passphrase.as_ref()).await {
                    Ok(()) => return Ok(()),
                    Err(e @ ProtocolError::PassphraseRequired) => return Err(e),
                    Err(e) => key_err = Some(e),
                }
            }
            if let Some(path) = key_path {
                match try_key_file(handle, username, path, passphrase.as_ref()).await {
                    Ok(()) => return Ok(()),
                    Err(e @ ProtocolError::PassphraseRequired) => return Err(e),
                    Err(e) => key_err = Some(e),
                }
            }
            if let Some(pw) = password {
                return try_password_or_kbd(handle, username, pw).await;
            }
            Err(key_err.unwrap_or_else(|| {
                ProtocolError::AuthFailed("aucun identifiant ou clé configuré".into())
            }))
        }
    }
}

async fn try_key_pem(
    handle: &mut Handle<MalvisionSshHandler>,
    username: &str,
    pem: &SecretString,
    passphrase: Option<&SecretString>,
) -> ProtocolResult<()> {
    let key = decode_secret_key(
        pem.expose_secret(),
        passphrase.map(SecretString::expose_secret),
    )
    .map_err(|e| map_key_error(&e.to_string(), passphrase.is_none()))?;
    authenticate_public_key_pair(handle, username, key).await
}

async fn try_key_file(
    handle: &mut Handle<MalvisionSshHandler>,
    username: &str,
    path: &Path,
    passphrase: Option<&SecretString>,
) -> ProtocolResult<()> {
    let key = load_secret_key(path, passphrase.map(SecretString::expose_secret))
        .map_err(|e| map_key_error(&e.to_string(), passphrase.is_none()))?;
    authenticate_public_key_pair(handle, username, key).await
}

fn map_key_error(msg: &str, no_passphrase: bool) -> ProtocolError {
    let lower = msg.to_lowercase();
    if no_passphrase && (lower.contains("encrypted") || lower.contains("passphrase")) {
        ProtocolError::PassphraseRequired
    } else {
        ProtocolError::InvalidKey(msg.to_string())
    }
}

async fn authenticate_public_key_pair(
    handle: &mut Handle<MalvisionSshHandler>,
    username: &str,
    key: russh::keys::PrivateKey,
) -> ProtocolResult<()> {
    let rsa_hash = handle
        .best_supported_rsa_hash()
        .await
        .map_err(|e| ProtocolError::AuthFailed(e.to_string()))?
        .flatten();
    let res = handle
        .authenticate_publickey(
            username,
            PrivateKeyWithHashAlg::new(Arc::new(key), rsa_hash),
        )
        .await
        .map_err(|e| ProtocolError::AuthFailed(e.to_string()))?;
    if matches!(res, AuthResult::Success) {
        Ok(())
    } else {
        Err(ProtocolError::AuthFailed(
            "clé publique refusée par le serveur".into(),
        ))
    }
}

async fn try_password_or_kbd(
    handle: &mut Handle<MalvisionSshHandler>,
    username: &str,
    password: &SecretString,
) -> ProtocolResult<()> {
    let res = handle
        .authenticate_password(username, password.expose_secret())
        .await
        .map_err(|e| ProtocolError::AuthFailed(e.to_string()))?;
    if matches!(res, AuthResult::Success) {
        return Ok(());
    }

    let mut kbd = handle
        .authenticate_keyboard_interactive_start(username, None)
        .await
        .map_err(|e| ProtocolError::AuthFailed(e.to_string()))?;

    loop {
        match kbd {
            KeyboardInteractiveAuthResponse::Success => return Ok(()),
            KeyboardInteractiveAuthResponse::Failure { .. } => {
                return Err(ProtocolError::AuthFailed(
                    "mot de passe refusé par le serveur".into(),
                ));
            }
            KeyboardInteractiveAuthResponse::InfoRequest { prompts, .. } => {
                let responses = prompts
                    .iter()
                    .map(|_| password.expose_secret().to_string())
                    .collect();
                kbd = handle
                    .authenticate_keyboard_interactive_respond(responses)
                    .await
                    .map_err(|e| ProtocolError::AuthFailed(e.to_string()))?;
            }
        }
    }
}
