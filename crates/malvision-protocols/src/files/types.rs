use std::path::PathBuf;

use chrono::{DateTime, Utc};
use malvision_crypto::SecretString;
use serde::{Deserialize, Serialize};

use crate::ssh::{SshAuth, SshJumpConfig};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileTransferProtocol {
    Sftp,
    Ftps,
    Ftp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub is_symlink: bool,
    pub size: u64,
    pub modified_at: Option<DateTime<Utc>>,
    pub permissions: Option<String>,
}

#[derive(Debug, Clone)]
pub enum FileAuth {
    Ssh(SshAuth),
    Password(Option<SecretString>),
}

#[derive(Debug, Clone)]
pub struct FileConnectRequest {
    pub protocol: FileTransferProtocol,
    pub host: String,
    pub port: u16,
    pub username: String,
    pub auth: FileAuth,
    pub initial_remote_path: Option<String>,
    pub passive_mode: bool,
    pub accept_invalid_certs: bool,
    pub timeout_secs: u64,
    pub jump_host: Option<SshJumpConfig>,
    pub known_hosts_path: Option<PathBuf>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransferDirection {
    Upload,
    Download,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransferStatus {
    Queued,
    Running,
    Completed,
    Cancelled,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferProgressEvent {
    pub transfer_id: String,
    pub file_name: String,
    pub direction: TransferDirection,
    pub transferred_bytes: u64,
    pub total_bytes: Option<u64>,
    pub bytes_per_sec: u64,
    pub status: TransferStatus,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileLogLevel {
    Info,
    Warn,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileLogEntry {
    pub timestamp: DateTime<Utc>,
    pub level: FileLogLevel,
    pub message: String,
}

impl FileLogEntry {
    #[must_use]
    pub fn info(message: impl Into<String>) -> Self {
        Self {
            timestamp: Utc::now(),
            level: FileLogLevel::Info,
            message: message.into(),
        }
    }

    #[must_use]
    pub fn warn(message: impl Into<String>) -> Self {
        Self {
            timestamp: Utc::now(),
            level: FileLogLevel::Warn,
            message: message.into(),
        }
    }

    #[must_use]
    pub fn error(message: impl Into<String>) -> Self {
        Self {
            timestamp: Utc::now(),
            level: FileLogLevel::Error,
            message: message.into(),
        }
    }
}

/// Vérifie qu'un nom de fichier seul ne contient ni séparateur ni traversée de chemin.
#[must_use]
pub fn is_safe_filename(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && !name.contains('/')
        && !name.contains('\\')
        && !name.contains('\0')
}

/// Normalise un chemin POSIX distant en résolvant `.` et `..` sans jamais sortir de `/`.
#[must_use]
pub fn normalize_remote_path(raw: &str) -> String {
    let trimmed = raw.trim().replace('\\', "/");
    let mut stack: Vec<&str> = Vec::new();
    for part in trimmed.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                stack.pop();
            }
            seg => stack.push(seg),
        }
    }
    if stack.is_empty() {
        "/".to_string()
    } else {
        format!("/{}", stack.join("/"))
    }
}

/// Joint un chemin parent POSIX et un nom ou sous-chemin relatif en normalisant le résultat.
#[must_use]
pub fn join_remote_path(base: &str, child: &str) -> String {
    let clean_child = child.trim().replace('\\', "/");
    if clean_child.starts_with('/') {
        return normalize_remote_path(&clean_child);
    }
    let clean_base = normalize_remote_path(base);
    if clean_base == "/" {
        normalize_remote_path(&format!("/{clean_child}"))
    } else {
        normalize_remote_path(&format!("{clean_base}/{clean_child}"))
    }
}
