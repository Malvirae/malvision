use malvision_core::VaultId;
use zeroize::Zeroize;

use crate::error::{CryptoError, CryptoResult};
use crate::secret::{Key256, SecretBytes};

const DPAPI_ENTROPY_PREFIX: &[u8] = b"MalvisionV2::DpapiSeal::v1::";

/// Abstraction de scellement local lié au poste/utilisateur OS (« Se souvenir sur ce PC »).
pub trait LocalKeySealer: Send + Sync {
    /// Scelle des octets sensibles en les liant au contexte fourni.
    fn seal(&self, data: &[u8], context: &[u8]) -> CryptoResult<Vec<u8>>;

    /// Descelle un blob protégé en vérifiant le contexte associé.
    fn unseal(&self, blob: &[u8], context: &[u8]) -> CryptoResult<SecretBytes>;
}

fn build_entropy(context: &[u8]) -> Vec<u8> {
    let mut entropy = Vec::with_capacity(DPAPI_ENTROPY_PREFIX.len() + context.len());
    entropy.extend_from_slice(DPAPI_ENTROPY_PREFIX);
    entropy.extend_from_slice(context);
    entropy
}

/// Implémentation Windows DPAPI (`CurrentUser`, `CRYPTPROTECT_UI_FORBIDDEN`).
#[cfg(windows)]
#[derive(Debug, Default, Clone, Copy)]
pub struct WindowsDpapiSealer;

#[cfg(windows)]
impl LocalKeySealer for WindowsDpapiSealer {
    fn seal(&self, data: &[u8], context: &[u8]) -> CryptoResult<Vec<u8>> {
        use std::ffi::c_void;
        use windows::Win32::Foundation::{HLOCAL, LocalFree};
        use windows::Win32::Security::Cryptography::{
            CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData,
        };
        use windows::core::PCWSTR;

        if data.is_empty() {
            return Err(CryptoError::InvalidFormat);
        }

        let mut plain = data.to_vec();
        let mut entropy = build_entropy(context);

        let in_len = u32::try_from(plain.len())
            .map_err(|_| CryptoError::DpapiError("données trop volumineuses pour DPAPI".into()))?;
        let ent_len = u32::try_from(entropy.len())
            .map_err(|_| CryptoError::DpapiError("contexte trop volumineux pour DPAPI".into()))?;

        let in_blob = CRYPT_INTEGER_BLOB {
            cbData: in_len,
            pbData: plain.as_mut_ptr(),
        };
        let entropy_blob = CRYPT_INTEGER_BLOB {
            cbData: ent_len,
            pbData: entropy.as_mut_ptr(),
        };
        let mut out_blob = CRYPT_INTEGER_BLOB::default();

        // SAFETY: les pointeurs `in_blob` et `entropy_blob` pointent vers des tampons valides
        // pendant toute la durée de `CryptProtectData`. Le buffer de sortie est copié puis libéré.
        let res = unsafe {
            CryptProtectData(
                &in_blob,
                PCWSTR::null(),
                Some(&entropy_blob),
                None,
                None,
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out_blob,
            )
        };

        plain.zeroize();
        entropy.zeroize();

        res.map_err(|err| CryptoError::DpapiError(format!("CryptProtectData a échoué: {err}")))?;

        if out_blob.pbData.is_null() || out_blob.cbData == 0 {
            return Err(CryptoError::DpapiError(
                "CryptProtectData a retourné un blob vide".to_string(),
            ));
        }

        // SAFETY: `out_blob` a été alloué par Windows DPAPI avec `cbData` octets valides.
        let sealed = unsafe {
            let slice = std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize);
            let vec = slice.to_vec();
            let _ = LocalFree(Some(HLOCAL(out_blob.pbData.cast::<c_void>())));
            vec
        };

        Ok(sealed)
    }

    fn unseal(&self, blob: &[u8], context: &[u8]) -> CryptoResult<SecretBytes> {
        use std::ffi::c_void;
        use windows::Win32::Foundation::{HLOCAL, LocalFree};
        use windows::Win32::Security::Cryptography::{
            CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptUnprotectData,
        };

        if blob.is_empty() {
            return Err(CryptoError::InvalidFormat);
        }

        let mut cipher = blob.to_vec();
        let mut entropy = build_entropy(context);

        let in_len = u32::try_from(cipher.len())
            .map_err(|_| CryptoError::DpapiError("blob trop volumineux pour DPAPI".into()))?;
        let ent_len = u32::try_from(entropy.len())
            .map_err(|_| CryptoError::DpapiError("contexte trop volumineux pour DPAPI".into()))?;

        let in_blob = CRYPT_INTEGER_BLOB {
            cbData: in_len,
            pbData: cipher.as_mut_ptr(),
        };
        let entropy_blob = CRYPT_INTEGER_BLOB {
            cbData: ent_len,
            pbData: entropy.as_mut_ptr(),
        };
        let mut out_blob = CRYPT_INTEGER_BLOB::default();

        // SAFETY: les tampons d'entrée restent valides durant `CryptUnprotectData`.
        let res = unsafe {
            CryptUnprotectData(
                &in_blob,
                None,
                Some(&entropy_blob),
                None,
                None,
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out_blob,
            )
        };

        cipher.zeroize();
        entropy.zeroize();

        res.map_err(|err| CryptoError::DpapiError(format!("CryptUnprotectData a échoué: {err}")))?;

        if out_blob.pbData.is_null() {
            return Err(CryptoError::DpapiError(
                "CryptUnprotectData a retourné un pointeur nul".to_string(),
            ));
        }

        // SAFETY: `out_blob` a été alloué par Windows DPAPI avec `cbData` octets valides ;
        // on le zeroize avant `LocalFree`.
        let secret = unsafe {
            let slice = std::slice::from_raw_parts_mut(out_blob.pbData, out_blob.cbData as usize);
            let copied = SecretBytes::from_slice(slice);
            slice.zeroize();
            let _ = LocalFree(Some(HLOCAL(out_blob.pbData.cast::<c_void>())));
            copied
        };

        Ok(secret)
    }
}

/// Scelle la KEK d'un coffre avec un `LocalKeySealer` en liant le blob au `vault_id`.
pub fn seal_vault_kek<S: LocalKeySealer>(
    sealer: &S,
    vault_id: VaultId,
    kek: &Key256,
) -> CryptoResult<Vec<u8>> {
    sealer.seal(kek.as_bytes(), vault_id.as_uuid().as_bytes())
}

/// Descelle la KEK d'un coffre scellée pour un `vault_id` donné.
pub fn unseal_vault_kek<S: LocalKeySealer>(
    sealer: &S,
    vault_id: VaultId,
    blob: &[u8],
) -> CryptoResult<Key256> {
    let secret = sealer.unseal(blob, vault_id.as_uuid().as_bytes())?;
    Key256::try_from_slice(secret.as_bytes())
}
