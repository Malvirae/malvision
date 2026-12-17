use chrono::Utc;
use malvision_core::{Credential, CredentialId, CredentialKind, validate_non_empty_name};
use malvision_crypto::SecretString;
use rusqlite::{OptionalExtension, Row, params};

use crate::error::{SecretUpdate, VaultError, VaultResult};
use crate::schema::MAX_ENTITY_NAME_LEN;
use crate::storage::{VaultStore, parse_dt, parse_uuid};

impl VaultStore {
    /// Creates a credential and encrypts its optional secret with the vault DEK + AAD.
    pub fn create_credential(
        &mut self,
        mut cred: Credential,
        secret: Option<&SecretString>,
    ) -> VaultResult<Credential> {
        self.require_writable()?;
        if cred.vault_id != self.vault_id {
            return Err(VaultError::InvalidState(
                "credential vault_id does not match target store".into(),
            ));
        }
        cred.name = validate_non_empty_name("credential name", &cred.name, MAX_ENTITY_NAME_LEN)?;
        let key = self.require_unlocked()?;
        let aad = Self::credential_aad(self.vault_id, cred.id);
        let encrypted_blob: Option<Vec<u8>> = match secret {
            Some(s) => Some(key.encrypt_secret(s.expose_secret().as_bytes(), &aad)?),
            None => None,
        };
        cred.has_secret = encrypted_blob.is_some();

        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO credentials (id, name, kind, username, domain, encrypted_secret, description, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                cred.id.to_string(),
                cred.name,
                serialize_cred_kind(cred.kind),
                cred.username,
                cred.domain.as_deref().unwrap_or(""),
                encrypted_blob,
                cred.description,
                cred.created_at.to_rfc3339(),
                cred.updated_at.to_rfc3339(),
            ],
        )?;
        let rev = Self::bump_revision_tx(&tx)?;
        tx.commit()?;
        self.record_local_revision(rev)?;
        Ok(cred)
    }

    /// Fetches a single credential (without decrypting its secret).
    pub fn get_credential(&self, id: CredentialId) -> VaultResult<Option<Credential>> {
        self.require_unlocked()?;
        let vault_id = self.vault_id;
        self.conn
            .query_row(
                "SELECT id, name, kind, username, domain, encrypted_secret IS NOT NULL, description, created_at, updated_at
                 FROM credentials WHERE id = ?1",
                params![id.to_string()],
                |row| Ok(map_credential_row(row, vault_id)),
            )
            .optional()?
            .transpose()
    }

    /// Lists all credentials in this vault ordered by name.
    pub fn list_credentials(&self) -> VaultResult<Vec<Credential>> {
        self.require_unlocked()?;
        let vault_id = self.vault_id;
        let mut stmt = self.conn.prepare(
            "SELECT id, name, kind, username, domain, encrypted_secret IS NOT NULL, description, created_at, updated_at
             FROM credentials ORDER BY name COLLATE NOCASE ASC",
        )?;
        let rows = stmt.query_map([], |row| Ok(map_credential_row(row, vault_id)))?;
        let mut out = Vec::new();
        for item in rows {
            out.push(item??);
        }
        Ok(out)
    }

    /// Updates a credential's metadata and optionally replaces or clears its encrypted secret.
    pub fn update_credential(
        &mut self,
        mut cred: Credential,
        secret_update: SecretUpdate,
    ) -> VaultResult<Credential> {
        self.require_writable()?;
        if cred.vault_id != self.vault_id {
            return Err(VaultError::InvalidState(
                "credential vault_id does not match target store".into(),
            ));
        }
        cred.name = validate_non_empty_name("credential name", &cred.name, MAX_ENTITY_NAME_LEN)?;
        cred.updated_at = Utc::now();

        let existing_blob: Option<Vec<u8>> = self
            .conn
            .query_row(
                "SELECT encrypted_secret FROM credentials WHERE id = ?1",
                params![cred.id.to_string()],
                |row| row.get(0),
            )
            .optional()?
            .ok_or_else(|| VaultError::EntityNotFound(format!("credential {}", cred.id)))?;

        let key = self.require_unlocked()?;
        let next_blob = match secret_update {
            SecretUpdate::Keep => existing_blob,
            SecretUpdate::Clear => None,
            SecretUpdate::Set(s) => {
                let aad = Self::credential_aad(self.vault_id, cred.id);
                Some(key.encrypt_secret(s.expose_secret().as_bytes(), &aad)?)
            }
        };
        cred.has_secret = next_blob.is_some();

        let tx = self.conn.transaction()?;
        tx.execute(
            "UPDATE credentials SET name = ?2, kind = ?3, username = ?4, domain = ?5,
             encrypted_secret = ?6, description = ?7, updated_at = ?8 WHERE id = ?1",
            params![
                cred.id.to_string(),
                cred.name,
                serialize_cred_kind(cred.kind),
                cred.username,
                cred.domain.as_deref().unwrap_or(""),
                next_blob,
                cred.description,
                cred.updated_at.to_rfc3339(),
            ],
        )?;
        let rev = Self::bump_revision_tx(&tx)?;
        tx.commit()?;
        self.record_local_revision(rev)?;
        Ok(cred)
    }

    /// Decrypts and returns a credential's secret if one is stored.
    pub fn decrypt_credential_secret(&self, id: CredentialId) -> VaultResult<Option<SecretString>> {
        let key = self.require_unlocked()?;
        let blob: Option<Vec<u8>> = self
            .conn
            .query_row(
                "SELECT encrypted_secret FROM credentials WHERE id = ?1",
                params![id.to_string()],
                |row| row.get(0),
            )
            .optional()?
            .ok_or_else(|| VaultError::EntityNotFound(format!("credential {id}")))?;

        match blob {
            Some(bytes) => {
                let aad = Self::credential_aad(self.vault_id, id);
                let secret = key.decrypt_secret(&bytes, &aad)?;
                let utf8 = std::str::from_utf8(secret.as_bytes()).map_err(|_| {
                    VaultError::InvalidState(
                        "decrypted credential secret is not valid UTF-8".into(),
                    )
                })?;
                Ok(Some(SecretString::new(utf8.to_string())))
            }
            None => Ok(None),
        }
    }

    /// Deletes a credential by ID.
    pub fn delete_credential(&mut self, id: CredentialId) -> VaultResult<()> {
        self.require_writable()?;
        self.require_unlocked()?;
        let tx = self.conn.transaction()?;
        let deleted = tx.execute(
            "DELETE FROM credentials WHERE id = ?1",
            params![id.to_string()],
        )?;
        if deleted == 0 {
            return Err(VaultError::EntityNotFound(format!("credential {id}")));
        }
        let rev = Self::bump_revision_tx(&tx)?;
        tx.commit()?;
        self.record_local_revision(rev)?;
        Ok(())
    }
}

fn serialize_cred_kind(kind: CredentialKind) -> &'static str {
    match kind {
        CredentialKind::Password => "password",
        CredentialKind::SshKey => "ssh_key",
        CredentialKind::Token => "token",
    }
}

fn parse_cred_kind(raw: &str) -> VaultResult<CredentialKind> {
    match raw {
        "password" => Ok(CredentialKind::Password),
        "ssh_key" => Ok(CredentialKind::SshKey),
        "token" => Ok(CredentialKind::Token),
        other => Err(VaultError::InvalidState(format!(
            "unknown credential kind '{other}'"
        ))),
    }
}

fn map_credential_row(row: &Row<'_>, vault_id: malvision_core::VaultId) -> VaultResult<Credential> {
    let id_str: String = row.get(0)?;
    let kind_str: String = row.get(2)?;
    let domain_str: String = row.get(4)?;
    let has_secret_i64: i64 = row.get(5)?;
    let created_raw: String = row.get(7)?;
    let updated_raw: String = row.get(8)?;

    Ok(Credential {
        id: CredentialId::from_uuid(parse_uuid(&id_str)?),
        vault_id,
        name: row.get(1)?,
        kind: parse_cred_kind(&kind_str)?,
        username: row.get(3)?,
        domain: (!domain_str.is_empty()).then_some(domain_str),
        has_secret: has_secret_i64 != 0,
        description: row.get(6)?,
        created_at: parse_dt(&created_raw)?,
        updated_at: parse_dt(&updated_raw)?,
    })
}
