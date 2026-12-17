use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use russh::keys::{HashAlg, PublicKey};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::ProtocolResult;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KnownHostEntry {
    pub host_port: String,
    pub algorithm: String,
    pub fingerprint_sha256: String,
    pub key_base64: String,
    pub trusted_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HostKeyCheck {
    Trusted,
    Unknown {
        algorithm: String,
        fingerprint_sha256: String,
        key_base64: String,
    },
    Mismatch {
        expected_fingerprint: String,
        actual_fingerprint: String,
        algorithm: String,
        key_base64: String,
    },
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct KnownHostsFile {
    #[serde(default = "default_version")]
    version: u8,
    #[serde(default)]
    entries: BTreeMap<String, KnownHostEntry>,
}

const fn default_version() -> u8 {
    1
}

/// Stockage JSON TOFU (`known_hosts.json`) isolé dans `%LOCALAPPDATA%\MalvisionV2\`.
#[derive(Debug, Clone)]
pub struct KnownHostsStore {
    path: PathBuf,
}

impl KnownHostsStore {
    #[must_use]
    pub fn default_path() -> PathBuf {
        if let Some(local) = std::env::var_os("LOCALAPPDATA")
            && !local.is_empty()
        {
            return PathBuf::from(local)
                .join("MalvisionV2")
                .join("known_hosts.json");
        }
        if let Some(home) = std::env::var_os("HOME")
            && !home.is_empty()
        {
            return PathBuf::from(home)
                .join(".local/share/MalvisionV2")
                .join("known_hosts.json");
        }
        PathBuf::from("known_hosts.json")
    }

    #[must_use]
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    #[must_use]
    pub fn host_key(host: &str, port: u16) -> String {
        if host.contains(':') {
            format!("[{host}]:{port}")
        } else {
            format!("{host}:{port}")
        }
    }

    #[must_use]
    pub fn extract_public_key_info(pk: &PublicKey) -> (String, String, String) {
        let algorithm = pk.algorithm().as_str().to_string();
        let fingerprint = pk.fingerprint(HashAlg::Sha256).to_string();
        let key_base64 = pk
            .to_openssh()
            .ok()
            .and_then(|s| s.split_whitespace().nth(1).map(ToString::to_string))
            .unwrap_or_default();
        (algorithm, fingerprint, key_base64)
    }

    pub fn check_host_key(&self, host: &str, port: u16, pk: &PublicKey) -> HostKeyCheck {
        let (algorithm, actual_fp, key_base64) = Self::extract_public_key_info(pk);
        let key = Self::host_key(host, port);
        let entries = self.read_file().entries;

        let Some(existing) = entries.get(&key) else {
            return HostKeyCheck::Unknown {
                algorithm,
                fingerprint_sha256: actual_fp,
                key_base64,
            };
        };

        if existing.fingerprint_sha256 == actual_fp && existing.key_base64 == key_base64 {
            HostKeyCheck::Trusted
        } else {
            HostKeyCheck::Mismatch {
                expected_fingerprint: existing.fingerprint_sha256.clone(),
                actual_fingerprint: actual_fp,
                algorithm,
                key_base64,
            }
        }
    }

    pub fn trust_host_key(
        &self,
        host: &str,
        port: u16,
        algorithm: String,
        fingerprint_sha256: String,
        key_base64: String,
    ) -> ProtocolResult<()> {
        let mut data = self.read_file();
        let key = Self::host_key(host, port);
        data.entries.insert(
            key.clone(),
            KnownHostEntry {
                host_port: key,
                algorithm,
                fingerprint_sha256,
                key_base64,
                trusted_at: Utc::now(),
            },
        );
        self.write_file_atomic(&data)
    }

    #[must_use]
    pub fn list_entries(&self) -> Vec<KnownHostEntry> {
        self.read_file().entries.into_values().collect()
    }

    fn read_file(&self) -> KnownHostsFile {
        if !self.path.exists() {
            return KnownHostsFile::default();
        }
        let Ok(raw) = fs::read(&self.path) else {
            return KnownHostsFile::default();
        };
        serde_json::from_slice::<KnownHostsFile>(&raw).unwrap_or_default()
    }

    fn write_file_atomic(&self, data: &KnownHostsFile) -> ProtocolResult<()> {
        let bytes = serde_json::to_vec_pretty(data)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        atomic_write(&self.path, &bytes)
    }
}

fn atomic_write(dest: &Path, bytes: &[u8]) -> ProtocolResult<()> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = dest.with_extension(format!("tmp.{}", Uuid::now_v7()));
    let res = (|| -> ProtocolResult<()> {
        let mut file = File::create(&tmp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        if dest.exists() {
            let _ = fs::remove_file(dest);
        }
        fs::rename(&tmp, dest)?;
        Ok(())
    })();
    if res.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    res
}
