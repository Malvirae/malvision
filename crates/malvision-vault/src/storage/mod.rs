pub mod connections;
mod connections_codec;
pub mod credentials;
pub mod folder_sort;
pub mod folders;
mod lifecycle;
pub mod overrides;
pub mod tags_snippets;

use std::fs;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use malvision_core::{
    ConnectionId, CredentialId, VaultId, VaultKind, VaultProtection, validate_non_empty_name,
};
use malvision_crypto::{KdfParams, Key256, SecretString, VaultKey, VaultKeyHeader};
use rusqlite::{Connection as SqlConnection, OpenFlags, Transaction, params};
use uuid::Uuid;

use crate::error::{VaultError, VaultResult};
use crate::schema::{
    MAX_ENTITY_NAME_LEN, configure_pragmas, initialize_and_migrate, table_has_column,
};

pub(crate) const META_VAULT_ID: &str = "vault_id";
pub(crate) const META_VAULT_NAME: &str = "vault_name";
pub(crate) const META_VAULT_KIND: &str = "vault_kind";
pub(crate) const META_KEY_HEADER: &str = "key_header";
pub(crate) const META_REVISION: &str = "revision";
pub(crate) const META_CREATED_AT: &str = "created_at";

#[derive(Clone)]
pub(crate) struct UnlockedSession {
    pub(crate) vault_key: VaultKey,
    pub(crate) kek: Option<Key256>,
}

/// Single-vault SQLite persistence and encryption boundary.
pub struct VaultStore {
    pub(crate) path: PathBuf,
    pub(crate) conn: SqlConnection,
    pub(crate) vault_id: VaultId,
    pub(crate) name: String,
    pub(crate) kind: VaultKind,
    pub(crate) read_only: bool,
    pub(crate) key_header: VaultKeyHeader,
    pub(crate) unlocked: Option<UnlockedSession>,
    pub(crate) last_seen_data_version: i64,
    pub(crate) last_seen_revision: u64,
    pub(crate) has_folder_sort_mode_col: bool,
}

impl VaultStore {
    /// Creates a new unprotected `.mvault` file and leaves it unlocked.
    pub fn create_unprotected(
        path: impl AsRef<Path>,
        name: impl Into<String>,
        kind: VaultKind,
    ) -> VaultResult<Self> {
        let vault_id = VaultId::new();
        let (header, key) = VaultKeyHeader::create_unprotected(vault_id);
        let session = UnlockedSession {
            vault_key: key,
            kek: None,
        };
        Self::create_internal(path.as_ref(), vault_id, &name.into(), kind, header, session)
    }

    /// Creates a new master-password-protected `.mvault` file and leaves it unlocked.
    pub fn create_with_password(
        path: impl AsRef<Path>,
        name: impl Into<String>,
        kind: VaultKind,
        password: &SecretString,
        kdf_params: KdfParams,
    ) -> VaultResult<Self> {
        Self::create_with_password_and_admin(path, name, kind, password, None, kdf_params)
    }

    /// Creates a new master-password-protected `.mvault` file with optional Argon2id Admin Guard hash.
    pub fn create_with_password_and_admin(
        path: impl AsRef<Path>,
        name: impl Into<String>,
        kind: VaultKind,
        password: &SecretString,
        admin_password_hash: Option<String>,
        kdf_params: KdfParams,
    ) -> VaultResult<Self> {
        let vault_id = VaultId::new();
        let (mut header, unlocked) =
            VaultKeyHeader::create_with_password(vault_id, password, kdf_params)?;
        if let Some(hash) = admin_password_hash {
            header.set_admin_password_hash(hash);
        }
        let (vault_key, kek) = unlocked.into_parts();
        let session = UnlockedSession { vault_key, kek };
        Self::create_internal(path.as_ref(), vault_id, &name.into(), kind, header, session)
    }

    fn create_internal(
        path: &Path,
        vault_id: VaultId,
        name: &str,
        kind: VaultKind,
        header: VaultKeyHeader,
        session: UnlockedSession,
    ) -> VaultResult<Self> {
        let clean_name = validate_non_empty_name("vault name", name, MAX_ENTITY_NAME_LEN)?;
        if path.exists() {
            return Err(VaultError::VaultAlreadyExists(path.display().to_string()));
        }
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }

        let mut conn = SqlConnection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE,
        )?;
        configure_pragmas(&conn, kind, path, false)?;
        initialize_and_migrate(&mut conn, false)?;

        let kind_str = serialize_vault_kind(kind);
        let header_json = serde_json::to_string(&header)?;
        let now = Utc::now().to_rfc3339();

        let tx = conn.transaction()?;
        Self::write_meta(&tx, META_VAULT_ID, &vault_id.to_string())?;
        Self::write_meta(&tx, META_VAULT_NAME, &clean_name)?;
        Self::write_meta(&tx, META_VAULT_KIND, kind_str)?;
        Self::write_meta(&tx, META_KEY_HEADER, &header_json)?;
        Self::write_meta(&tx, META_REVISION, "1")?;
        Self::write_meta(&tx, META_CREATED_AT, &now)?;
        tx.commit()?;

        let data_version = query_data_version(&conn)?;
        let has_folder_sort_mode_col = table_has_column(&conn, "folders", "sort_mode")?;
        Ok(Self {
            path: path.to_path_buf(),
            conn,
            vault_id,
            name: clean_name,
            kind,
            read_only: false,
            key_header: header,
            unlocked: Some(session),
            last_seen_data_version: data_version,
            last_seen_revision: 1,
            has_folder_sort_mode_col,
        })
    }

    /// Opens an existing `.mvault` file in a locked state.
    pub fn open(path: impl AsRef<Path>, read_only: bool) -> VaultResult<Self> {
        let path = path.as_ref();
        if !path.exists() {
            return Err(VaultError::Io(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("vault file not found: {}", path.display()),
            )));
        }

        let flags = if read_only {
            OpenFlags::SQLITE_OPEN_READ_ONLY
        } else {
            OpenFlags::SQLITE_OPEN_READ_WRITE
        };
        let mut conn = SqlConnection::open_with_flags(path, flags)?;
        conn.busy_timeout(std::time::Duration::from_millis(8000))?;
        initialize_and_migrate(&mut conn, read_only)?;

        let vault_id = VaultId::parse(&Self::read_meta(&conn, META_VAULT_ID)?)?;
        let name = Self::read_meta(&conn, META_VAULT_NAME)?;
        let kind = parse_vault_kind(&Self::read_meta(&conn, META_VAULT_KIND)?)?;
        let key_header: VaultKeyHeader =
            serde_json::from_str(&Self::read_meta(&conn, META_KEY_HEADER)?)?;
        let revision = Self::read_meta(&conn, META_REVISION)?
            .parse::<u64>()
            .map_err(|e| VaultError::InvalidState(format!("invalid revision: {e}")))?;

        configure_pragmas(&conn, kind, path, read_only)?;
        let data_version = query_data_version(&conn)?;
        let has_folder_sort_mode_col = table_has_column(&conn, "folders", "sort_mode")?;

        Ok(Self {
            path: path.to_path_buf(),
            conn,
            vault_id,
            name,
            kind,
            read_only,
            key_header,
            unlocked: None,
            last_seen_data_version: data_version,
            last_seen_revision: revision,
            has_folder_sort_mode_col,
        })
    }

    pub fn vault_id(&self) -> VaultId {
        self.vault_id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn kind(&self) -> VaultKind {
        self.kind
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn is_read_only(&self) -> bool {
        self.read_only
    }

    pub fn protection(&self) -> VaultProtection {
        self.key_header.protection
    }

    pub fn key_header(&self) -> &VaultKeyHeader {
        &self.key_header
    }

    pub fn has_admin_guard(&self) -> bool {
        self.key_header.has_admin_guard()
    }

    pub fn is_unlocked(&self) -> bool {
        self.unlocked.is_some()
    }

    pub fn cached_kek(&self) -> Option<&Key256> {
        self.unlocked.as_ref().and_then(|u| u.kek.as_ref())
    }

    pub(crate) fn clone_unlocked_session(&self) -> Option<UnlockedSession> {
        self.unlocked.clone()
    }

    pub(crate) fn restore_unlocked_session(&mut self, session: UnlockedSession) {
        self.unlocked = Some(session);
    }

    pub(crate) fn require_unlocked(&self) -> VaultResult<&VaultKey> {
        self.unlocked
            .as_ref()
            .map(|u| &u.vault_key)
            .ok_or(VaultError::VaultLocked(self.vault_id))
    }

    pub(crate) fn require_writable(&self) -> VaultResult<()> {
        if self.read_only {
            return Err(VaultError::VaultReadOnly(self.vault_id));
        }
        Ok(())
    }

    pub(crate) fn credential_aad(vault_id: VaultId, cred_id: CredentialId) -> Vec<u8> {
        format!("mv2:cred:{vault_id}:{cred_id}").into_bytes()
    }

    pub(crate) fn connection_aad(vault_id: VaultId, conn_id: ConnectionId) -> Vec<u8> {
        format!("mv2:conn:{vault_id}:{conn_id}").into_bytes()
    }

    pub(crate) fn write_meta(tx: &Transaction<'_>, key: &str, value: &str) -> VaultResult<()> {
        tx.execute(
            "INSERT INTO vault_meta (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    pub(crate) fn read_meta(conn: &SqlConnection, key: &str) -> VaultResult<String> {
        conn.query_row(
            "SELECT value FROM vault_meta WHERE key = ?1",
            params![key],
            |row| row.get(0),
        )
        .map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => {
                VaultError::InvalidState(format!("missing vault metadata key '{key}'"))
            }
            other => VaultError::Sqlite(other),
        })
    }

    pub(crate) fn bump_revision_tx(tx: &Transaction<'_>) -> VaultResult<u64> {
        let current_str: String = tx.query_row(
            "SELECT value FROM vault_meta WHERE key = ?1",
            params![META_REVISION],
            |row| row.get(0),
        )?;
        let next = current_str
            .parse::<u64>()
            .map_err(|e| VaultError::InvalidState(format!("invalid revision: {e}")))?
            .saturating_add(1);
        Self::write_meta(tx, META_REVISION, &next.to_string())?;
        Ok(next)
    }

    pub(crate) fn record_local_revision(&mut self, rev: u64) -> VaultResult<()> {
        self.last_seen_revision = rev;
        self.last_seen_data_version = query_data_version(&self.conn)?;
        Ok(())
    }
}

pub(crate) fn query_data_version(conn: &SqlConnection) -> VaultResult<i64> {
    Ok(conn.query_row("PRAGMA data_version", [], |row| row.get(0))?)
}

pub(crate) fn parse_dt(raw: &str) -> VaultResult<DateTime<Utc>> {
    Ok(DateTime::parse_from_rfc3339(raw)
        .map_err(|e| VaultError::InvalidState(format!("invalid timestamp '{raw}': {e}")))?
        .with_timezone(&Utc))
}

pub(crate) fn parse_uuid(raw: &str) -> VaultResult<Uuid> {
    Uuid::parse_str(raw).map_err(|e| VaultError::InvalidState(format!("invalid uuid '{raw}': {e}")))
}

fn serialize_vault_kind(kind: VaultKind) -> &'static str {
    match kind {
        VaultKind::Personal => "personal",
        VaultKind::Shared => "shared",
    }
}

fn parse_vault_kind(raw: &str) -> VaultResult<VaultKind> {
    match raw {
        "personal" => Ok(VaultKind::Personal),
        "shared" => Ok(VaultKind::Shared),
        other => Err(VaultError::InvalidState(format!(
            "unknown vault_kind '{other}'"
        ))),
    }
}
