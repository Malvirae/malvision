use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use async_trait::async_trait;
use tokio::sync::mpsc;

use crate::error::ProtocolResult;
use crate::files::types::{FileEntry, FileTransferProtocol, TransferProgressEvent};

#[async_trait]
pub trait RemoteFileBackend: Send + Sync {
    fn protocol(&self) -> FileTransferProtocol;

    fn is_encrypted(&self) -> bool;

    async fn pwd(&self) -> ProtocolResult<String>;

    async fn list_dir(&self, path: &str) -> ProtocolResult<Vec<FileEntry>>;

    async fn mkdir(&self, path: &str) -> ProtocolResult<()>;

    async fn rename(&self, from: &str, to: &str) -> ProtocolResult<()>;

    async fn delete_file(&self, path: &str) -> ProtocolResult<()>;

    async fn delete_dir_recursive(&self, path: &str) -> ProtocolResult<()>;

    async fn download_file(
        &self,
        transfer_id: String,
        remote_path: &str,
        local_path: &Path,
        progress_tx: mpsc::UnboundedSender<TransferProgressEvent>,
        cancel: Arc<AtomicBool>,
    ) -> ProtocolResult<u64>;

    async fn upload_file(
        &self,
        transfer_id: String,
        local_path: &Path,
        remote_path: &str,
        progress_tx: mpsc::UnboundedSender<TransferProgressEvent>,
        cancel: Arc<AtomicBool>,
    ) -> ProtocolResult<u64>;

    async fn read_text_file(&self, remote_path: &str, max_bytes: usize) -> ProtocolResult<String>;

    async fn write_text_file(&self, remote_path: &str, content: &str) -> ProtocolResult<()>;

    async fn disconnect(&self) -> ProtocolResult<()>;
}
