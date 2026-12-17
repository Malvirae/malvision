use std::fmt;

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64_STD;
use malvision_core::{VaultId, VaultProtection};
use serde::{Deserialize, Serialize};
use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::aead::{decrypt_aead, encrypt_aead};
use crate::error::{CryptoError, CryptoResult};
use crate::kdf::{KdfParams, SALT_LEN, derive_kek, generate_salt};
use crate::secret::{Key256, SecretBytes, SecretString};

/// Version courante de l'enveloppe `VaultKeyHeader`.
pub const VAULT_HEADER_VERSION: u8 = 1;

fn dek_wrap_aad(vault_id: VaultId) -> Vec<u8> {
    let mut aad = Vec::with_capacity(48);
    aad.extend_from_slice(b"MalvisionV2::VaultDekWrap::v1::");
    aad.extend_from_slice(vault_id.as_uuid().as_bytes());
    aad
}

/// Clé de chiffrement des données (DEK 256 bits) d'un coffre Malvision.
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct VaultKey(Key256);

impl VaultKey {
    /// Génère une nouvelle DEK aléatoire de 256 bits.
    #[must_use]
    pub fn generate() -> Self {
        Self(Key256::generate())
    }

    /// Encapsule une `Key256` existante en `VaultKey`.
    #[must_use]
    pub const fn from_key(key: Key256) -> Self {
        Self(key)
    }

    /// Chiffre un secret applicatif avec la DEK du coffre et l'AAD associée.
    pub fn encrypt_secret(&self, plaintext: &[u8], aad: &[u8]) -> CryptoResult<Vec<u8>> {
        encrypt_aead(&self.0, plaintext, aad)
    }

    /// Déchiffre un secret applicatif avec la DEK du coffre et vérifie son AAD.
    pub fn decrypt_secret(&self, blob: &[u8], aad: &[u8]) -> CryptoResult<SecretBytes> {
        decrypt_aead(&self.0, blob, aad)
    }

    pub(crate) const fn as_key(&self) -> &Key256 {
        &self.0
    }
}

impl fmt::Debug for VaultKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("VaultKey([REDACTED])")
    }
}

impl PartialEq for VaultKey {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl Eq for VaultKey {}

/// Résultat du déverrouillage d'un coffre : DEK prête à l'emploi + KEK éventuelle pour scellement DPAPI.
pub struct UnlockedVault {
    vault_key: VaultKey,
    kek: Option<Key256>,
}

impl UnlockedVault {
    /// Retourne la clé de chiffrement des données du coffre.
    #[must_use]
    pub const fn vault_key(&self) -> &VaultKey {
        &self.vault_key
    }

    /// Retourne la KEK dérivée du mot de passe maître (si le coffre est protégé par mot de passe).
    #[must_use]
    pub const fn kek(&self) -> Option<&Key256> {
        self.kek.as_ref()
    }

    /// Consomme la structure et retourne `(VaultKey, Option<Key256>)`.
    #[must_use]
    pub fn into_parts(self) -> (VaultKey, Option<Key256>) {
        (self.vault_key, self.kek)
    }
}

impl fmt::Debug for UnlockedVault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UnlockedVault")
            .field("vault_key", &"[REDACTED]")
            .field("has_kek", &self.kek.is_some())
            .finish()
    }
}

/// En-tête de clé stocké dans les métadonnées du coffre `.mvault` (JSON).
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultKeyHeader {
    pub version: u8,
    pub vault_id: VaultId,
    pub protection: VaultProtection,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raw_dek_b64: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kdf_params: Option<KdfParams>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub salt_b64: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wrapped_dek_b64: Option<String>,
}

impl fmt::Debug for VaultKeyHeader {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("VaultKeyHeader")
            .field("version", &self.version)
            .field("vault_id", &self.vault_id)
            .field("protection", &self.protection)
            .field("has_raw_dek", &self.raw_dek_b64.is_some())
            .field("kdf_params", &self.kdf_params)
            .finish()
    }
}

impl VaultKeyHeader {
    /// Crée un nouveau coffre sans mot de passe maître (DEK générée aléatoirement).
    #[must_use]
    pub fn create_unprotected(vault_id: VaultId) -> (Self, VaultKey) {
        let vault_key = VaultKey::generate();
        let raw_dek_b64 = BASE64_STD.encode(vault_key.as_key().as_bytes());
        let header = Self {
            version: VAULT_HEADER_VERSION,
            vault_id,
            protection: VaultProtection::None,
            raw_dek_b64: Some(raw_dek_b64),
            kdf_params: None,
            salt_b64: None,
            wrapped_dek_b64: None,
        };
        (header, vault_key)
    }

    /// Crée un nouveau coffre protégé par mot de passe maître (Argon2id + enveloppe XChaCha20-Poly1305).
    pub fn create_with_password(
        vault_id: VaultId,
        password: &SecretString,
        kdf_params: KdfParams,
    ) -> CryptoResult<(Self, UnlockedVault)> {
        if password.is_empty() {
            return Err(CryptoError::InvalidMasterPassword);
        }
        let vault_key = VaultKey::generate();
        let salt = generate_salt();
        let kek = derive_kek(password, &salt, &kdf_params)?;
        let aad = dek_wrap_aad(vault_id);
        let wrapped = encrypt_aead(&kek, vault_key.as_key().as_bytes(), &aad)?;

        let header = Self {
            version: VAULT_HEADER_VERSION,
            vault_id,
            protection: VaultProtection::MasterPassword,
            raw_dek_b64: None,
            kdf_params: Some(kdf_params),
            salt_b64: Some(BASE64_STD.encode(salt)),
            wrapped_dek_b64: Some(BASE64_STD.encode(wrapped)),
        };

        Ok((
            header,
            UnlockedVault {
                vault_key,
                kek: Some(kek),
            },
        ))
    }

    /// Déverrouille un coffre configuré sans mot de passe maître.
    pub fn unlock_unprotected(&self) -> CryptoResult<VaultKey> {
        self.check_version()?;
        if self.protection != VaultProtection::None {
            return Err(CryptoError::InvalidMasterPassword);
        }
        let b64 = self
            .raw_dek_b64
            .as_deref()
            .ok_or(CryptoError::InvalidFormat)?;
        let mut raw = BASE64_STD
            .decode(b64)
            .map_err(|_| CryptoError::InvalidFormat)?;
        let res = Key256::try_from_slice(&raw).map(VaultKey::from_key);
        raw.zeroize();
        res
    }

    /// Déverrouille un coffre protégé à l'aide du mot de passe maître.
    pub fn unlock_with_password(&self, password: &SecretString) -> CryptoResult<UnlockedVault> {
        self.check_version()?;
        if self.protection != VaultProtection::MasterPassword {
            return Err(CryptoError::InvalidFormat);
        }
        if password.is_empty() {
            return Err(CryptoError::InvalidMasterPassword);
        }

        let params = self.kdf_params.ok_or(CryptoError::InvalidFormat)?;
        let salt_b64 = self.salt_b64.as_deref().ok_or(CryptoError::InvalidFormat)?;
        let salt_vec = BASE64_STD
            .decode(salt_b64)
            .map_err(|_| CryptoError::InvalidFormat)?;
        let salt: [u8; SALT_LEN] = salt_vec
            .try_into()
            .map_err(|_| CryptoError::InvalidFormat)?;

        let kek = derive_kek(password, &salt, &params)?;
        let vault_key = self.unlock_with_cached_kek(&kek)?;
        Ok(UnlockedVault {
            vault_key,
            kek: Some(kek),
        })
    }

    /// Déverrouille un coffre protégé directement via une KEK mémorisée localement (DPAPI).
    /// Retourne `InvalidMasterPassword` si le mot de passe du coffre a changé entre-temps.
    pub fn unlock_with_cached_kek(&self, kek: &Key256) -> CryptoResult<VaultKey> {
        self.check_version()?;
        if self.protection != VaultProtection::MasterPassword {
            return Err(CryptoError::InvalidFormat);
        }

        let wrapped_b64 = self
            .wrapped_dek_b64
            .as_deref()
            .ok_or(CryptoError::InvalidFormat)?;
        let wrapped = BASE64_STD
            .decode(wrapped_b64)
            .map_err(|_| CryptoError::InvalidFormat)?;
        let aad = dek_wrap_aad(self.vault_id);

        let dek_secret =
            decrypt_aead(kek, &wrapped, &aad).map_err(|_| CryptoError::InvalidMasterPassword)?;
        let key = Key256::try_from_slice(dek_secret.as_bytes())?;
        Ok(VaultKey::from_key(key))
    }

    /// Active la protection par mot de passe maître sur un coffre jusque-là non protégé,
    /// sans changer sa DEK (les secrets déjà chiffrés restent valides).
    pub fn enable_password(
        &mut self,
        current_key: &VaultKey,
        new_password: &SecretString,
        kdf_params: KdfParams,
    ) -> CryptoResult<Key256> {
        self.check_version()?;
        if self.protection != VaultProtection::None {
            return Err(CryptoError::InvalidFormat);
        }
        let verified_key = self.unlock_unprotected()?;
        if &verified_key != current_key {
            return Err(CryptoError::InvalidKey);
        }

        self.apply_new_password(current_key, new_password, kdf_params)
    }

    /// Change le mot de passe maître d'un coffre déjà protégé sans rechiffrer les données.
    pub fn change_password(
        &mut self,
        current_key: &VaultKey,
        new_password: &SecretString,
        kdf_params: KdfParams,
    ) -> CryptoResult<Key256> {
        self.check_version()?;
        if self.protection != VaultProtection::MasterPassword {
            return Err(CryptoError::InvalidFormat);
        }
        self.apply_new_password(current_key, new_password, kdf_params)
    }

    /// Retire le mot de passe maître en conservant la DEK existante.
    pub fn remove_password(&mut self, current_key: &VaultKey) -> CryptoResult<()> {
        self.check_version()?;
        if self.protection != VaultProtection::MasterPassword {
            return Err(CryptoError::InvalidFormat);
        }
        if let Some(ref mut old_raw) = self.raw_dek_b64 {
            old_raw.zeroize();
        }
        self.protection = VaultProtection::None;
        self.raw_dek_b64 = Some(BASE64_STD.encode(current_key.as_key().as_bytes()));
        self.kdf_params = None;
        self.salt_b64 = None;
        self.wrapped_dek_b64 = None;
        Ok(())
    }

    fn apply_new_password(
        &mut self,
        current_key: &VaultKey,
        new_password: &SecretString,
        kdf_params: KdfParams,
    ) -> CryptoResult<Key256> {
        if new_password.is_empty() {
            return Err(CryptoError::InvalidMasterPassword);
        }
        let salt = generate_salt();
        let kek = derive_kek(new_password, &salt, &kdf_params)?;
        let aad = dek_wrap_aad(self.vault_id);
        let wrapped = encrypt_aead(&kek, current_key.as_key().as_bytes(), &aad)?;

        if let Some(ref mut raw) = self.raw_dek_b64 {
            raw.zeroize();
        }
        self.protection = VaultProtection::MasterPassword;
        self.raw_dek_b64 = None;
        self.kdf_params = Some(kdf_params);
        self.salt_b64 = Some(BASE64_STD.encode(salt));
        self.wrapped_dek_b64 = Some(BASE64_STD.encode(wrapped));

        Ok(kek)
    }

    const fn check_version(&self) -> CryptoResult<()> {
        if self.version != VAULT_HEADER_VERSION {
            return Err(CryptoError::UnsupportedVersion(self.version));
        }
        Ok(())
    }
}
