use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use async_trait::async_trait;
use tokio::net::TcpStream;
use tokio::sync::{Mutex, mpsc};

use crate::error::{ProtocolError, ProtocolResult};
use crate::files::backend::RemoteFileBackend;
use crate::files::ftp_conn::FtpControlConn;
use crate::files::ftp_parser::{parse_list_listing, parse_mlsd_listing, parse_pwd_response};
use crate::files::ftp_tls::{FtpStream, build_tls_connector, server_name_for_host};
use crate::files::ftp_transfer::{
    ftp_download_file, ftp_read_text_file, ftp_upload_file, ftp_write_text_file, read_all_text,
};
use crate::files::types::{
    FileAuth, FileConnectRequest, FileEntry, FileLogEntry, FileTransferProtocol,
    TransferProgressEvent, normalize_remote_path,
};

pub struct FtpBackend {
    conn: Mutex<FtpControlConn>,
    protocol: FileTransferProtocol,
    encrypted: bool,
    passive_mode: bool,
    supports_mlsd: AtomicBool,
    log_tx: mpsc::UnboundedSender<FileLogEntry>,
}

impl FtpBackend {
    pub async fn connect(
        req: &FileConnectRequest,
        log_tx: mpsc::UnboundedSender<FileLogEntry>,
    ) -> ProtocolResult<Self> {
        let timeout = Duration::from_secs(req.timeout_secs.max(5));
        let implicit_tls = req.protocol == FileTransferProtocol::Ftps && req.port == 990;
        let explicit_tls = req.protocol == FileTransferProtocol::Ftps && req.port != 990;

        let _ = log_tx.send(FileLogEntry::info(format!(
            "Connexion {} vers {}:{}…",
            if req.protocol == FileTransferProtocol::Ftps {
                "FTPS (TLS)"
            } else {
                "FTP"
            },
            req.host,
            req.port
        )));

        let tcp = tokio::time::timeout(timeout, TcpStream::connect((req.host.as_str(), req.port)))
            .await
            .map_err(|_| {
                ProtocolError::Timeout(format!(
                    "délai dépassé lors de la connexion à {}:{}",
                    req.host, req.port
                ))
            })?
            .map_err(|e| ProtocolError::ConnectionFailed(e.to_string()))?;
        let _ = tcp.set_nodelay(true);

        let tls_connector = if implicit_tls || explicit_tls {
            let connector = build_tls_connector(req.accept_invalid_certs);
            let _ = server_name_for_host(&req.host)?;
            Some(connector)
        } else {
            None
        };

        let mut stream = FtpStream::Plain(tcp);
        if implicit_tls && let Some(ref connector) = tls_connector {
            stream = stream.upgrade_tls(connector, &req.host).await?;
        }

        let mut ctrl = FtpControlConn {
            stream,
            read_buf: Vec::with_capacity(1024),
            host: req.host.clone(),
            timeout,
            tls_connector,
            protect_data: implicit_tls,
            log_tx: log_tx.clone(),
        };

        let banner = ctrl.read_reply().await?;
        if banner.code >= 400 {
            return Err(ProtocolError::ConnectionFailed(banner.summary()));
        }

        if explicit_tls {
            let r_auth = ctrl.send_command("AUTH TLS").await?;
            if r_auth.code != 234 {
                return Err(ProtocolError::ConnectionFailed(format!(
                    "AUTH TLS refusé : {}",
                    r_auth.summary()
                )));
            }
            ctrl.upgrade_tls().await?;
        }

        let r_user = ctrl.send_command(&format!("USER {}", req.username)).await?;
        if r_user.code == 331 || r_user.code == 332 {
            let secret = match &req.auth {
                FileAuth::Password(Some(pw)) => pw.expose_secret().to_string(),
                _ => String::new(),
            };
            let r_pass = ctrl.send_secret_pass(&secret).await?;
            if r_pass.code == 421 {
                return Err(ProtocolError::ConnectionFailed(r_pass.summary()));
            }
            if r_pass.code >= 400 {
                return Err(ProtocolError::AuthFailed(r_pass.summary()));
            }
        } else if r_user.code == 421 {
            return Err(ProtocolError::ConnectionFailed(r_user.summary()));
        } else if r_user.code >= 400 {
            return Err(ProtocolError::AuthFailed(r_user.summary()));
        }

        if implicit_tls || explicit_tls {
            let _ = ctrl.send_command("PBSZ 0").await;
            if let Ok(r_prot) = ctrl.send_command("PROT P").await
                && r_prot.code < 300
            {
                ctrl.protect_data = true;
            }
        }

        let _ = ctrl.send_command("OPTS UTF8 ON").await;
        let _ = ctrl.send_command("TYPE I").await;

        if let Some(init_path) = req
            .initial_remote_path
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let _ = ctrl.send_command(&format!("CWD {init_path}")).await;
        }

        Ok(Self {
            conn: Mutex::new(ctrl),
            protocol: req.protocol,
            encrypted: implicit_tls || explicit_tls,
            passive_mode: req.passive_mode,
            supports_mlsd: AtomicBool::new(true),
            log_tx,
        })
    }
}

#[async_trait]
impl RemoteFileBackend for FtpBackend {
    fn protocol(&self) -> FileTransferProtocol {
        self.protocol
    }

    fn is_encrypted(&self) -> bool {
        self.encrypted
    }

    async fn pwd(&self) -> ProtocolResult<String> {
        let mut guard = self.conn.lock().await;
        let reply = guard.send_command("PWD").await?;
        if reply.code >= 400 {
            return Err(ProtocolError::FileTransfer(reply.summary()));
        }
        Ok(parse_pwd_response(reply.last_line())
            .map(|p| normalize_remote_path(&p))
            .unwrap_or_else(|| "/".to_string()))
    }

    async fn list_dir(&self, path: &str) -> ProtocolResult<Vec<FileEntry>> {
        let norm = normalize_remote_path(path);
        let mut guard = self.conn.lock().await;
        let r_cwd = guard.send_command(&format!("CWD {norm}")).await?;
        if r_cwd.code >= 400 {
            return Err(ProtocolError::FileTransfer(r_cwd.summary()));
        }

        if self.supports_mlsd.load(Ordering::Relaxed) {
            match guard.open_data_connection(self.passive_mode, "MLSD").await {
                Ok(mut data_stream) => {
                    let raw = read_all_text(&mut data_stream, guard.timeout).await?;
                    drop(data_stream);
                    let r_done = guard.read_reply().await?;
                    if r_done.code >= 400 {
                        return Err(ProtocolError::FileTransfer(r_done.summary()));
                    }
                    return Ok(parse_mlsd_listing(&raw, &norm));
                }
                Err(_) => {
                    self.supports_mlsd.store(false, Ordering::Relaxed);
                    let _ = guard
                        .log_tx
                        .send(FileLogEntry::warn("MLSD non supporté, bascule sur LIST"));
                }
            }
        }

        let mut data_stream = guard
            .open_data_connection(self.passive_mode, "LIST")
            .await?;
        let raw = read_all_text(&mut data_stream, guard.timeout).await?;
        drop(data_stream);
        let r_done = guard.read_reply().await?;
        if r_done.code >= 400 {
            return Err(ProtocolError::FileTransfer(r_done.summary()));
        }
        Ok(parse_list_listing(&raw, &norm))
    }

    async fn mkdir(&self, path: &str) -> ProtocolResult<()> {
        let norm = normalize_remote_path(path);
        let mut guard = self.conn.lock().await;
        let reply = guard.send_command(&format!("MKD {norm}")).await?;
        if reply.code >= 400 {
            return Err(ProtocolError::FileTransfer(reply.summary()));
        }
        Ok(())
    }

    async fn rename(&self, from: &str, to: &str) -> ProtocolResult<()> {
        let src = normalize_remote_path(from);
        let dst = normalize_remote_path(to);
        let mut guard = self.conn.lock().await;
        let r1 = guard.send_command(&format!("RNFR {src}")).await?;
        if r1.code >= 400 {
            return Err(ProtocolError::FileTransfer(r1.summary()));
        }
        let r2 = guard.send_command(&format!("RNTO {dst}")).await?;
        if r2.code >= 400 {
            return Err(ProtocolError::FileTransfer(r2.summary()));
        }
        Ok(())
    }

    async fn delete_file(&self, path: &str) -> ProtocolResult<()> {
        let norm = normalize_remote_path(path);
        let mut guard = self.conn.lock().await;
        let reply = guard.send_command(&format!("DELE {norm}")).await?;
        if reply.code >= 400 {
            return Err(ProtocolError::FileTransfer(reply.summary()));
        }
        Ok(())
    }

    async fn delete_dir_recursive(&self, path: &str) -> ProtocolResult<()> {
        let root = normalize_remote_path(path);
        if root == "/" {
            return Err(ProtocolError::FileTransfer(
                "refus de supprimer la racine '/'".into(),
            ));
        }
        let mut stack: Vec<(String, bool)> = vec![(root, false)];
        while let Some((dir_path, visited)) = stack.pop() {
            if visited {
                let mut guard = self.conn.lock().await;
                let reply = guard.send_command(&format!("RMD {dir_path}")).await?;
                if reply.code >= 400 {
                    return Err(ProtocolError::FileTransfer(reply.summary()));
                }
                continue;
            }
            stack.push((dir_path.clone(), true));
            let children = self.list_dir(&dir_path).await?;
            for child in children {
                if child.is_dir && !child.is_symlink {
                    stack.push((child.path, false));
                } else {
                    self.delete_file(&child.path).await?;
                }
            }
        }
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
        let mut guard = self.conn.lock().await;
        ftp_download_file(
            &mut guard,
            self.passive_mode,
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
        let mut guard = self.conn.lock().await;
        ftp_upload_file(
            &mut guard,
            self.passive_mode,
            transfer_id,
            local_path,
            remote_path,
            progress_tx,
            cancel,
        )
        .await
    }

    async fn read_text_file(&self, remote_path: &str, max_bytes: usize) -> ProtocolResult<String> {
        let mut guard = self.conn.lock().await;
        ftp_read_text_file(&mut guard, self.passive_mode, remote_path, max_bytes).await
    }

    async fn write_text_file(&self, remote_path: &str, content: &str) -> ProtocolResult<()> {
        let mut guard = self.conn.lock().await;
        ftp_write_text_file(
            &mut guard,
            self.passive_mode,
            &self.log_tx,
            remote_path,
            content,
        )
        .await
    }

    async fn disconnect(&self) -> ProtocolResult<()> {
        let mut guard = self.conn.lock().await;
        let _ = guard.send_command("QUIT").await;
        Ok(())
    }
}
