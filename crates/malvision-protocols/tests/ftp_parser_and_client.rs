use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use malvision_crypto::SecretString;
use malvision_protocols::ProtocolError;
use malvision_protocols::files::ftp_parser::{
    parse_epsv_response, parse_list_listing, parse_mlsd_listing, parse_pasv_response,
    parse_pwd_response,
};
use malvision_protocols::files::types::{
    FileAuth, FileConnectRequest, FileTransferProtocol, is_safe_filename, join_remote_path,
    normalize_remote_path,
};
use malvision_protocols::files::{FtpBackend, RemoteFileBackend};
use sha2::{Digest, Sha256};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Mutex, mpsc};

#[test]
fn parses_mlsd_unix_windows_list_and_paths() {
    assert_eq!(normalize_remote_path("/a/b/../c//./"), "/a/c");
    assert_eq!(normalize_remote_path("../../etc/passwd"), "/etc/passwd");
    assert_eq!(
        join_remote_path("/var/www", "html/index.html"),
        "/var/www/html/index.html"
    );
    assert!(!is_safe_filename("../evil"));
    assert!(!is_safe_filename("a/b"));
    assert!(is_safe_filename("archive.tar.gz"));

    assert_eq!(
        parse_pwd_response(r#"257 "/srv/data" is current."#).as_deref(),
        Some("/srv/data")
    );
    assert_eq!(
        parse_epsv_response("229 Entering Extended Passive Mode (|||51234|)"),
        Some(51234)
    );
    assert_eq!(
        parse_pasv_response("227 Entering Passive Mode (192,168,1,50,19,136)"),
        Some(("192.168.1.50".into(), 5000))
    );

    let mlsd =
        "type=dir;modify=20250115103000; logs\r\ntype=file;size=4096;unix.mode=0644; app.bin\r\n";
    let entries = parse_mlsd_listing(mlsd, "/");
    assert_eq!(entries.len(), 2);
    assert!(entries[0].is_dir);
    assert_eq!(entries[0].name, "logs");
    assert_eq!(entries[1].name, "app.bin");
    assert_eq!(entries[1].size, 4096);

    let unix = "total 8\ndrwxr-xr-x 2 root root 4096 Jan 10 12:30 backups\n-rw-r--r-- 1 root root 1024 Dec 01 2024 notes.txt\nlrwxrwxrwx 1 root root 7 Jan 10 12:30 link -> notes.txt\n";
    let unix_entries = parse_list_listing(unix, "/home");
    assert_eq!(unix_entries.len(), 3);
    assert_eq!(unix_entries[0].name, "backups");
    assert!(unix_entries[0].is_dir);
    assert_eq!(unix_entries[1].name, "link");
    assert!(unix_entries[1].is_symlink);
    assert_eq!(unix_entries[2].size, 1024);

    let win = "01-15-25  02:30PM       <DIR>          Releases\r\n01-15-25  02:31PM                8192 setup.exe\r\n";
    let win_entries = parse_list_listing(win, "/");
    assert_eq!(win_entries.len(), 2);
    assert!(win_entries[0].is_dir);
    assert_eq!(win_entries[0].name, "Releases");
    assert_eq!(win_entries[1].name, "setup.exe");
    assert_eq!(win_entries[1].size, 8192);
}

#[derive(Default)]
struct MockFtpState {
    dirs: BTreeSet<String>,
    files: HashMap<String, Vec<u8>>,
}

async fn start_mock_ftp_server() -> (u16, Arc<Mutex<MockFtpState>>) {
    let mut initial = MockFtpState::default();
    initial.dirs.insert("/".into());
    let state = Arc::new(Mutex::new(initial));
    let listener = TcpListener::bind(("127.0.0.1", 0)).await.expect("bind ftp");
    let port = listener.local_addr().expect("addr").port();
    let shared = Arc::clone(&state);

    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let st = Arc::clone(&shared);
            tokio::spawn(async move {
                handle_ftp_client(stream, st).await;
            });
        }
    });
    (port, state)
}

async fn handle_ftp_client(stream: TcpStream, state: Arc<Mutex<MockFtpState>>) {
    let (read_half, mut writer) = stream.into_split();
    let mut reader = BufReader::new(read_half);
    let _ = writer.write_all(b"220 Mock FTP ready\r\n").await;

    let mut authed = false;
    let mut cwd = "/".to_string();
    let mut pending_rnfr: Option<String> = None;
    let mut pending_data: Option<TcpListener> = None;
    let mut line = String::new();

    loop {
        line.clear();
        match reader.read_line(&mut line).await {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        let cmd_line = line.trim_end_matches(['\r', '\n']);
        let (verb_raw, arg_raw) = cmd_line
            .split_once(' ')
            .map_or((cmd_line, ""), |(v, a)| (v, a.trim()));
        let verb = verb_raw.to_ascii_uppercase();

        match verb.as_str() {
            "USER" => {
                let _ = writer.write_all(b"331 Password required\r\n").await;
            }
            "PASS" => {
                if arg_raw == "secret-ftp!" {
                    authed = true;
                    let _ = writer.write_all(b"230 Logged in\r\n").await;
                } else {
                    let _ = writer.write_all(b"530 Login incorrect\r\n").await;
                }
            }
            "OPTS" | "TYPE" | "NOOP" if authed => {
                let _ = writer.write_all(b"200 OK\r\n").await;
            }
            "PWD" if authed => {
                let _ = writer
                    .write_all(format!("257 \"{cwd}\"\r\n").as_bytes())
                    .await;
            }
            "CWD" if authed => {
                let target = join_remote_path(&cwd, arg_raw);
                let ok = state.lock().await.dirs.contains(&target);
                if ok {
                    cwd = target;
                    let _ = writer.write_all(b"250 Directory changed\r\n").await;
                } else {
                    let _ = writer.write_all(b"550 No such directory\r\n").await;
                }
            }
            "MKD" if authed => {
                let target = join_remote_path(&cwd, arg_raw);
                state.lock().await.dirs.insert(target);
                let _ = writer.write_all(b"257 Directory created\r\n").await;
            }
            "RMD" if authed => {
                let target = join_remote_path(&cwd, arg_raw);
                state.lock().await.dirs.remove(&target);
                let _ = writer.write_all(b"250 Directory removed\r\n").await;
            }
            "DELE" if authed => {
                let target = join_remote_path(&cwd, arg_raw);
                state.lock().await.files.remove(&target);
                let _ = writer.write_all(b"250 File deleted\r\n").await;
            }
            "RNFR" if authed => {
                pending_rnfr = Some(join_remote_path(&cwd, arg_raw));
                let _ = writer.write_all(b"350 Ready for RNTO\r\n").await;
            }
            "RNTO" if authed => {
                if let Some(src) = pending_rnfr.take() {
                    let dst = join_remote_path(&cwd, arg_raw);
                    let mut st = state.lock().await;
                    if let Some(bytes) = st.files.remove(&src) {
                        st.files.insert(dst, bytes);
                    }
                    let _ = writer.write_all(b"250 Renamed\r\n").await;
                } else {
                    let _ = writer.write_all(b"503 Bad sequence\r\n").await;
                }
            }
            "SIZE" if authed => {
                let target = join_remote_path(&cwd, arg_raw);
                let sz = state.lock().await.files.get(&target).map(|v| v.len());
                match sz {
                    Some(n) => {
                        let _ = writer.write_all(format!("213 {n}\r\n").as_bytes()).await;
                    }
                    None => {
                        let _ = writer.write_all(b"550 Not found\r\n").await;
                    }
                }
            }
            "EPSV" if authed => {
                let dl = TcpListener::bind(("127.0.0.1", 0))
                    .await
                    .expect("epsv bind");
                let dp = dl.local_addr().expect("dp").port();
                pending_data = Some(dl);
                let _ = writer
                    .write_all(
                        format!("229 Entering Extended Passive Mode (|||{dp}|)\r\n").as_bytes(),
                    )
                    .await;
            }
            "MLSD" if authed => {
                if let Some(dl) = pending_data.take() {
                    let _ = writer.write_all(b"150 Opening MLSD data\r\n").await;
                    if let Ok((mut ds, _)) = dl.accept().await {
                        let st = state.lock().await;
                        let mut body = String::new();
                        let prefix = if cwd == "/" { "/" } else { &cwd };
                        for d in &st.dirs {
                            if d != &cwd && d.starts_with(prefix) {
                                let rem = d.trim_start_matches(prefix).trim_start_matches('/');
                                if !rem.is_empty() && !rem.contains('/') {
                                    body.push_str(&format!("type=dir; {rem}\r\n"));
                                }
                            }
                        }
                        for (f, bytes) in &st.files {
                            if f.starts_with(prefix) {
                                let rem = f.trim_start_matches(prefix).trim_start_matches('/');
                                if !rem.is_empty() && !rem.contains('/') {
                                    body.push_str(&format!(
                                        "type=file;size={}; {rem}\r\n",
                                        bytes.len()
                                    ));
                                }
                            }
                        }
                        let _ = ds.write_all(body.as_bytes()).await;
                        let _ = ds.shutdown().await;
                    }
                    let _ = writer.write_all(b"226 Transfer complete\r\n").await;
                }
            }
            "STOR" if authed => {
                if let Some(dl) = pending_data.take() {
                    let target = join_remote_path(&cwd, arg_raw);
                    let _ = writer.write_all(b"150 Ready to receive\r\n").await;
                    if let Ok((mut ds, _)) = dl.accept().await {
                        let mut buf = Vec::new();
                        let _ = ds.read_to_end(&mut buf).await;
                        state.lock().await.files.insert(target, buf);
                    }
                    let _ = writer.write_all(b"226 Stored\r\n").await;
                }
            }
            "RETR" if authed => {
                if let Some(dl) = pending_data.take() {
                    let target = join_remote_path(&cwd, arg_raw);
                    let data = state.lock().await.files.get(&target).cloned();
                    if let Some(bytes) = data {
                        let _ = writer.write_all(b"150 Sending file\r\n").await;
                        if let Ok((mut ds, _)) = dl.accept().await {
                            let _ = ds.write_all(&bytes).await;
                            let _ = ds.shutdown().await;
                        }
                        let _ = writer.write_all(b"226 Sent\r\n").await;
                    } else {
                        let _ = writer.write_all(b"550 Not found\r\n").await;
                    }
                }
            }
            "ABOR" => {
                let _ = writer.write_all(b"226 Aborted\r\n").await;
            }
            "QUIT" => {
                let _ = writer.write_all(b"221 Bye\r\n").await;
                break;
            }
            _ => {
                let _ = writer.write_all(b"500 Unknown command\r\n").await;
            }
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ftp_loopback_crud_sha256_masking_and_cancel() {
    let (port, _server_state) = start_mock_ftp_server().await;
    let dir = tempfile::tempdir().expect("tempdir");
    let (log_tx, mut log_rx) = mpsc::unbounded_channel();
    let (prog_tx, _prog_rx) = mpsc::unbounded_channel();

    let backend = FtpBackend::connect(
        &FileConnectRequest {
            protocol: FileTransferProtocol::Ftp,
            host: "127.0.0.1".into(),
            port,
            username: "ftpuser".into(),
            auth: FileAuth::Password(Some(SecretString::new("secret-ftp!".into()))),
            initial_remote_path: None,
            passive_mode: true,
            accept_invalid_certs: false,
            timeout_secs: 5,
            jump_host: None,
            known_hosts_path: None,
        },
        log_tx,
    )
    .await
    .expect("ftp connect");

    assert!(!backend.is_encrypted());
    assert_eq!(backend.pwd().await.expect("pwd"), "/");

    backend.mkdir("/deploy").await.expect("mkdir");
    let local_src = dir.path().join("payload.bin");
    let payload: Vec<u8> = (0..150_000).map(|i| (i % 251) as u8).collect();
    std::fs::write(&local_src, &payload).expect("write local");

    backend
        .upload_file(
            "t1".into(),
            &local_src,
            "/deploy/payload.bin",
            prog_tx.clone(),
            Arc::new(AtomicBool::new(false)),
        )
        .await
        .expect("upload");

    let listed = backend.list_dir("/deploy").await.expect("list_dir");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].name, "payload.bin");
    assert_eq!(listed[0].size, payload.len() as u64);

    let local_dst = dir.path().join("downloaded.bin");
    backend
        .download_file(
            "t2".into(),
            "/deploy/payload.bin",
            &local_dst,
            prog_tx.clone(),
            Arc::new(AtomicBool::new(false)),
        )
        .await
        .expect("download");

    let downloaded = std::fs::read(&local_dst).expect("read dst");
    assert_eq!(Sha256::digest(&downloaded), Sha256::digest(&payload));

    let cancel_flag = Arc::new(AtomicBool::new(true));
    let cancelled = backend
        .download_file(
            "t3".into(),
            "/deploy/payload.bin",
            &dir.path().join("cancelled.bin"),
            prog_tx,
            cancel_flag,
        )
        .await;
    assert!(matches!(cancelled, Err(ProtocolError::Cancelled)));

    backend
        .rename("/deploy/payload.bin", "/deploy/payload2.bin")
        .await
        .expect("rename");
    backend
        .delete_dir_recursive("/deploy")
        .await
        .expect("delete_dir_recursive");
    backend.disconnect().await.expect("disconnect");

    let mut saw_masked_pass = false;
    while let Ok(entry) = log_rx.try_recv() {
        assert!(
            !entry.message.contains("secret-ftp!"),
            "plaintext password leaked in logs!"
        );
        if entry.message.contains("PASS ********") {
            saw_masked_pass = true;
        }
    }
    assert!(saw_masked_pass);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ftp_multiline_banner_opts_500_mlsd_fallback_and_auth_error() {
    async fn spawn_compat_server(mode: &'static str) -> u16 {
        let listener = TcpListener::bind(("127.0.0.1", 0)).await.expect("bind");
        let port = listener.local_addr().expect("addr").port();
        tokio::spawn(async move {
            let Ok((socket, _)) = listener.accept().await else {
                return;
            };
            let (reader, mut writer) = socket.into_split();
            let mut lines = BufReader::new(reader).lines();

            if mode == "too_many" {
                let _ = writer
                    .write_all(b"421 Too many connections (20) from this IP\r\n")
                    .await;
                return;
            }

            let _ = writer
                .write_all(b"220-Welcome to Malvision FTP\r\n Line 2 banner\r\n220 Ready\r\n")
                .await;
            let mut pending_data: Option<TcpListener> = None;

            while let Ok(Some(line)) = lines.next_line().await {
                let (cmd, _) = line.split_once(' ').unwrap_or((line.as_str(), ""));
                match cmd.to_ascii_uppercase().as_str() {
                    "USER" => {
                        let _ = writer.write_all(b"331 Password required\r\n").await;
                    }
                    "PASS" => {
                        if mode == "bad_auth" {
                            let _ = writer.write_all(b"530 Login incorrect\r\n").await;
                            break;
                        }
                        let _ = writer.write_all(b"230 Logged in\r\n").await;
                    }
                    "OPTS" => {
                        let _ = writer.write_all(b"500 OPTS not understood\r\n").await;
                    }
                    "TYPE" => {
                        let _ = writer.write_all(b"200 Binary mode\r\n").await;
                    }
                    "PWD" => {
                        let _ = writer.write_all(b"257 \"/\" is current\r\n").await;
                    }
                    "CWD" => {
                        let _ = writer.write_all(b"250 CWD ok\r\n").await;
                    }
                    "EPSV" => {
                        let dl = TcpListener::bind(("127.0.0.1", 0)).await.expect("epsv");
                        let dp = dl.local_addr().expect("dp").port();
                        pending_data = Some(dl);
                        let _ = writer
                            .write_all(format!("229 Extended Passive (|||{dp}|)\r\n").as_bytes())
                            .await;
                    }
                    "MLSD" => {
                        pending_data.take();
                        let _ = writer.write_all(b"502 MLSD not implemented\r\n").await;
                    }
                    "LIST" => {
                        if let Some(dl) = pending_data.take() {
                            let _ = writer.write_all(b"150 Opening LIST\r\n").await;
                            if let Ok((mut ds, _)) = dl.accept().await {
                                let _ = ds
                                    .write_all(
                                        b"-rw-r--r-- 1 ftp ftp 42 Jan 10 12:00 readme.txt\r\n",
                                    )
                                    .await;
                                let _ = ds.shutdown().await;
                            }
                            let _ = writer.write_all(b"226 Done\r\n").await;
                        }
                    }
                    "QUIT" => {
                        let _ = writer.write_all(b"221 Bye\r\n").await;
                        break;
                    }
                    _ => {
                        let _ = writer.write_all(b"500 Unknown\r\n").await;
                    }
                }
            }
        });
        port
    }

    // 1. Bannière multi-lignes + OPTS 500 ignoré + MLSD 502 fallback LIST.
    let ok_port = spawn_compat_server("ok").await;
    let (log_tx, _log_rx) = mpsc::unbounded_channel();
    let backend = FtpBackend::connect(
        &FileConnectRequest {
            protocol: FileTransferProtocol::Ftp,
            host: "127.0.0.1".into(),
            port: ok_port,
            username: "ftp".into(),
            auth: FileAuth::Password(Some(SecretString::new("pass".into()))),
            initial_remote_path: None,
            passive_mode: true,
            accept_invalid_certs: false,
            timeout_secs: 5,
            jump_host: None,
            known_hosts_path: None,
        },
        log_tx,
    )
    .await
    .expect("multiline banner + OPTS 500 must connect");
    let entries = backend.list_dir("/").await.expect("fallback LIST works");
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].name, "readme.txt");
    backend.disconnect().await.expect("disconnect");

    // 2. Erreur 530 ne doit jamais contenir "SSH".
    let bad_port = spawn_compat_server("bad_auth").await;
    let (log_tx2, _log_rx2) = mpsc::unbounded_channel();
    let err_auth = match FtpBackend::connect(
        &FileConnectRequest {
            protocol: FileTransferProtocol::Ftp,
            host: "127.0.0.1".into(),
            port: bad_port,
            username: "ftp".into(),
            auth: FileAuth::Password(Some(SecretString::new("wrong".into()))),
            initial_remote_path: None,
            passive_mode: true,
            accept_invalid_certs: false,
            timeout_secs: 5,
            jump_host: None,
            known_hosts_path: None,
        },
        log_tx2,
    )
    .await
    {
        Ok(_) => panic!("expected auth error"),
        Err(e) => e,
    };
    assert!(matches!(err_auth, ProtocolError::AuthFailed(_)));
    assert!(!err_auth.to_string().contains("SSH"));

    // 3. Erreur 421 ne doit jamais contenir "SSH".
    let limit_port = spawn_compat_server("too_many").await;
    let (log_tx3, _log_rx3) = mpsc::unbounded_channel();
    let err_limit = match FtpBackend::connect(
        &FileConnectRequest {
            protocol: FileTransferProtocol::Ftp,
            host: "127.0.0.1".into(),
            port: limit_port,
            username: "ftp".into(),
            auth: FileAuth::Password(None),
            initial_remote_path: None,
            passive_mode: true,
            accept_invalid_certs: false,
            timeout_secs: 5,
            jump_host: None,
            known_hosts_path: None,
        },
        log_tx3,
    )
    .await
    {
        Ok(_) => panic!("expected 421 error"),
        Err(e) => e,
    };
    assert!(matches!(err_limit, ProtocolError::ConnectionFailed(_)));
    assert!(!err_limit.to_string().contains("SSH"));
}
