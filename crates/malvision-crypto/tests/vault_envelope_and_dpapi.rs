use malvision_core::{VaultId, VaultProtection};
use malvision_crypto::{
    CryptoError, KdfParams, SecretString, VaultKeyHeader, hash_password_argon2id, seal_vault_kek,
    unseal_vault_kek, verify_password_argon2id,
};

#[cfg(windows)]
use malvision_crypto::{LocalKeySealer, WindowsDpapiSealer};

#[test]
fn vault_envelope_full_lifecycle_preserves_data_key_across_password_changes() {
    let vault_id = VaultId::new();
    let kdf = KdfParams::fast_for_tests();
    let aad = b"conn:prod-db-01";
    let app_secret = b"MyUltraSecretDatabasePassword!99";

    // 1. Création sans mot de passe + chiffrement d'un secret applicatif
    let (mut header, key_v1) = VaultKeyHeader::create_unprotected(vault_id);
    assert_eq!(header.protection, VaultProtection::None);
    assert!(header.raw_dek_b64.is_some());
    let encrypted_secret = key_v1
        .encrypt_secret(app_secret, aad)
        .expect("encrypt secret");

    // 2. Activation d'un mot de passe maître (raw_dek_b64 disparaît)
    let pass1 = SecretString::new("PremierMotDePasse#1".to_string());
    let kek1 = header
        .enable_password(&key_v1, &pass1, kdf)
        .expect("enable password");
    assert_eq!(header.protection, VaultProtection::MasterPassword);
    assert!(header.raw_dek_b64.is_none());

    // Persistance simulée en JSON
    let json1 = serde_json::to_string(&header).expect("serialize header1");
    assert!(!json1.contains("raw_dek_b64"));
    let mut header: VaultKeyHeader = serde_json::from_str(&json1).expect("deserialize header1");

    // Déverrouillage libre refusé, mauvais mot de passe refusé
    assert_eq!(
        header.unlock_unprotected(),
        Err(CryptoError::InvalidMasterPassword)
    );
    let wrong_pass = SecretString::new("MauvaisMotDePasse".to_string());
    assert!(matches!(
        header.unlock_with_password(&wrong_pass),
        Err(CryptoError::InvalidMasterPassword)
    ));

    // Déverrouillage avec le bon mot de passe et via KEK cachée
    let unlocked1 = header.unlock_with_password(&pass1).expect("unlock pass1");
    assert_eq!(unlocked1.kek(), Some(&kek1));
    let key_from_kek1 = header
        .unlock_with_cached_kek(&kek1)
        .expect("unlock cached kek1");
    assert_eq!(&key_from_kek1, &key_v1);
    assert_eq!(
        key_from_kek1
            .decrypt_secret(&encrypted_secret, aad)
            .expect("decrypt with pass1")
            .as_bytes(),
        app_secret
    );

    // 3. Changement de mot de passe -> mauvais mot de passe actuel ou < 8 car. refusés
    let pass2 = SecretString::new("NouveauMotDePasse#2".to_string());
    let short_pass = SecretString::new("court1!".to_string());
    assert_eq!(
        header.change_password(&wrong_pass, &pass2, kdf),
        Err(CryptoError::InvalidMasterPassword)
    );
    assert_eq!(
        header.change_password(&pass1, &short_pass, kdf),
        Err(CryptoError::InvalidMasterPassword)
    );
    let kek2 = header
        .change_password(&pass1, &pass2, kdf)
        .expect("change password");
    assert_ne!(kek1, kek2);

    assert_eq!(
        header.unlock_with_cached_kek(&kek1),
        Err(CryptoError::InvalidMasterPassword)
    );
    assert!(matches!(
        header.unlock_with_password(&pass1),
        Err(CryptoError::InvalidMasterPassword)
    ));

    let unlocked2 = header.unlock_with_password(&pass2).expect("unlock pass2");
    assert_eq!(
        header
            .unlock_with_cached_kek(&kek2)
            .expect("unlock cached kek2"),
        key_v1
    );
    assert_eq!(
        unlocked2
            .vault_key()
            .decrypt_secret(&encrypted_secret, aad)
            .expect("decrypt original secret after password change")
            .as_bytes(),
        app_secret
    );

    // 4. Verrou Admin Argon2id salé sur l'en-tête
    let admin_pw = SecretString::new("AdminGuard#2026".to_string());
    let wrong_admin = SecretString::new("WrongAdmin#2026".to_string());
    let admin_hash = hash_password_argon2id(&admin_pw, kdf).expect("hash admin");
    assert!(verify_password_argon2id(&admin_pw, &admin_hash).expect("verify ok"));
    assert!(!verify_password_argon2id(&wrong_admin, &admin_hash).expect("verify bad"));
    header.set_admin_password_hash(admin_hash);
    assert!(header.has_admin_guard());
    assert!(
        header
            .verify_admin_password(&admin_pw)
            .expect("header admin ok")
    );
    assert!(
        !header
            .verify_admin_password(&wrong_admin)
            .expect("header admin bad")
    );
}

#[cfg(windows)]
#[test]
fn windows_dpapi_sealer_roundtrip_and_context_binding() {
    let vault_id = VaultId::new();
    let other_vault_id = VaultId::new();
    let sealer = WindowsDpapiSealer;

    let (_, unlocked) = VaultKeyHeader::create_with_password(
        vault_id,
        &SecretString::new("VaultSecret!2026".to_string()),
        KdfParams::fast_for_tests(),
    )
    .expect("create protected vault");
    let kek = unlocked.kek().expect("kek present");

    let sealed_blob = seal_vault_kek(&sealer, vault_id, kek).expect("DPAPI seal kek");
    assert!(!sealed_blob.is_empty());

    let unsealed_kek = unseal_vault_kek(&sealer, vault_id, &sealed_blob).expect("DPAPI unseal kek");
    assert_eq!(&unsealed_kek, kek);

    // Contexte (VaultId) différent -> rejet strict DPAPI
    assert!(matches!(
        unseal_vault_kek(&sealer, other_vault_id, &sealed_blob),
        Err(CryptoError::DpapiError(_))
    ));

    // Blob altéré -> rejet strict DPAPI
    let mut corrupted = sealed_blob.clone();
    let last = corrupted.len() - 1;
    corrupted[last] ^= 0xFF;
    assert!(matches!(
        unseal_vault_kek(&sealer, vault_id, &corrupted),
        Err(CryptoError::DpapiError(_))
    ));

    // Test direct du trait LocalKeySealer
    let raw_sealed = sealer
        .seal(b"arbitrary-secret", b"ctx-a")
        .expect("seal arbitrary");
    let raw_unsealed = sealer
        .unseal(&raw_sealed, b"ctx-a")
        .expect("unseal arbitrary");
    assert_eq!(raw_unsealed.as_bytes(), b"arbitrary-secret");
}
