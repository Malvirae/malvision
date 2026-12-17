use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use russh_sftp::client::SftpSession;
use russh_sftp::protocol::OpenFlags;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::mpsc;

use crate::error::{ProtocolError, ProtocolResult};
use crate::files::types::{
    FileLogEntry, TransferDirection, TransferProgressEvent, TransferStatus, normalize_remote_path,
};

const CHUNK_SIZE: usize = 64 * 1024;

pub(crate) async fn sftp_download_file(
    sftp: &SftpSession,
    log_tx: &mpsc::UnboundedSender<FileLogEntry>,
    transfer_id: String,
    remote_path: &str,
    local_path: &Path,
    progress_tx: mpsc::UnboundedSender<TransferProgressEvent>,
    cancel: Arc<AtomicBool>,
) -> ProtocolResult<u64> {
    let norm = normalize_remote_path(remote_path);
    let file_name = local_path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| norm.clone());
    let total = sftp.metadata(&norm).await.ok().and_then(|m| m.size);

    let mut remote_file = sftp
        .open(&norm)
        .await
        .map_err(|e| ProtocolError::FileTransfer(format!("ouverture {norm} : {e}")))?;
    let mut local_file = tokio::fs::File::create(local_path).await?;
    let _ = log_tx.send(FileLogEntry::info(format!("GET {norm}")));

    let res = stream_transfer(
        &transfer_id,
        &file_name,
        TransferDirection::Download,
        total,
        &cancel,
        &progress_tx,
        &mut remote_file,
        &mut local_file,
    )
    .await;

    let _ = local_file.flush().await;
    if let Err(err) = res {
        let _ = tokio::fs::remove_file(local_path).await;
        return Err(err);
    }
    res
}

pub(crate) async fn sftp_upload_file(
    sftp: &SftpSession,
    log_tx: &mpsc::UnboundedSender<FileLogEntry>,
    transfer_id: String,
    local_path: &Path,
    remote_path: &str,
    progress_tx: mpsc::UnboundedSender<TransferProgressEvent>,
    cancel: Arc<AtomicBool>,
) -> ProtocolResult<u64> {
    let norm = normalize_remote_path(remote_path);
    let file_name = local_path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| norm.clone());
    let total = tokio::fs::metadata(local_path).await.ok().map(|m| m.len());

    let mut local_file = tokio::fs::File::open(local_path).await?;
    let mut remote_file = sftp
        .open_with_flags(
            &norm,
            OpenFlags::CREATE | OpenFlags::TRUNCATE | OpenFlags::WRITE,
        )
        .await
        .map_err(|e| ProtocolError::FileTransfer(format!("création {norm} : {e}")))?;
    let _ = log_tx.send(FileLogEntry::info(format!("PUT {norm}")));

    let transferred = stream_transfer(
        &transfer_id,
        &file_name,
        TransferDirection::Upload,
        total,
        &cancel,
        &progress_tx,
        &mut local_file,
        &mut remote_file,
    )
    .await?;
    let _ = remote_file.shutdown().await;
    Ok(transferred)
}

pub(crate) async fn sftp_read_text_file(
    sftp: &SftpSession,
    remote_path: &str,
    max_bytes: usize,
) -> ProtocolResult<String> {
    let norm = normalize_remote_path(remote_path);
    if let Ok(meta) = sftp.metadata(&norm).await
        && let Some(sz) = meta.size
        && sz as usize > max_bytes
    {
        return Err(ProtocolError::FileTransfer(format!(
            "fichier trop volumineux pour l'éditeur intégré ({sz} octets > {max_bytes})"
        )));
    }

    let mut file = sftp
        .open(&norm)
        .await
        .map_err(|e| ProtocolError::FileTransfer(e.to_string()))?;
    let mut out = Vec::new();
    let mut buf = vec![0u8; CHUNK_SIZE];
    loop {
        let n = file.read(&mut buf).await?;
        if n == 0 {
            break;
        }
        if out.len() + n > max_bytes {
            return Err(ProtocolError::FileTransfer(format!(
                "taille du fichier supérieure à {max_bytes} octets"
            )));
        }
        out.extend_from_slice(&buf[..n]);
    }
    Ok(String::from_utf8_lossy(&out).to_string())
}

pub(crate) async fn sftp_write_text_file(
    sftp: &SftpSession,
    log_tx: &mpsc::UnboundedSender<FileLogEntry>,
    remote_path: &str,
    content: &str,
) -> ProtocolResult<()> {
    let norm = normalize_remote_path(remote_path);
    let mut file = sftp
        .open_with_flags(
            &norm,
            OpenFlags::CREATE | OpenFlags::TRUNCATE | OpenFlags::WRITE,
        )
        .await
        .map_err(|e| ProtocolError::FileTransfer(e.to_string()))?;
    file.write_all(content.as_bytes()).await?;
    file.shutdown().await?;
    let _ = log_tx.send(FileLogEntry::info(format!("SAVE {norm}")));
    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn stream_transfer<R, W>(
    transfer_id: &str,
    file_name: &str,
    direction: TransferDirection,
    total_bytes: Option<u64>,
    cancel: &AtomicBool,
    progress_tx: &mpsc::UnboundedSender<TransferProgressEvent>,
    reader: &mut R,
    writer: &mut W,
) -> ProtocolResult<u64>
where
    R: tokio::io::AsyncRead + Unpin,
    W: tokio::io::AsyncWrite + Unpin,
{
    let started = Instant::now();
    let mut last_emit = Instant::now();
    let mut transferred = 0u64;
    let mut buf = vec![0u8; CHUNK_SIZE];

    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(ProtocolError::Cancelled);
        }
        let n = reader.read(&mut buf).await?;
        if n == 0 {
            break;
        }
        writer.write_all(&buf[..n]).await?;
        transferred += n as u64;

        if last_emit.elapsed().as_millis() >= 80 {
            last_emit = Instant::now();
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
    }

    writer.flush().await?;
    Ok(transferred)
}

pub(crate) fn format_unix_mode(mode: u32) -> String {
    let ftype = match mode & 0o170000 {
        0o040000 => 'd',
        0o120000 => 'l',
        _ => '-',
    };
    let bits = [
        (0o400, 'r'),
        (0o200, 'w'),
        (0o100, 'x'),
        (0o040, 'r'),
        (0o020, 'w'),
        (0o010, 'x'),
        (0o004, 'r'),
        (0o002, 'w'),
        (0o001, 'x'),
    ];
    let mut s = String::with_capacity(10);
    s.push(ftype);
    for (mask, ch) in bits {
        s.push(if mode & mask != 0 { ch } else { '-' });
    }
    s
}
