use malvision_crypto::SecretString;

#[cfg(windows)]
const V1_DPAPI_ENTROPY: &[u8] = b"Malvision::Credentials::v1::DPAPI";

#[cfg(windows)]
pub(crate) fn decrypt_v1_secret(blob: &[u8]) -> Result<SecretString, ()> {
    use windows::Win32::Foundation::{HLOCAL, LocalFree};
    use windows::Win32::Security::Cryptography::{
        CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptUnprotectData,
    };
    use zeroize::Zeroize;

    let input = CRYPT_INTEGER_BLOB {
        cbData: u32::try_from(blob.len()).map_err(|_| ())?,
        pbData: blob.as_ptr().cast_mut(),
    };
    let entropy = CRYPT_INTEGER_BLOB {
        cbData: u32::try_from(V1_DPAPI_ENTROPY.len()).map_err(|_| ())?,
        pbData: V1_DPAPI_ENTROPY.as_ptr().cast_mut(),
    };
    let mut output = CRYPT_INTEGER_BLOB::default();

    // SAFETY: Valid input/entropy pointers; output buffer is zeroized and freed via LocalFree.
    let ok = unsafe {
        CryptUnprotectData(
            &input,
            None,
            Some(&entropy),
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut output,
        )
    };
    if ok.is_err() || output.pbData.is_null() {
        return Err(());
    }

    // SAFETY: CryptUnprotectData allocated `cbData` bytes at `pbData`.
    let slice = unsafe { std::slice::from_raw_parts_mut(output.pbData, output.cbData as usize) };
    let result = std::str::from_utf8(slice)
        .map(|s| SecretString::new(s.to_string()))
        .map_err(|_| ());
    slice.zeroize();
    // SAFETY: LocalFree releases memory allocated by CryptUnprotectData.
    unsafe {
        let _ = LocalFree(Some(HLOCAL(output.pbData.cast())));
    }
    result
}

#[cfg(not(windows))]
pub(crate) fn decrypt_v1_secret(_blob: &[u8]) -> Result<SecretString, ()> {
    Err(())
}
