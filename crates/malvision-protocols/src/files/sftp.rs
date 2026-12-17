use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use russh::Disconnect;
use russh::client::Handle;
use russh_sftp::client::SftpSession;
use tokio::sync::{Mutex as AsyncMutex, mpsc, watch};

use crate::error::{ProtocolError, ProtocolResult};
use crate::files::backend::RemoteFileBackend;
use crate::files::ftp_parser::sort_entries;
use crate::files::sftp_transfer::{
    format_unix_mode, sftp_download_file, sftp_read_text_file, sftp_upload_file,
    sftp_write_text_file,
};
use crate::files::types::{
    FileAuth, FileConnectRequest, FileEntry, FileLogEntry, FileTransferProtocol,
    TransferProgressEvent, join_remote_path, normalize_remote_path,
};
use crate::ssh::client::establish_authenticated_session;
use crate::ssh::handler::{MalvisionSshHandler, PendingHostKeySlot};
use crate::ssh::known_hosts::KnownHostsStore;
use crate::ssh::{SshAuth, SshConnectRequest, SshEvent};

type SftpSshHandles = (
    Handle<MalvisionSshHandler>,
    Option<Handle<MalvisionSshHandler>>,
);

pub struct SftpBackend {
    sftp: Arc<SftpSession>,
    handles: AsyncMutex<Option<SftpSshHandles>>,
    initial_dir: String,
    log_tx: mpsc::UnboundedSender<FileLogEntry>,
}

impl SftpBackend {
    pub async fn connect(
        req: &FileConnectRequest,
        ssh_event_tx: mpsc::UnboundedSender<SshEvent>,
        pending_decision: PendingHostKeySlot,
        cancel_rx: watch::Receiver<bool>,
        log_tx: mpsc::UnboundedSender<FileLogEntry>,
    ) -> ProtocolResult<Self> {
        let auth = match &req.auth {
            FileAuth::Ssh(a) => a.clone(),
            FileAuth::Password(pw) => SshAuth::Auto {
                password: pw.clone(),
                key_pem: None,
                key_path: None,
                passphrase: None,
            },
        };

        let _ = log_tx.send(FileLogEntry::info(format!(
            "Connexion SFTP vers {}:{} (utilisateur {})…",
            req.host, req.port, req.username
        )));

        let known_hosts = KnownHostsStore::new(
            req.known_hosts_path
                .clone()
                .unwrap_or_else(KnownHostsStore::default_path),
        );
        let remote_forwards = Arc::new(Mutex::new(HashMap::new()));
        let handler = MalvisionSshHandler {
            host: req.host.clone(),
            port: req.port,
            known_hosts: known_hosts.clone(),
            event_tx: ssh_event_tx.clone(),
            pending_decision: Arc::clone(&pending_decision),
            remote_forwards,
            cancel_rx: cancel_rx.clone(),
        };

        let ssh_req = SshConnectRequest {
            host: req.host.clone(),
            port: req.port,
            username: req.username.clone(),
            auth,
            jump_host: req.jump_host.clone(),
            port_forwards: Vec::new(),
            startup_command: None,
            cols: 80,
            rows: 24,
            known_hosts_path: req.known_hosts_path.clone(),
            connect_timeout_secs: req.timeout_secs.max(5),
        };

        let (ssh_handle, jump_handle) = establish_authenticated_session(
            &ssh_req,
            handler,
            known_hosts,
            ssh_event_tx,
            pending_decision,
            cancel_rx,
        )
        .await?;

        let channel = ssh_handle
            .channel_open_session()
            .await
            .map_err(|e| ProtocolError::FileTransfer(format!("ouverture canal SSH : {e}")))?;
        channel
            .request_subsystem(true, "sftp")
            .await
            .map_err(|e| ProtocolError::FileTransfer(format!("sous-système SFTP refusé : {e}")))?;

        let sftp = SftpSession::new(channel.into_stream())
            .await
            .map_err(|e| ProtocolError::FileTransfer(format!("initialisation SFTP : {e}")))?;

        let target_initial = req
            .initial_remote_path
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(".");
        let initial_dir = sftp
            .canonicalize(target_initial)
            .await
            .map(|p| normalize_remote_path(&p))
            .unwrap_or_else(|_| "/".to_string());

        let _ = log_tx.send(FileLogEntry::info(format!(
            "SFTP connecté — répertoire courant : {initial_dir}"
        )));

        Ok(Self {
            sftp: Arc::new(sftp),
            handles: AsyncMutex::new(Some((ssh_handle, jump_handle))),
            initial_dir,
            log_tx,
        })
    }
}

#[async_trait]
impl RemoteFileBackend for SftpBackend {
    fn protocol(&self) -> FileTransferProtocol {
        FileTransferProtocol::Sftp
    }

    fn is_encrypted(&self) -> bool {
        true
    }

    async fn pwd(&self) -> ProtocolResult<String> {
        Ok(self.initial_dir.clone())
    }

    async fn list_dir(&self, path: &str) -> ProtocolResult<Vec<FileEntry>> {
        let norm = normalize_remote_path(path);
        let dir = self
            .sftp
            .read_dir(norm.as_str())
            .await
            .map_err(|e| ProtocolError::FileTransfer(format!("listage {norm} : {e}")))?;

        let mut entries = Vec::new();
        for item in dir {
            let name = item.file_name();
            if name == "." || name == ".." {
                continue;
            }
            let meta = item.metadata();
            let ft = item.file_type();
            let is_dir = ft.is_dir();
            let is_symlink = ft.is_symlink();
            let size = if is_dir { 0 } else { meta.size.unwrap_or(0) };
            let modified_at = meta
                .mtime
                .and_then(|sec| DateTime::<Utc>::from_timestamp(i64::from(sec), 0));
            let permissions = meta.permissions.map(format_unix_mode);
            entries.push(FileEntry {
                path: join_remote_path(&norm, &name),
                name,
                is_dir,
                is_symlink,
                size,
                modified_at,
                permissions,
            });
        }
        sort_entries(&mut entries);
        Ok(entries)
    }

    async fn mkdir(&self, path: &str) -> ProtocolResult<()> {
        let norm = normalize_remote_path(path);
        let _ = self
            .log_tx
            .send(FileLogEntry::info(format!("MKDIR {norm}")));
        self.sftp
            .create_dir(norm)
            .await
            .map_err(|e| ProtocolError::FileTransfer(e.to_string()))
    }

    async fn rename(&self, from: &str, to: &str) -> ProtocolResult<()> {
        let src = normalize_remote_path(from);
        let dst = normalize_remote_path(to);
        let _ = self
            .log_tx
            .send(FileLogEntry::info(format!("RENAME {src} -> {dst}")));
        self.sftp
            .rename(src, dst)
            .await
            .map_err(|e| ProtocolError::FileTransfer(e.to_string()))
    }

    async fn delete_file(&self, path: &str) -> ProtocolResult<()> {
        let norm = normalize_remote_path(path);
        let _ = self.log_tx.send(FileLogEntry::info(format!("RM {norm}")));
        self.sftp
            .remove_file(norm)
            .await
            .map_err(|e| ProtocolError::FileTransfer(e.to_string()))
    }

    async fn delete_dir_recursive(&self, path: &str) -> ProtocolResult<()> {
        let root = normalize_remote_path(path);
        if root == "/" {
            return Err(ProtocolError::FileTransfer(
                "refus de supprimer la racine '/'".into(),
            ));
        }

        let mut stack: Vec<(String, bool)> = vec![(root.clone(), false)];
        while let Some((dir_path, visited)) = stack.pop() {
            if visited {
                self.sftp
                    .remove_dir(&dir_path)
                    .await
                    .map_err(|e| ProtocolError::FileTransfer(e.to_string()))?;
                continue;
            }
            stack.push((dir_path.clone(), true));
            let children = self.list_dir(&dir_path).await?;
            for child in children {
                if child.is_dir && !child.is_symlink {
                    stack.push((child.path, false));
                } else {
                    self.sftp
                        .remove_file(&child.path)
                        .await
                        .map_err(|e| ProtocolError::FileTransfer(e.to_string()))?;
                }
            }
        }
        let _ = self
            .log_tx
            .send(FileLogEntry::info(format!("RMDIR {root}")));
        Ok(())
    }

    async fn download_file(
        &self,
        transfer_id: String,
        remote_path: &str,
        local_path: &Path,
        progress_tx: mpsc::UnboundedSender<TransferProgressEvent>,
        cancel: Arc<AtomicBool>,
    ) -> ProtocolResult<u64> {
        sftp_download_file(
            &self.sftp,
            &self.log_tx,
            transfer_id,
            remote_path,
            local_path,
            progress_tx,
            cancel,
        )
        .await
    }

    async fn upload_file(
        &self,
        transfer_id: String,
        local_path: &Path,
        remote_path: &str,
        progress_tx: mpsc::UnboundedSender<TransferProgressEvent>,
        cancel: Arc<AtomicBool>,
    ) -> ProtocolResult<u64> {
        sftp_upload_file(
            &self.sftp,
            &self.log_tx,
            transfer_id,
            local_path,
            remote_path,
            progress_tx,
            cancel,
        )
        .await
    }

    async fn read_text_file(&self, remote_path: &str, max_bytes: usize) -> ProtocolResult<String> {
        sftp_read_text_file(&self.sftp, remote_path, max_bytes).await
    }

    async fn write_text_file(&self, remote_path: &str, content: &str) -> ProtocolResult<()> {
        sftp_write_text_file(&self.sftp, &self.log_tx, remote_path, content).await
    }

    async fn disconnect(&self) -> ProtocolResult<()> {
        let _ = self.sftp.close().await;
        if let Some((ssh, jump)) = self.handles.lock().await.take() {
            let _ = ssh.disconnect(Disconnect::ByApplication, "", "fr").await;
            if let Some(j) = jump {
                let _ = j.disconnect(Disconnect::ByApplication, "", "fr").await;
            }
        }
        Ok(())
    }
}
