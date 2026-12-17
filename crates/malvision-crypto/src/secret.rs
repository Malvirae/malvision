use std::fmt;

use rand::RngCore;
use rand::rngs::OsRng;
use subtle::ConstantTimeEq;
use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::error::{CryptoError, CryptoResult};

/// Tampon d'octets sensible effacé en mémoire lors du `Drop`.
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct SecretBytes(Vec<u8>);

impl SecretBytes {
    /// Encapsule un vecteur d'octets sensible.
    #[must_use]
    pub const fn new(bytes: Vec<u8>) -> Self {
        Self(bytes)
    }

    /// Copie une tranche d'octets sensible dans un `SecretBytes`.
    #[must_use]
    pub fn from_slice(slice: &[u8]) -> Self {
        Self(slice.to_vec())
    }

    /// Accède aux octets bruts du secret.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    /// Taille en octets.
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Indique si le secret est vide.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl fmt::Debug for SecretBytes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecretBytes([REDACTED])")
    }
}

impl PartialEq for SecretBytes {
    fn eq(&self, other: &Self) -> bool {
        self.0.as_slice().ct_eq(other.0.as_slice()).into()
    }
}

impl Eq for SecretBytes {}

impl From<Vec<u8>> for SecretBytes {
    fn from(value: Vec<u8>) -> Self {
        Self::new(value)
    }
}

impl AsRef<[u8]> for SecretBytes {
    fn as_ref(&self) -> &[u8] {
        self.as_bytes()
    }
}

/// Chaîne sensible effacée en mémoire lors du `Drop`.
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct SecretString(String);

impl SecretString {
    /// Encapsule une chaîne sensible existante.
    #[must_use]
    pub const fn new(value: String) -> Self {
        Self(value)
    }

    /// Expose le contenu en clair uniquement au moment strictement nécessaire.
    #[must_use]
    pub fn expose_secret(&self) -> &str {
        &self.0
    }

    /// Longueur en octets UTF-8.
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Indique si la chaîne secrète est vide.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl fmt::Debug for SecretString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecretString([REDACTED])")
    }
}

impl PartialEq for SecretString {
    fn eq(&self, other: &Self) -> bool {
        self.0.as_bytes().ct_eq(other.0.as_bytes()).into()
    }
}

impl Eq for SecretString {}

impl From<String> for SecretString {
    fn from(value: String) -> Self {
        Self::new(value)
    }
}

/// Clé symétrique de 256 bits (32 octets) effacée automatiquement au `Drop`.
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct Key256([u8; Self::LEN]);

impl Key256 {
    /// Longueur exacte de la clé en octets.
    pub const LEN: usize = 32;

    /// Génère une clé aléatoire de 256 bits via le CSPRNG du système (`OsRng`).
    #[must_use]
    pub fn generate() -> Self {
        let mut raw = [0u8; Self::LEN];
        OsRng.fill_bytes(&mut raw);
        Self(raw)
    }

    /// Construit une `Key256` depuis un tableau fixe de 32 octets.
    #[must_use]
    pub const fn from_bytes(bytes: [u8; Self::LEN]) -> Self {
        Self(bytes)
    }

    /// Construit une `Key256` depuis une tranche qui doit mesurer exactement 32 octets.
    pub fn try_from_slice(slice: &[u8]) -> CryptoResult<Self> {
        let arr: [u8; Self::LEN] = slice.try_into().map_err(|_| CryptoError::InvalidKey)?;
        Ok(Self(arr))
    }

    /// Accède aux 32 octets bruts de la clé.
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; Self::LEN] {
        &self.0
    }
}

impl fmt::Debug for Key256 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Key256([REDACTED])")
    }
}

impl PartialEq for Key256 {
    fn eq(&self, other: &Self) -> bool {
        self.0.ct_eq(&other.0).into()
    }
}

impl Eq for Key256 {}
