use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc;
use tokio_rustls::TlsConnector;
use zeroize::Zeroize;

use crate::error::{ProtocolError, ProtocolResult};
use crate::files::ftp_parser::{parse_epsv_response, parse_pasv_response};
use crate::files::ftp_tls::FtpStream;
use crate::files::types::FileLogEntry;

pub struct FtpReply {
    pub code: u16,
    pub lines: Vec<String>,
}

impl FtpReply {
    pub fn last_line(&self) -> &str {
        self.lines.last().map(String::as_str).unwrap_or_default()
    }

    pub fn summary(&self) -> String {
        self.lines.join(" | ")
    }
}

pub struct FtpControlConn {
    pub stream: FtpStream,
    pub read_buf: Vec<u8>,
    pub host: String,
    pub timeout: Duration,
    pub tls_connector: Option<TlsConnector>,
    pub protect_data: bool,
    pub log_tx: mpsc::UnboundedSender<FileLogEntry>,
}

impl FtpControlConn {
    pub async fn read_line(&mut self) -> ProtocolResult<String> {
        let mut tmp = [0u8; 2048];
        loop {
            if let Some(pos) = self.read_buf.iter().position(|&b| b == b'\n') {
                let raw: Vec<u8> = self.read_buf.drain(..=pos).collect();
                let line = String::from_utf8_lossy(&raw)
                    .trim_end_matches(['\r', '\n'])
                    .to_string();
                return Ok(line);
            }
            let n = tokio::time::timeout(self.timeout, self.stream.read(&mut tmp))
                .await
                .map_err(|_| ProtocolError::Timeout("délai de lecture FTP dépassé".into()))?
                .map_err(ProtocolError::Io)?;
            if n == 0 {
                return Err(ProtocolError::ChannelClosed(
                    "connexion de contrôle FTP fermée par le serveur".into(),
                ));
            }
            self.read_buf.extend_from_slice(&tmp[..n]);
        }
    }

    pub async fn read_reply(&mut self) -> ProtocolResult<FtpReply> {
        let first = self.read_line().await?;
        let code = parse_reply_code(&first).ok_or_else(|| {
            ProtocolError::FileTransfer(format!("réponse FTP invalide : {first}"))
        })?;
        let mut lines = vec![first.clone()];

        if first.len() >= 4 && first.as_bytes()[3] == b'-' {
            let prefix = format!("{code:03} ");
            let exact = format!("{code:03}");
            loop {
                let next = self.read_line().await?;
                let done = next.starts_with(&prefix) || next == exact;
                lines.push(next);
                if done {
                    break;
                }
            }
        }

        let _ = self
            .log_tx
            .send(FileLogEntry::info(format!("< {}", lines.join(" | "))));
        Ok(FtpReply { code, lines })
    }

    pub async fn send_command(&mut self, cmd: &str) -> ProtocolResult<FtpReply> {
        let _ = self.log_tx.send(FileLogEntry::info(format!("> {cmd}")));
        let wire = format!("{cmd}\r\n");
        tokio::time::timeout(self.timeout, self.stream.write_all(wire.as_bytes()))
            .await
            .map_err(|_| ProtocolError::Timeout(format!("envoi FTP '{cmd}' expiré")))?
            .map_err(ProtocolError::Io)?;
        tokio::time::timeout(self.timeout, self.stream.flush())
            .await
            .map_err(|_| ProtocolError::Timeout("flush FTP expiré".into()))?
            .map_err(ProtocolError::Io)?;
        self.read_reply().await
    }

    /// Envoie `ABOR` et vide d'éventuelles réponses doubles (`226`/`426` + `226`).
    pub async fn abort_transfer(&mut self) {
        let _ = self.log_tx.send(FileLogEntry::info("> ABOR".to_string()));
        if self.stream.write_all(b"ABOR\r\n").await.is_err() {
            return;
        }
        let _ = self.stream.flush().await;
        for _ in 0..3 {
            match tokio::time::timeout(Duration::from_millis(120), self.read_reply()).await {
                Ok(Ok(_)) => {}
                _ => break,
            }
        }
    }

    pub async fn send_secret_pass(&mut self, password: &str) -> ProtocolResult<FtpReply> {
        let _ = self
            .log_tx
            .send(FileLogEntry::info("> PASS ********".to_string()));
        let mut wire = format!("PASS {password}\r\n");
        let write_res = tokio::time::timeout(self.timeout, self.stream.write_all(wire.as_bytes()))
            .await
            .map_err(|_| ProtocolError::Timeout("envoi PASS FTP expiré".into()));
        wire.zeroize();
        write_res?.map_err(ProtocolError::Io)?;
        tokio::time::timeout(self.timeout, self.stream.flush())
            .await
            .map_err(|_| ProtocolError::Timeout("flush PASS FTP expiré".into()))?
            .map_err(ProtocolError::Io)?;
        self.read_reply().await
    }

    pub async fn upgrade_tls(&mut self) -> ProtocolResult<()> {
        let Some(connector) = self.tls_connector.clone() else {
            return Err(ProtocolError::FileTransfer(
                "connecteur TLS non initialisé".into(),
            ));
        };
        let placeholder = TcpListener::bind(("127.0.0.1", 0)).await;
        // Take existing stream safely by swapping with a freshly resolved dummy only on replacement.
        let _ = placeholder;
        let current = std::mem::replace(&mut self.stream, dummy_stream().await?);
        self.stream = current.upgrade_tls(&connector, &self.host).await?;
        self.read_buf.clear();
        Ok(())
    }

    pub async fn open_data_connection(
        &mut self,
        passive: bool,
        transfer_cmd: &str,
    ) -> ProtocolResult<FtpStream> {
        if passive {
            let (addr, port) = self.negotiate_passive().await?;
            let tcp = tokio::time::timeout(self.timeout, TcpStream::connect((addr.as_str(), port)))
                .await
                .map_err(|_| {
                    ProtocolError::Timeout(format!("données FTP {addr}:{port} injoignables"))
                })?
                .map_err(ProtocolError::Io)?;
            let reply = self.send_command(transfer_cmd).await?;
            if reply.code >= 400 {
                drop(tcp);
                return Err(ProtocolError::FileTransfer(reply.summary()));
            }
            let mut stream = FtpStream::Plain(tcp);
            if self.protect_data
                && let Some(connector) = self.tls_connector.as_ref()
            {
                stream = stream.upgrade_tls(connector, &self.host).await?;
            }
            Ok(stream)
        } else {
            let listener = TcpListener::bind(("0.0.0.0", 0)).await?;
            let port = listener.local_addr()?.port();
            let local_ip = match &self.stream {
                FtpStream::Plain(s) => s.local_addr()?.ip().to_string(),
                FtpStream::Tls(s) => s.get_ref().0.local_addr()?.ip().to_string(),
            };
            let ip_parts: Vec<&str> = local_ip.split('.').collect();
            if ip_parts.len() != 4 {
                return Err(ProtocolError::FileTransfer(
                    "mode actif FTP PORT supporté uniquement sur IPv4 — activez le mode passif"
                        .into(),
                ));
            }
            let port_cmd = format!(
                "PORT {},{},{},{},{},{}",
                ip_parts[0],
                ip_parts[1],
                ip_parts[2],
                ip_parts[3],
                port / 256,
                port % 256
            );
            let r_port = self.send_command(&port_cmd).await?;
            if r_port.code >= 400 {
                return Err(ProtocolError::FileTransfer(r_port.summary()));
            }
            let r_cmd = self.send_command(transfer_cmd).await?;
            if r_cmd.code >= 400 {
                return Err(ProtocolError::FileTransfer(r_cmd.summary()));
            }
            let (tcp, _) = tokio::time::timeout(self.timeout, listener.accept())
                .await
                .map_err(|_| ProtocolError::Timeout("timeout connexion active PORT FTP".into()))?
                .map_err(ProtocolError::Io)?;
            let mut stream = FtpStream::Plain(tcp);
            if self.protect_data
                && let Some(connector) = self.tls_connector.as_ref()
            {
                stream = stream.upgrade_tls(connector, &self.host).await?;
            }
            Ok(stream)
        }
    }

    async fn negotiate_passive(&mut self) -> ProtocolResult<(String, u16)> {
        if let Ok(r_epsv) = self.send_command("EPSV").await
            && r_epsv.code == 229
            && let Some(port) = parse_epsv_response(r_epsv.last_line())
        {
            return Ok((self.host.clone(), port));
        }

        let r_pasv = self.send_command("PASV").await?;
        if r_pasv.code != 227 {
            return Err(ProtocolError::FileTransfer(format!(
                "mode passif refusé : {}",
                r_pasv.summary()
            )));
        }
        let (ip, port) = parse_pasv_response(r_pasv.last_line()).ok_or_else(|| {
            ProtocolError::FileTransfer(format!("réponse PASV illisible : {}", r_pasv.last_line()))
        })?;
        // Repli sur l'hôte de contrôle si le serveur derrière un NAT renvoie une IP privée/locale.
        let target_ip = if ip.starts_with("10.")
            || ip.starts_with("192.168.")
            || ip.starts_with("127.")
            || ip == "0.0.0.0"
        {
            self.host.clone()
        } else {
            ip
        };
        Ok((target_ip, port))
    }
}

fn parse_reply_code(line: &str) -> Option<u16> {
    if line.len() < 3 {
        return None;
    }
    line[..3].parse::<u16>().ok()
}

async fn dummy_stream() -> ProtocolResult<FtpStream> {
    let listener = TcpListener::bind(("127.0.0.1", 0)).await?;
    let addr = listener.local_addr()?;
    let tcp = TcpStream::connect(addr).await?;
    Ok(FtpStream::Plain(tcp))
}
