use malvision_crypto::{
    AEAD_FORMAT_VERSION, CryptoError, KdfParams, Key256, PublicKey, SecretBytes, SecretString,
    Signature, decrypt_aead, derive_kek, encrypt_aead, generate_salt, generate_signing_keypair,
    sha256_bytes, sha256_file, sign_bytes, verify_signature,
};

#[test]
fn secret_types_redact_debug_and_compare_in_constant_time() {
    let s1 = SecretString::new("SuperSecret!2026".to_string());
    let s2 = SecretString::new("SuperSecret!2026".to_string());
    let s3 = SecretString::new("OtherSecret!2026".to_string());

    let dbg_str = format!("{s1:?}");
    assert!(!dbg_str.contains("SuperSecret"));
    assert!(dbg_str.contains("REDACTED"));
    assert_eq!(s1, s2);
    assert_ne!(s1, s3);

    let b1 = SecretBytes::from_slice(b"raw-private-key-bytes");
    let b2 = SecretBytes::from_slice(b"raw-private-key-bytes");
    let b3 = SecretBytes::from_slice(b"raw-private-key-other");
    let dbg_bytes = format!("{b1:?}");
    assert!(!dbg_bytes.contains("raw-private"));
    assert!(dbg_bytes.contains("REDACTED"));
    assert_eq!(b1, b2);
    assert_ne!(b1, b3);

    let k1 = Key256::from_bytes([0x42; 32]);
    let k2 = Key256::from_bytes([0x42; 32]);
    let k3 = Key256::from_bytes([0x43; 32]);
    let dbg_key = format!("{k1:?}");
    assert!(dbg_key.contains("REDACTED"));
    assert_eq!(k1, k2);
    assert_ne!(k1, k3);
    assert!(matches!(
        Key256::try_from_slice(&[1, 2, 3]),
        Err(CryptoError::InvalidKey)
    ));
}

#[test]
fn aead_roundtrip_tamper_aad_and_version_checks() {
    let key = Key256::generate();
    let aad = b"vault:123|conn:456";
    let plaintext = "P@ssw0rd-Très-Long-Et-Sensible".as_bytes();

    let blob = encrypt_aead(&key, plaintext, aad).expect("encrypt AEAD");
    assert_eq!(blob[0], AEAD_FORMAT_VERSION);

    let decrypted = decrypt_aead(&key, &blob, aad).expect("decrypt AEAD");
    assert_eq!(decrypted.as_bytes(), plaintext);

    // Plaintext vide supporté
    let empty_blob = encrypt_aead(&key, b"", aad).expect("encrypt empty");
    let empty_dec = decrypt_aead(&key, &empty_blob, aad).expect("decrypt empty");
    assert!(empty_dec.is_empty());

    // Altération d'un bit du ciphertext/tag -> échec
    let mut tampered = blob.clone();
    let last = tampered.len() - 1;
    tampered[last] ^= 0x01;
    assert_eq!(
        decrypt_aead(&key, &tampered, aad),
        Err(CryptoError::DecryptionFailed)
    );

    // Changement d'AAD -> échec
    assert_eq!(
        decrypt_aead(&key, &blob, b"vault:999|conn:456"),
        Err(CryptoError::DecryptionFailed)
    );

    // Version inconnue -> rejet explicite
    let mut bad_ver = blob.clone();
    bad_ver[0] = 0x02;
    assert_eq!(
        decrypt_aead(&key, &bad_ver, aad),
        Err(CryptoError::UnsupportedVersion(0x02))
    );

    // Blob tronqué ou vide -> InvalidFormat
    assert_eq!(
        decrypt_aead(&key, &[], aad),
        Err(CryptoError::InvalidFormat)
    );
    assert_eq!(
        decrypt_aead(&key, &[AEAD_FORMAT_VERSION, 1, 2, 3], aad),
        Err(CryptoError::InvalidFormat)
    );
}

#[test]
fn kdf_derivation_determinism_and_parameter_validation() {
    let params = KdfParams::fast_for_tests();
    let pwd = SecretString::new("MasterPassphrase#2026".to_string());
    let salt1 = generate_salt();
    let salt2 = generate_salt();
    assert_ne!(salt1, salt2);

    let k1a = derive_kek(&pwd, &salt1, &params).expect("derive k1a");
    let k1b = derive_kek(&pwd, &salt1, &params).expect("derive k1b");
    let k2 = derive_kek(&pwd, &salt2, &params).expect("derive k2");
    assert_eq!(k1a, k1b);
    assert_ne!(k1a, k2);

    let bad_params = KdfParams {
        memory_kib: 8,
        iterations: 1,
        parallelism: 4,
    };
    assert!(matches!(
        derive_kek(&pwd, &salt1, &bad_params),
        Err(CryptoError::KdfError(_))
    ));
}

#[test]
fn ed25519_signing_and_streaming_sha256() {
    let kp = generate_signing_keypair();
    let pk = kp.public_key();
    let msg = b"Malvision v2.0.0 release manifest payload";
    let sig = sign_bytes(&kp, msg);

    assert!(verify_signature(&pk, msg, &sig).is_ok());

    // Round-trip encodages PublicKey & Signature
    let pk_hex = PublicKey::from_hex(&pk.to_hex()).expect("pk hex");
    let pk_b64: PublicKey =
        serde_json::from_str(&serde_json::to_string(&pk).expect("ser pk")).expect("de pk");
    assert_eq!(pk_hex, pk);
    assert_eq!(pk_b64, pk);

    let sig_hex = Signature::from_hex(&sig.to_hex()).expect("sig hex");
    let sig_b64: Signature =
        serde_json::from_str(&serde_json::to_string(&sig).expect("ser sig")).expect("de sig");
    assert_eq!(sig_hex, sig);
    assert_eq!(sig_b64, sig);

    // Altération message -> SignatureInvalid
    let mut bad_msg = msg.to_vec();
    bad_msg[0] ^= 0xFF;
    assert_eq!(
        verify_signature(&pk, &bad_msg, &sig),
        Err(CryptoError::SignatureInvalid)
    );

    // Altération signature -> SignatureInvalid
    let mut sig_bytes = *sig.as_bytes();
    sig_bytes[10] ^= 0x80;
    let bad_sig = Signature::from_bytes(sig_bytes);
    assert_eq!(
        verify_signature(&pk, msg, &bad_sig),
        Err(CryptoError::SignatureInvalid)
    );

    // Vecteur SHA-256 standard + fichier multi-blocs (> 64 KiB)
    assert_eq!(
        sha256_bytes(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );

    let tmp_path = std::env::temp_dir().join(format!(
        "malvision_v2_sha256_test_{}.bin",
        std::process::id()
    ));
    let payload = vec![0xA5u8; 150 * 1024];
    std::fs::write(&tmp_path, &payload).expect("write temp file");
    let file_hash = sha256_file(&tmp_path).expect("sha256_file");
    let _ = std::fs::remove_file(&tmp_path);
    assert_eq!(file_hash, sha256_bytes(&payload));
}
