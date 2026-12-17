use std::collections::HashMap;
use std::fs;
use std::io::{Read, Seek, SeekFrom, Write};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use malvision_crypto::SecretString;
use malvision_protocols::files::types::{
    FileAuth, FileConnectRequest, FileTransferProtocol, normalize_remote_path,
};
use malvision_protocols::files::{
    RemoteFileBackend, SftpBackend, collect_local_upload_plan, list_local_dir, list_local_drives,
    local_delete, local_mkdir, local_rename,
};
use malvision_protocols::ssh::SshEvent;
use malvision_protocols::ssh::handler::PendingHostKeySlot;
use russh::keys::PrivateKey;
use russh::keys::ssh_key::private::Ed25519Keypair;
use russh::server::{Auth, ChannelOpenHandle, Msg, Server as _, Session};
use russh::{Channel, ChannelId};
use russh_sftp::protocol::{
    Attrs, Data, File, FileAttributes, Handle, Name, OpenFlags, SftpHandle, Status, StatusCode,
    Version,
};
use sha2::{Digest, Sha256};
use tokio::net::TcpListener;
use tokio::sync::{Mutex as AsyncMutex, mpsc, watch};

fn host_key() -> PrivateKey {
    PrivateKey::from(Ed25519Keypair::from_seed(&[77u8; 32]))
}

#[derive(Clone)]
struct MockSftpSshServer {
    root: PathBuf,
}

impl russh::server::Server for MockSftpSshServer {
    type Handler = SshClientSession;
    fn new_client(&mut self, _: Option<SocketAddr>) -> Self::Handler {
        SshClientSession {
            root: self.root.clone(),
            channels: Arc::new(AsyncMutex::new(HashMap::new())),
        }
    }
}

struct SshClientSession {
    root: PathBuf,
    channels: Arc<AsyncMutex<HashMap<ChannelId, Channel<Msg>>>>,
}

impl russh::server::Handler for SshClientSession {
    type Error = russh::Error;

    async fn auth_password(&mut self, user: &str, password: &str) -> Result<Auth, Self::Error> {
        if user == "sftpuser" && password == "sftp-pass" {
            Ok(Auth::Accept)
        } else {
            Ok(Auth::reject())
        }
    }

    async fn channel_open_session(
        &mut self,
        channel: Channel<Msg>,
        reply: ChannelOpenHandle,
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        self.channels.lock().await.insert(channel.id(), channel);
        reply.accept().await;
        Ok(())
    }

    async fn subsystem_request(
        &mut self,
        channel_id: ChannelId,
        name: &str,
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        if name == "sftp"
            && let Some(ch) = self.channels.lock().await.remove(&channel_id)
        {
            session.channel_success(channel_id)?;
            let handler = TempDirSftp {
                root: self.root.clone(),
                next_id: 1,
                open_files: HashMap::new(),
                dir_states: HashMap::new(),
            };
            tokio::spawn(async move {
                russh_sftp::server::run(ch.into_stream(), handler).await;
            });
            return Ok(());
        }
        session.channel_failure(channel_id)?;
        Ok(())
    }
}

struct TempDirSftp {
    root: PathBuf,
    next_id: u64,
    open_files: HashMap<SftpHandle, fs::File>,
    dir_states: HashMap<SftpHandle, (PathBuf, bool)>,
}

impl TempDirSftp {
    fn resolve(&self, remote: &str) -> PathBuf {
        let norm = normalize_remote_path(remote);
        let rel = norm.trim_start_matches('/');
        if rel.is_empty() {
            self.root.clone()
        } else {
            self.root.join(rel)
        }
    }

    fn attrs_for(meta: &fs::Metadata) -> FileAttributes {
        let mode = if meta.is_dir() { 0o040755 } else { 0o100644 };
        FileAttributes {
            size: Some(meta.len()),
            permissions: Some(mode),
            ..FileAttributes::default()
        }
    }

    fn ok_status(id: u32) -> Status {
        Status {
            id,
            status_code: StatusCode::Ok,
            error_message: "Ok".into(),
            language_tag: "en-US".into(),
        }
    }
}

impl russh_sftp::server::Handler for TempDirSftp {
    type Error = StatusCode;

    fn unimplemented(&self) -> Self::Error {
        StatusCode::OpUnsupported
    }

    async fn init(
        &mut self,
        _version: u32,
        _ext: HashMap<String, String>,
    ) -> Result<Version, Self::Error> {
        Ok(Version::new())
    }

    async fn realpath(&mut self, id: u32, path: String) -> Result<Name, Self::Error> {
        let norm = normalize_remote_path(&path);
        Ok(Name {
            id,
            files: vec![File::new(norm, FileAttributes::default())],
        })
    }

    async fn opendir(&mut self, id: u32, path: String) -> Result<Handle, Self::Error> {
        let h = SftpHandle::from(format!("d-{}", self.next_id));
        self.next_id += 1;
        self.dir_states
            .insert(h.clone(), (self.resolve(&path), false));
        Ok(Handle { id, handle: h })
    }

    async fn readdir(&mut self, id: u32, handle: SftpHandle) -> Result<Name, Self::Error> {
        let (dir_path, done) = self
            .dir_states
            .get_mut(&handle)
            .ok_or(StatusCode::Failure)?;
        if *done {
            return Err(StatusCode::Eof);
        }
        *done = true;
        let mut files = Vec::new();
        for entry in fs::read_dir(dir_path).map_err(|_| StatusCode::Failure)? {
            let entry = entry.map_err(|_| StatusCode::Failure)?;
            let meta = entry.metadata().map_err(|_| StatusCode::Failure)?;
            files.push(File::new(
                entry.file_name().to_string_lossy().to_string(),
                Self::attrs_for(&meta),
            ));
        }
        Ok(Name { id, files })
    }

    async fn stat(&mut self, id: u32, path: String) -> Result<Attrs, Self::Error> {
        let p = self.resolve(&path);
        let meta = fs::metadata(p).map_err(|_| StatusCode::NoSuchFile)?;
        Ok(Attrs {
            id,
            attrs: Self::attrs_for(&meta),
        })
    }

    async fn open(
        &mut self,
        id: u32,
        filename: String,
        pflags: OpenFlags,
        _attrs: FileAttributes,
    ) -> Result<Handle, Self::Error> {
        let p = self.resolve(&filename);
        let mut opts = fs::OpenOptions::new();
        if pflags.contains(OpenFlags::WRITE) {
            opts.write(true)
                .create(pflags.contains(OpenFlags::CREATE))
                .truncate(pflags.contains(OpenFlags::TRUNCATE));
        }
        if pflags.contains(OpenFlags::READ) || !pflags.contains(OpenFlags::WRITE) {
            opts.read(true);
        }
        let f = opts.open(p).map_err(|_| StatusCode::Failure)?;
        let h = SftpHandle::from(format!("f-{}", self.next_id));
        self.next_id += 1;
        self.open_files.insert(h.clone(), f);
        Ok(Handle { id, handle: h })
    }

    async fn read(
        &mut self,
        id: u32,
        handle: SftpHandle,
        offset: u64,
        len: u32,
    ) -> Result<Data, Self::Error> {
        let f = self
            .open_files
            .get_mut(&handle)
            .ok_or(StatusCode::Failure)?;
        f.seek(SeekFrom::Start(offset))
            .map_err(|_| StatusCode::Failure)?;
        let mut buf = vec![0u8; len as usize];
        let n = f.read(&mut buf).map_err(|_| StatusCode::Failure)?;
        if n == 0 {
            return Err(StatusCode::Eof);
        }
        buf.truncate(n);
        Ok(Data { id, data: buf })
    }

    async fn write(
        &mut self,
        id: u32,
        handle: SftpHandle,
        offset: u64,
        data: Vec<u8>,
    ) -> Result<Status, Self::Error> {
        let f = self
            .open_files
            .get_mut(&handle)
            .ok_or(StatusCode::Failure)?;
        f.seek(SeekFrom::Start(offset))
            .map_err(|_| StatusCode::Failure)?;
        f.write_all(&data).map_err(|_| StatusCode::Failure)?;
        Ok(Self::ok_status(id))
    }

    async fn close(&mut self, id: u32, handle: SftpHandle) -> Result<Status, Self::Error> {
        self.open_files.remove(&handle);
        self.dir_states.remove(&handle);
        Ok(Self::ok_status(id))
    }

    async fn mkdir(
        &mut self,
        id: u32,
        path: String,
        _attrs: FileAttributes,
    ) -> Result<Status, Self::Error> {
        fs::create_dir_all(self.resolve(&path)).map_err(|_| StatusCode::Failure)?;
        Ok(Self::ok_status(id))
    }

    async fn rmdir(&mut self, id: u32, path: String) -> Result<Status, Self::Error> {
        fs::remove_dir(self.resolve(&path)).map_err(|_| StatusCode::Failure)?;
        Ok(Self::ok_status(id))
    }

    async fn remove(&mut self, id: u32, path: String) -> Result<Status, Self::Error> {
        fs::remove_file(self.resolve(&path)).map_err(|_| StatusCode::Failure)?;
        Ok(Self::ok_status(id))
    }

    async fn rename(
        &mut self,
        id: u32,
        oldpath: String,
        newpath: String,
    ) -> Result<Status, Self::Error> {
        fs::rename(self.resolve(&oldpath), self.resolve(&newpath))
            .map_err(|_| StatusCode::Failure)?;
        Ok(Self::ok_status(id))
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sftp_loopback_tofu_transfer_text_and_local_fs() {
    let remote_root = tempfile::tempdir().expect("remote dir");
    let local_root = tempfile::tempdir().expect("local dir");
    let known_path = local_root.path().join("known_hosts.json");

    let config = Arc::new(russh::server::Config {
        inactivity_timeout: Some(Duration::from_secs(60)),
        auth_rejection_time: Duration::from_millis(50),
        auth_rejection_time_initial: Some(Duration::from_millis(0)),
        keys: vec![host_key()],
        ..Default::default()
    });
    let listener = TcpListener::bind(("127.0.0.1", 0)).await.expect("bind");
    let port = listener.local_addr().expect("addr").port();
    let mut srv = MockSftpSshServer {
        root: remote_root.path().to_path_buf(),
    };
    tokio::spawn(async move {
        let _ = srv.run_on_socket(config, &listener).await;
    });

    let (ssh_ev_tx, mut ssh_ev_rx) = mpsc::unbounded_channel::<SshEvent>();
    let pending: PendingHostKeySlot = Arc::new(AsyncMutex::new(None));
    let (_cancel_tx, cancel_rx) = watch::channel(false);
    let (log_tx, _log_rx) = mpsc::unbounded_channel();
    let (prog_tx, _prog_rx) = mpsc::unbounded_channel();

    let pending_clone = Arc::clone(&pending);
    tokio::spawn(async move {
        while let Some(ev) = ssh_ev_rx.recv().await {
            if let SshEvent::HostKeyPrompt(_) = ev
                && let Some(tx) = pending_clone.lock().await.take()
            {
                let _ = tx.send((true, true));
            }
        }
    });

    let req = FileConnectRequest {
        protocol: FileTransferProtocol::Sftp,
        host: "127.0.0.1".into(),
        port,
        username: "sftpuser".into(),
        auth: FileAuth::Password(Some(SecretString::new("sftp-pass".into()))),
        initial_remote_path: None,
        passive_mode: true,
        accept_invalid_certs: false,
        timeout_secs: 5,
        jump_host: None,
        known_hosts_path: Some(known_path.clone()),
    };

    let backend = SftpBackend::connect(&req, ssh_ev_tx, pending, cancel_rx, log_tx)
        .await
        .expect("sftp connect");

    assert!(backend.is_encrypted());
    assert!(known_path.exists(), "TOFU known_hosts must be persisted");
    assert_eq!(backend.pwd().await.expect("pwd"), "/");

    let local_file = local_root.path().join("hello.txt");
    let content: Vec<u8> = (0..80_000).map(|i| b'a' + (i % 26) as u8).collect();
    fs::write(&local_file, &content).expect("write");

    backend
        .upload_file(
            "s1".into(),
            &local_file,
            "/hello.txt",
            prog_tx.clone(),
            Arc::new(AtomicBool::new(false)),
        )
        .await
        .expect("upload");

    let listed = backend.list_dir("/").await.expect("list");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].name, "hello.txt");

    let dl_path = local_root.path().join("hello_dl.txt");
    backend
        .download_file(
            "s2".into(),
            "/hello.txt",
            &dl_path,
            prog_tx,
            Arc::new(AtomicBool::new(false)),
        )
        .await
        .expect("download");
    assert_eq!(
        Sha256::digest(fs::read(&dl_path).expect("read dl")),
        Sha256::digest(&content)
    );

    backend
        .write_text_file("/cfg.toml", "port = 8443\n")
        .await
        .expect("write text");
    assert_eq!(
        backend
            .read_text_file("/cfg.toml", 1024)
            .await
            .expect("read text"),
        "port = 8443\n"
    );

    backend
        .rename("/cfg.toml", "/cfg2.toml")
        .await
        .expect("rename");
    backend.delete_file("/cfg2.toml").await.expect("delete");
    backend.mkdir("/sub").await.expect("mkdir");
    backend.delete_dir_recursive("/sub").await.expect("rmdir");
    backend.disconnect().await.expect("disconnect");

    // Local FS helper checks
    assert!(!list_local_drives().await.expect("drives").is_empty());
    let sub = local_mkdir(
        local_root.path().to_string_lossy().to_string(),
        "work".into(),
    )
    .await
    .expect("local mkdir");
    let renamed = local_rename(sub, "work2".into())
        .await
        .expect("local rename");
    let entries = list_local_dir(local_root.path().to_string_lossy().to_string())
        .await
        .expect("local list");
    assert!(entries.iter().any(|e| e.name == "work2" && e.is_dir));
    let plan = collect_local_upload_plan(vec![dl_path.to_string_lossy().to_string()])
        .await
        .expect("plan");
    assert_eq!(plan.len(), 1);
    local_delete(vec![renamed]).await.expect("local delete");
}
