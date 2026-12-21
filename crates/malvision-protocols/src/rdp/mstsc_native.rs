use std::ffi::c_void;
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;

use malvision_core::KeyboardHookMode;
use uuid::Uuid;
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Security::Credentials::{
    CRED_FLAGS, CRED_PERSIST_SESSION, CRED_TYPE_GENERIC, CREDENTIALW, CredDeleteW, CredWriteW,
};
use windows::Win32::System::Threading::{
    CreateProcessW, PROCESS_INFORMATION, STARTUPINFOW, WaitForSingleObject,
};
use windows_core::{PCWSTR, PWSTR};
use zeroize::Zeroize;

use crate::error::{ProtocolError, ProtocolResult};
use crate::rdp::config::{RdpSessionConfig, resolve_rdp_identity};

#[derive(Debug, Clone)]
pub struct NativeMstscLaunch {
    pub pid: u32,
    pub rdp_file_path: PathBuf,
    pub credential_injected: bool,
}

/// Construit le contenu `.rdp` pour `mstsc.exe` en multi-écrans sans jamais inclure le mot de passe en clair.
#[must_use]
pub fn build_rdp_file_content(config: &RdpSessionConfig) -> String {
    let address = if config.host.contains(':') && !config.host.starts_with('[') {
        format!("[{}]:{}", config.host, config.port)
    } else {
        format!("{}:{}", config.host, config.port)
    };
    let keyboard_hook = match config.keyboard_hook_mode {
        KeyboardHookMode::OnLocal => 0,
        KeyboardHookMode::OnRemote => 1,
        KeyboardHookMode::InFullScreenOnly => 2,
    };

    let mut lines = vec![
        format!("full address:s:{address}"),
        "use multimon:i:1".to_string(),
        "screen mode id:i:2".to_string(),
        "smart sizing:i:0".to_string(),
        format!(
            "redirectclipboard:i:{}",
            i32::from(config.redirect_clipboard)
        ),
        if config.redirect_drives {
            "drivestoredirect:s:*".to_string()
        } else {
            "redirectdrives:i:0".to_string()
        },
        format!("audiomode:i:{}", if config.redirect_audio { 0 } else { 2 }),
        format!("redirectprinters:i:{}", i32::from(config.redirect_printers)),
        format!("keyboardhook:i:{keyboard_hook}"),
        "enablecredsspsupport:i:1".to_string(),
        "prompt for credentials:i:0".to_string(),
        "authentication level:i:2".to_string(),
    ];

    let (domain, user) = resolve_rdp_identity(Some(&config.username), Some(&config.domain));
    if !user.is_empty() {
        let full_user = if domain.is_empty() {
            user
        } else {
            format!("{domain}\\{user}")
        };
        lines.push(format!("username:s:{full_user}"));
    }

    if let Some(gw) = config
        .gateway_host
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        lines.push(format!("gatewayhostname:s:{gw}"));
        lines.push("gatewayusagemethod:i:2".to_string());
        lines.push("gatewayprofileusagemethod:i:1".to_string());
        lines.push("gatewaycredentialssource:i:4".to_string());
    }

    lines.join("\r\n") + "\r\n"
}

fn to_wide_nul(s: &str) -> Vec<u16> {
    let mut w: Vec<u16> = s.encode_utf16().collect();
    w.push(0);
    w
}

fn resolve_mstsc_path() -> PathBuf {
    let sys_root = std::env::var_os("SystemRoot")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    sys_root.join("System32").join("mstsc.exe")
}

fn write_ephemeral_rdp_cred(config: &RdpSessionConfig) -> ProtocolResult<Option<String>> {
    let Some(secret) = config.password.as_ref() else {
        return Ok(None);
    };
    let pwd = secret.expose_secret();
    if pwd.is_empty() {
        return Ok(None);
    }

    let target = format!("TERMSRV/{}", config.host);
    let mut target_w = to_wide_nul(&target);
    let (domain, user) = resolve_rdp_identity(Some(&config.username), Some(&config.domain));
    let full_user = if domain.is_empty() {
        user
    } else {
        format!("{domain}\\{user}")
    };
    let mut user_w = to_wide_nul(&full_user);

    let mut pwd_utf16: Vec<u16> = pwd.encode_utf16().collect();
    let mut blob_bytes: Vec<u8> = pwd_utf16.iter().flat_map(|u| u.to_le_bytes()).collect();
    pwd_utf16.zeroize();

    let cred = CREDENTIALW {
        Flags: CRED_FLAGS(0),
        Type: CRED_TYPE_GENERIC,
        TargetName: PWSTR(target_w.as_mut_ptr()),
        CredentialBlobSize: blob_bytes.len() as u32,
        CredentialBlob: blob_bytes.as_mut_ptr(),
        Persist: CRED_PERSIST_SESSION,
        UserName: if full_user.is_empty() {
            PWSTR::null()
        } else {
            PWSTR(user_w.as_mut_ptr())
        },
        ..Default::default()
    };

    let write_res = unsafe { CredWriteW(&cred, 0) };
    blob_bytes.zeroize();
    user_w.zeroize();
    target_w.zeroize();

    write_res.map_err(|e| ProtocolError::Rdp(format!("Échec CredWriteW pour mstsc.exe : {e}")))?;
    Ok(Some(target))
}

/// Lance `mstsc.exe` sur un fichier `.rdp` temporaire avec injection éphémère CredMan (nettoyée automatiquement).
pub fn launch_native_mstsc_multimon(
    config: &RdpSessionConfig,
) -> ProtocolResult<NativeMstscLaunch> {
    let mstsc_exe = resolve_mstsc_path();
    let rdp_file_path =
        std::env::temp_dir().join(format!("malvision_v2_rdp_{}.rdp", Uuid::now_v7()));
    let content = build_rdp_file_content(config);
    std::fs::write(&rdp_file_path, content.as_bytes()).map_err(|e| {
        ProtocolError::Rdp(format!(
            "Impossible d'écrire le fichier .rdp temporaire : {e}"
        ))
    })?;

    let cred_target = match write_ephemeral_rdp_cred(config) {
        Ok(target) => target,
        Err(err) => {
            let _ = std::fs::remove_file(&rdp_file_path);
            return Err(err);
        }
    };

    let mut cmd_str = format!(
        "\"{}\" \"{}\" /multimon",
        mstsc_exe.display(),
        rdp_file_path.display()
    );
    let mut cmd_w = to_wide_nul(&cmd_str);
    cmd_str.zeroize();

    let mut exe_w: Vec<u16> = mstsc_exe.as_os_str().encode_wide().collect();
    exe_w.push(0);

    let startup_info = STARTUPINFOW {
        cb: std::mem::size_of::<STARTUPINFOW>() as u32,
        ..Default::default()
    };
    let mut proc_info = PROCESS_INFORMATION::default();

    let res = unsafe {
        CreateProcessW(
            PCWSTR(exe_w.as_ptr()),
            Some(PWSTR(cmd_w.as_mut_ptr())),
            None,
            None,
            false,
            Default::default(),
            None,
            PCWSTR::null(),
            &startup_info,
            &mut proc_info,
        )
    };
    cmd_w.zeroize();

    if let Err(err) = res {
        if let Some(ref target) = cred_target {
            let mut target_w = to_wide_nul(target);
            unsafe {
                let _ = CredDeleteW(PCWSTR(target_w.as_ptr()), CRED_TYPE_GENERIC, None);
            }
            target_w.zeroize();
        }
        let _ = std::fs::remove_file(&rdp_file_path);
        return Err(ProtocolError::Rdp(format!(
            "Échec lancement mstsc.exe : {}",
            err.message()
        )));
    }

    let pid = proc_info.dwProcessId;
    let h_process_raw = proc_info.hProcess.0 as usize;
    unsafe {
        let _ = CloseHandle(proc_info.hThread);
    }

    let cleanup_path = rdp_file_path.clone();
    let cleanup_cred = cred_target.clone();
    std::thread::spawn(move || {
        let h_proc = HANDLE(h_process_raw as *mut c_void);
        if !h_proc.is_invalid() {
            unsafe {
                let _ = WaitForSingleObject(h_proc, 12_000);
                let _ = CloseHandle(h_proc);
            }
        } else {
            std::thread::sleep(std::time::Duration::from_secs(12));
        }

        if let Some(target) = cleanup_cred {
            let mut target_w = to_wide_nul(&target);
            unsafe {
                let _ = CredDeleteW(PCWSTR(target_w.as_ptr()), CRED_TYPE_GENERIC, None);
            }
            target_w.zeroize();
        }
        let _ = std::fs::remove_file(cleanup_path);
    });

    Ok(NativeMstscLaunch {
        pid,
        rdp_file_path,
        credential_injected: cred_target.is_some(),
    })
}
