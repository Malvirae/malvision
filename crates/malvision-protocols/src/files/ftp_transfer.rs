use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::mpsc;

use crate::error::{ProtocolError, ProtocolResult};
use crate::files::ftp_conn::FtpControlConn;
use crate::files::ftp_tls::FtpStream;
use crate::files::types::{
    FileLogEntry, TransferDirection, TransferProgressEvent, TransferStatus, normalize_remote_path,
};

const CHUNK_SIZE: usize = 64 * 1024;

pub(crate) async fn ftp_download_file(
    guard: &mut FtpControlConn,
    passive_mode: bool,
    transfer_id: String,
    remote_path: &str,
    local_path: &Path,
    progress_tx: mpsc::UnboundedSender<TransferProgressEvent>,
    cancel: Arc<AtomicBool>,
) -> ProtocolResult<u64> {
    if cancel.load(Ordering::Relaxed) {
        return Err(ProtocolError::Cancelled);
    }
    let norm = normalize_remote_path(remote_path);
    let file_name = local_path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| norm.clone());
    let total = query_size(guard, &norm).await;
    let mut data_stream = guard
        .open_data_connection(passive_mode, &format!("RETR {norm}"))
        .await?;
    let mut local_file = tokio::fs::File::create(local_path).await?;

    let started = Instant::now();
    let mut last_emit = Instant::now();
    let mut transferred = 0u64;
    let mut buf = vec![0u8; CHUNK_SIZE];
    let mut cancelled = false;

    loop {
        if cancel.load(Ordering::Relaxed) {
            cancelled = true;
            break;
        }
        let n = tokio::time::timeout(guard.timeout, data_stream.read(&mut buf))
            .await
            .map_err(|_| ProtocolError::Timeout("lecture RETR FTP expirée".into()))?
            .map_err(ProtocolError::Io)?;
        if n == 0 {
            break;
        }
        local_file.write_all(&buf[..n]).await?;
        transferred += n as u64;
        if last_emit.elapsed().as_millis() >= 80 {
            last_emit = Instant::now();
            emit_progress(
                &progress_tx,
                &transfer_id,
                &file_name,
                TransferDirection::Download,
                transferred,
                total,
                started,
            );
        }
    }

    let _ = local_file.flush().await;
    drop(data_stream);
    if cancelled {
        let _ = tokio::fs::remove_file(local_path).await;
        guard.abort_transfer().await;
        return Err(ProtocolError::Cancelled);
    }
    let reply = guard.read_reply().await?;
    if reply.code >= 400 {
        return Err(ProtocolError::FileTransfer(reply.summary()));
    }
    Ok(transferred)
}

pub(crate) async fn ftp_upload_file(
    guard: &mut FtpControlConn,
    passive_mode: bool,
    transfer_id: String,
    local_path: &Path,
    remote_path: &str,
    progress_tx: mpsc::UnboundedSender<TransferProgressEvent>,
    cancel: Arc<AtomicBool>,
) -> ProtocolResult<u64> {
    if cancel.load(Ordering::Relaxed) {
        return Err(ProtocolError::Cancelled);
    }
    let norm = normalize_remote_path(remote_path);
    let file_name = local_path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| norm.clone());
    let total = tokio::fs::metadata(local_path).await.ok().map(|m| m.len());
    let mut local_file = tokio::fs::File::open(local_path).await?;
    let mut data_stream = guard
        .open_data_connection(passive_mode, &format!("STOR {norm}"))
        .await?;

    let started = Instant::now();
    let mut last_emit = Instant::now();
    let mut transferred = 0u64;
    let mut buf = vec![0u8; CHUNK_SIZE];
    let mut cancelled = false;

    loop {
        if cancel.load(Ordering::Relaxed) {
            cancelled = true;
            break;
        }
        let n = local_file.read(&mut buf).await?;
        if n == 0 {
            break;
        }
        tokio::time::timeout(guard.timeout, data_stream.write_all(&buf[..n]))
            .await
            .map_err(|_| ProtocolError::Timeout("écriture STOR FTP expirée".into()))?
            .map_err(ProtocolError::Io)?;
        transferred += n as u64;
        if last_emit.elapsed().as_millis() >= 80 {
            last_emit = Instant::now();
            emit_progress(
                &progress_tx,
                &transfer_id,
                &file_name,
                TransferDirection::Upload,
                transferred,
                total,
                started,
            );
        }
    }

    let _ = data_stream.flush().await;
    let _ = data_stream.shutdown().await;
    drop(data_stream);
    if cancelled {
        guard.abort_transfer().await;
        return Err(ProtocolError::Cancelled);
    }
    let reply = guard.read_reply().await?;
    if reply.code >= 400 {
        return Err(ProtocolError::FileTransfer(reply.summary()));
    }
    Ok(transferred)
}

pub(crate) async fn ftp_read_text_file(
    guard: &mut FtpControlConn,
    passive_mode: bool,
    remote_path: &str,
    max_bytes: usize,
) -> ProtocolResult<String> {
    let norm = normalize_remote_path(remote_path);
    if let Some(sz) = query_size(guard, &norm).await
        && sz as usize > max_bytes
    {
        return Err(ProtocolError::FileTransfer(format!(
            "fichier trop volumineux ({sz} octets > {max_bytes})"
        )));
    }
    let mut data_stream = guard
        .open_data_connection(passive_mode, &format!("RETR {norm}"))
        .await?;
    let mut out = Vec::new();
    let mut buf = vec![0u8; CHUNK_SIZE];
    loop {
        let n = tokio::time::timeout(guard.timeout, data_stream.read(&mut buf))
            .await
            .map_err(|_| ProtocolError::Timeout("lecture texte FTP expirée".into()))?
            .map_err(ProtocolError::Io)?;
        if n == 0 {
            break;
        }
        if out.len() + n > max_bytes {
            drop(data_stream);
            guard.abort_transfer().await;
            return Err(ProtocolError::FileTransfer(format!(
                "fichier supérieur à {max_bytes} octets"
            )));
        }
        out.extend_from_slice(&buf[..n]);
    }
    drop(data_stream);
    let reply = guard.read_reply().await?;
    if reply.code >= 400 {
        return Err(ProtocolError::FileTransfer(reply.summary()));
    }
    Ok(String::from_utf8_lossy(&out).to_string())
}

pub(crate) async fn ftp_write_text_file(
    guard: &mut FtpControlConn,
    passive_mode: bool,
    log_tx: &mpsc::UnboundedSender<FileLogEntry>,
    remote_path: &str,
    content: &str,
) -> ProtocolResult<()> {
    let norm = normalize_remote_path(remote_path);
    let mut data_stream = guard
        .open_data_connection(passive_mode, &format!("STOR {norm}"))
        .await?;
    tokio::time::timeout(guard.timeout, data_stream.write_all(content.as_bytes()))
        .await
        .map_err(|_| ProtocolError::Timeout("écriture texte FTP expirée".into()))?
        .map_err(ProtocolError::Io)?;
    let _ = data_stream.flush().await;
    let _ = data_stream.shutdown().await;
    drop(data_stream);
    let reply = guard.read_reply().await?;
    if reply.code >= 400 {
        return Err(ProtocolError::FileTransfer(reply.summary()));
    }
    let _ = log_tx.send(FileLogEntry::info(format!("SAVE {norm}")));
    Ok(())
}

pub(crate) async fn read_all_text(
    stream: &mut FtpStream,
    timeout: Duration,
) -> ProtocolResult<String> {
    let mut raw = Vec::new();
    let mut buf = [0u8; 8192];
    loop {
        let n = tokio::time::timeout(timeout, stream.read(&mut buf))
            .await
            .map_err(|_| ProtocolError::Timeout("lecture listing FTP expirée".into()))?
            .map_err(ProtocolError::Io)?;
        if n == 0 {
            break;
        }
        raw.extend_from_slice(&buf[..n]);
    }
    Ok(String::from_utf8_lossy(&raw).to_string())
}

async fn query_size(guard: &mut FtpControlConn, path: &str) -> Option<u64> {
    let reply = guard.send_command(&format!("SIZE {path}")).await.ok()?;
    if reply.code == 213 {
        reply
            .first_line()
            .get(4..)
            .and_then(|s| s.trim().parse::<u64>().ok())
    } else {
        None
    }
}

fn emit_progress(
    progress_tx: &mpsc::UnboundedSender<TransferProgressEvent>,
    transfer_id: &str,
    file_name: &str,
    direction: TransferDirection,
    transferred: u64,
    total_bytes: Option<u64>,
    started: Instant,
) {
    let elapsed_ms = started.elapsed().as_millis().max(1) as u64;
    let bps = transferred.saturating_mul(1000) / elapsed_ms;
    let _ = progress_tx.send(TransferProgressEvent {
        transfer_id: transfer_id.to_string(),
        file_name: file_name.to_string(),
        direction,
        transferred_bytes: transferred,
        total_bytes,
        bytes_per_sec: bps,
        status: TransferStatus::Running,
        error: None,
    });
}
