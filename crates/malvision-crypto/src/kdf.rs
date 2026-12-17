use argon2::{Algorithm, Argon2, Params, Version};
use rand::RngCore;
use rand::rngs::OsRng;
use serde::{Deserialize, Serialize};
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

    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, argon2_params);
    let mut raw_key = [0u8; Key256::LEN];
    let res = argon2.hash_password_into(password.expose_secret().as_bytes(), salt, &mut raw_key);

    if let Err(err) = res {
        raw_key.zeroize();
        return Err(CryptoError::KdfError(err.to_string()));
    }

    let key = Key256::from_bytes(raw_key);
    raw_key.zeroize();
    Ok(key)
}
