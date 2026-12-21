use argon2::{Algorithm, Argon2, Params, Version};
use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64_STD;
use rand::RngCore;
use rand::rngs::OsRng;
use serde::{Deserialize, Serialize};
use subtle::ConstantTimeEq;
use zeroize::Zeroize;

use crate::error::{CryptoError, CryptoResult};
use crate::secret::{Key256, SecretString};

/// Longueur du sel aléatoire utilisé par Argon2id (32 octets / 256 bits).
pub const SALT_LEN: usize = 32;

/// Paramètres configurables de dérivation de clé **Argon2id**.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct KdfParams {
    pub memory_kib: u32,
    pub iterations: u32,
    pub parallelism: u32,
}

impl KdfParams {
    /// Paramètres recommandés pour la production (64 MiB, 3 itérations, 4 voies).
    #[must_use]
    pub const fn default_production() -> Self {
        Self {
            memory_kib: 65_536,
            iterations: 3,
            parallelism: 4,
        }
    }

    /// Paramètres légers strictement réservés aux tests unitaires/d'intégration et benchmarks.
    #[must_use]
    pub const fn fast_for_tests() -> Self {
        Self {
            memory_kib: 1_024,
            iterations: 1,
            parallelism: 1,
        }
    }

    /// Valide les bornes des paramètres Argon2id avant exécution.
    pub fn validate(&self) -> CryptoResult<()> {
        if self.parallelism == 0 || self.parallelism > 64 {
            return Err(CryptoError::KdfError(
                "le parallélisme Argon2id doit être compris entre 1 et 64".to_string(),
            ));
        }
        if self.iterations == 0 || self.iterations > 100 {
            return Err(CryptoError::KdfError(
                "le nombre d'itérations Argon2id doit être compris entre 1 et 100".to_string(),
            ));
        }
        let min_mem = (8 * self.parallelism).max(64);
        if self.memory_kib < min_mem || self.memory_kib > 4 * 1024 * 1024 {
            return Err(CryptoError::KdfError(format!(
                "la mémoire Argon2id doit être comprise entre {min_mem} KiB et 4 GiB"
            )));
        }
        Ok(())
    }
}

impl Default for KdfParams {
    fn default() -> Self {
        Self::default_production()
    }
}

/// Génère un sel cryptographique aléatoire de 32 octets via `OsRng`.
#[must_use]
pub fn generate_salt() -> [u8; SALT_LEN] {
    let mut salt = [0u8; SALT_LEN];
    OsRng.fill_bytes(&mut salt);
    salt
}

/// Dérive une clé de chiffrement maître (KEK) de 256 bits depuis un mot de passe via Argon2id.
pub fn derive_kek(
    password: &SecretString,
    salt: &[u8; SALT_LEN],
    params: &KdfParams,
) -> CryptoResult<Key256> {
    params.validate()?;

    let argon2_params = Params::new(
        params.memory_kib,
        params.iterations,
        params.parallelism,
        Some(Key256::LEN),
    )
    .map_err(|err| CryptoError::KdfError(err.to_string()))?;

    let mut raw_key = [0u8; Key256::LEN];
    let res = {
        let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, argon2_params);
        argon2.hash_password_into(password.expose_secret().as_bytes(), salt, &mut raw_key)
    };

    #[cfg(windows)]
    if params.memory_kib >= 16_384 {
        trim_working_set_after_kdf();
    }

    if let Err(err) = res {
        raw_key.zeroize();
        return Err(CryptoError::KdfError(err.to_string()));
    }

    let key = Key256::from_bytes(raw_key);
    raw_key.zeroize();
    Ok(key)
}

#[cfg(windows)]
fn trim_working_set_after_kdf() {
    use windows::Win32::System::Memory::{
        GetProcessHeap, HEAP_FLAGS, HeapCompact, SETPROCESSWORKINGSETSIZEEX_FLAGS,
        SetProcessWorkingSetSizeEx,
    };
    use windows::Win32::System::Threading::GetCurrentProcess;

    unsafe {
        if let Ok(heap) = GetProcessHeap() {
            let _ = HeapCompact(heap, HEAP_FLAGS(0));
        }
        let _ = SetProcessWorkingSetSizeEx(
            GetCurrentProcess(),
            usize::MAX,
            usize::MAX,
            SETPROCESSWORKINGSETSIZEEX_FLAGS(0),
        );
    }
}

/// Génère une empreinte Argon2id salée et encodée (pour le verrou Administrateur des coffres partagés).
pub fn hash_password_argon2id(password: &SecretString, params: KdfParams) -> CryptoResult<String> {
    if password.is_empty() {
        return Err(CryptoError::InvalidMasterPassword);
    }
    let salt = generate_salt();
    let derived = derive_kek(password, &salt, &params)?;
    let salt_b64 = BASE64_STD.encode(salt);
    let hash_b64 = BASE64_STD.encode(derived.as_bytes());
    Ok(format!(
        "mv2-argon2id$m={},t={},p={}${}${}",
        params.memory_kib, params.iterations, params.parallelism, salt_b64, hash_b64
    ))
}

/// Vérifie un mot de passe contre une empreinte produite par `hash_password_argon2id` en temps constant.
pub fn verify_password_argon2id(password: &SecretString, encoded_hash: &str) -> CryptoResult<bool> {
    if password.is_empty() {
        return Ok(false);
    }
    let mut parts = encoded_hash.split('$');
    let scheme = parts.next().ok_or(CryptoError::InvalidFormat)?;
    if scheme != "mv2-argon2id" {
        return Err(CryptoError::InvalidFormat);
    }
    let params_str = parts.next().ok_or(CryptoError::InvalidFormat)?;
    let salt_b64 = parts.next().ok_or(CryptoError::InvalidFormat)?;
    let hash_b64 = parts.next().ok_or(CryptoError::InvalidFormat)?;
    if parts.next().is_some() {
        return Err(CryptoError::InvalidFormat);
    }

    let mut m: Option<u32> = None;
    let mut t: Option<u32> = None;
    let mut p: Option<u32> = None;
    for kv in params_str.split(',') {
        let (k, v) = kv.split_once('=').ok_or(CryptoError::InvalidFormat)?;
        let parsed = v.parse::<u32>().map_err(|_| CryptoError::InvalidFormat)?;
        match k {
            "m" => m = Some(parsed),
            "t" => t = Some(parsed),
            "p" => p = Some(parsed),
            _ => return Err(CryptoError::InvalidFormat),
        }
    }
    let params = KdfParams {
        memory_kib: m.ok_or(CryptoError::InvalidFormat)?,
        iterations: t.ok_or(CryptoError::InvalidFormat)?,
        parallelism: p.ok_or(CryptoError::InvalidFormat)?,
    };

    let salt_vec = BASE64_STD
        .decode(salt_b64)
        .map_err(|_| CryptoError::InvalidFormat)?;
    let salt: [u8; SALT_LEN] = salt_vec
        .try_into()
        .map_err(|_| CryptoError::InvalidFormat)?;
    let expected = BASE64_STD
        .decode(hash_b64)
        .map_err(|_| CryptoError::InvalidFormat)?;
    if expected.len() != Key256::LEN {
        return Err(CryptoError::InvalidFormat);
    }

    let candidate = derive_kek(password, &salt, &params)?;
    Ok(bool::from(candidate.as_bytes().ct_eq(&expected)))
}
