use std::path::Path;

use malvision_core::validation::sanitize_remote_id;
use malvision_crypto::SecretString;
use serde::{Deserialize, Serialize};
use zeroize::Zeroize;

use crate::error::{ProtocolError, ProtocolResult};
use crate::external::detect::validate_executable_path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExternalAppKind {
    AnyDesk,
    RustDesk,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExternalPasswordMode {
    StdinPipe,
    ClipboardRecommended,
    CliOptIn,
    None,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExternalLaunchOutcome {
    pub pid: u32,
    pub executable_path: String,
    pub password_mode: ExternalPasswordMode,
}

#[must_use]
pub fn quote_win32_arg(arg: &str) -> String {
    let mut out = String::with_capacity(arg.len() + 2);
    out.push('"');
    let mut backslashes = 0usize;
    for ch in arg.chars() {
        if ch == '\\' {
            backslashes += 1;
        } else if ch == '"' {
            for _ in 0..(backslashes * 2 + 1) {
                out.push('\\');
            }
            backslashes = 0;
            out.push('"');
        } else {
            for _ in 0..backslashes {
                out.push('\\');
            }
            backslashes = 0;
            out.push(ch);
        }
    }
    for _ in 0..(backslashes * 2) {
        out.push('\\');
    }
    out.push('"');
    out
}

pub fn build_anydesk_command_line(
    exe_path: &Path,
    remote_id: &str,
    with_password: bool,
) -> ProtocolResult<Vec<u16>> {
    let safe_id =
        sanitize_remote_id(remote_id).map_err(|e| ProtocolError::ExternalApp(e.to_string()))?;
    let mut cmd = format!("\"{}\" \"{safe_id}\"", exe_path.display());
    if with_password {
        cmd.push_str(" --with-password");
    }
    let mut utf16: Vec<u16> = cmd.encode_utf16().collect();
    cmd.zeroize();
    utf16.push(0);
    Ok(utf16)
}

pub fn build_rustdesk_command_line(
    exe_path: &Path,
    remote_id: &str,
    password: Option<&SecretString>,
    allow_cli_password: bool,
) -> ProtocolResult<(Vec<u16>, ExternalPasswordMode)> {
    let safe_id =
        sanitize_remote_id(remote_id).map_err(|e| ProtocolError::ExternalApp(e.to_string()))?;
    let mut cmd = format!("\"{}\" --connect \"{safe_id}\"", exe_path.display());
    let mut mode = ExternalPasswordMode::None;

    if let Some(secret) = password {
        let pwd = secret.expose_secret();
        if !pwd.is_empty() {
            if allow_cli_password {
                if pwd.chars().any(|c| c == '\r' || c == '\n' || c == '\0') {
                    return Err(ProtocolError::ExternalApp(
                        "Le mot de passe contient des caractères de contrôle interdits en CLI"
                            .into(),
                    ));
                }
                cmd.push_str(" --password ");
                cmd.push_str(&quote_win32_arg(pwd));
                mode = ExternalPasswordMode::CliOptIn;
            } else {
                mode = ExternalPasswordMode::ClipboardRecommended;
            }
        }
    }

    let mut utf16: Vec<u16> = cmd.encode_utf16().collect();
    cmd.zeroize();
    utf16.push(0);
    Ok((utf16, mode))
}

pub fn launch_anydesk(
    exe_path: &Path,
    remote_id: &str,
    password: Option<&SecretString>,
) -> ProtocolResult<ExternalLaunchOutcome> {
    let valid_exe = validate_executable_path(exe_path)?;
    let secret_opt = password.filter(|p| !p.expose_secret().is_empty());
    let mut cmd = build_anydesk_command_line(&valid_exe, remote_id, secret_opt.is_some())?;

    let pid = match secret_opt {
        Some(secret) => launch_with_stdin_pipe(&valid_exe, &mut cmd, secret.expose_secret())?,
        None => launch_process_direct(&valid_exe, &mut cmd)?,
    };
    cmd.zeroize();

    Ok(ExternalLaunchOutcome {
        pid,
        executable_path: valid_exe.to_string_lossy().to_string(),
        password_mode: if secret_opt.is_some() {
            ExternalPasswordMode::StdinPipe
        } else {
            ExternalPasswordMode::None
        },
    })
}

pub fn launch_rustdesk(
    exe_path: &Path,
    remote_id: &str,
    password: Option<&SecretString>,
    allow_cli_password: bool,
) -> ProtocolResult<ExternalLaunchOutcome> {
    let valid_exe = validate_executable_path(exe_path)?;
    let (mut cmd, password_mode) =
        build_rustdesk_command_line(&valid_exe, remote_id, password, allow_cli_password)?;
    let pid = launch_process_direct(&valid_exe, &mut cmd)?;
    cmd.zeroize();

    Ok(ExternalLaunchOutcome {
        pid,
        executable_path: valid_exe.to_string_lossy().to_string(),
        password_mode,
    })
}

#[cfg(windows)]
fn launch_with_stdin_pipe(
    exe_path: &Path,
    cmd_buf: &mut [u16],
    stdin_secret: &str,
) -> ProtocolResult<u32> {
    use std::os::windows::ffi::OsStrExt;
    use windows::Win32::Foundation::{
        CloseHandle, HANDLE, HANDLE_FLAG_INHERIT, HANDLE_FLAGS, SetHandleInformation,
    };
    use windows::Win32::Security::SECURITY_ATTRIBUTES;
    use windows::Win32::Storage::FileSystem::WriteFile;
    use windows::Win32::System::Pipes::CreatePipe;
    use windows::Win32::System::Threading::{
        CreateProcessW, PROCESS_INFORMATION, STARTF_USESTDHANDLES, STARTUPINFOW,
    };
    use windows_core::{PCWSTR, PWSTR};

    unsafe {
        let mut read_pipe = HANDLE::default();
        let mut write_pipe = HANDLE::default();
        let sa = SECURITY_ATTRIBUTES {
            nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: std::ptr::null_mut(),
            bInheritHandle: true.into(),
        };
        CreatePipe(&mut read_pipe, &mut write_pipe, Some(&sa), 0).map_err(|e| {
            ProtocolError::ExternalApp(format!("Échec CreatePipe pour AnyDesk : {e}"))
        })?;
        let _ = SetHandleInformation(write_pipe, HANDLE_FLAG_INHERIT.0, HANDLE_FLAGS(0));

        let startup_info = STARTUPINFOW {
            cb: std::mem::size_of::<STARTUPINFOW>() as u32,
            hStdInput: read_pipe,
            dwFlags: STARTF_USESTDHANDLES,
            ..Default::default()
        };
        let mut process_info = PROCESS_INFORMATION::default();
        let mut app_name_w: Vec<u16> = exe_path.as_os_str().encode_wide().collect();
        app_name_w.push(0);
        let working_dir_w = exe_path.parent().map(|dir| {
            let mut w: Vec<u16> = dir.as_os_str().encode_wide().collect();
            w.push(0);
            w
        });
        let lp_working_dir = working_dir_w
            .as_ref()
            .map(|w| PCWSTR(w.as_ptr()))
            .unwrap_or(PCWSTR::null());

        let res = CreateProcessW(
            PCWSTR(app_name_w.as_ptr()),
            Some(PWSTR(cmd_buf.as_mut_ptr())),
            None,
            None,
            true,
            Default::default(),
            None,
            lp_working_dir,
            &startup_info,
            &mut process_info,
        );
        let _ = CloseHandle(read_pipe);

        if let Err(err) = res {
            let _ = CloseHandle(write_pipe);
            return Err(ProtocolError::ExternalApp(format!(
                "Échec CreateProcessW '{}' : {}",
                exe_path.display(),
                err.message()
            )));
        }

        let mut pwd_bytes = stdin_secret.as_bytes().to_vec();
        pwd_bytes.push(b'\n');
        let mut written = 0u32;
        let _ = WriteFile(write_pipe, Some(&pwd_bytes), Some(&mut written), None);
        let _ = CloseHandle(write_pipe);
        pwd_bytes.zeroize();

        let pid = process_info.dwProcessId;
        let _ = CloseHandle(process_info.hThread);
        let _ = CloseHandle(process_info.hProcess);
        Ok(pid)
    }
}

#[cfg(windows)]
fn launch_process_direct(exe_path: &Path, cmd_buf: &mut [u16]) -> ProtocolResult<u32> {
    use std::os::windows::ffi::OsStrExt;
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{CreateProcessW, PROCESS_INFORMATION, STARTUPINFOW};
    use windows_core::{PCWSTR, PWSTR};

    unsafe {
        let startup_info = STARTUPINFOW {
            cb: std::mem::size_of::<STARTUPINFOW>() as u32,
            ..Default::default()
        };
        let mut process_info = PROCESS_INFORMATION::default();
        let mut app_name_w: Vec<u16> = exe_path.as_os_str().encode_wide().collect();
        app_name_w.push(0);
        let working_dir_w = exe_path.parent().map(|dir| {
            let mut w: Vec<u16> = dir.as_os_str().encode_wide().collect();
            w.push(0);
            w
        });
        let lp_working_dir = working_dir_w
            .as_ref()
            .map(|w| PCWSTR(w.as_ptr()))
            .unwrap_or(PCWSTR::null());

        CreateProcessW(
            PCWSTR(app_name_w.as_ptr()),
            Some(PWSTR(cmd_buf.as_mut_ptr())),
            None,
            None,
            false,
            Default::default(),
            None,
            lp_working_dir,
            &startup_info,
            &mut process_info,
        )
        .map_err(|e| {
            ProtocolError::ExternalApp(format!(
                "Échec CreateProcessW '{}' : {}",
                exe_path.display(),
                e.message()
            ))
        })?;

        let pid = process_info.dwProcessId;
        let _ = CloseHandle(process_info.hThread);
        let _ = CloseHandle(process_info.hProcess);
        Ok(pid)
    }
}

#[cfg(not(windows))]
fn launch_with_stdin_pipe(_: &Path, _: &mut [u16], _: &str) -> ProtocolResult<u32> {
    Err(ProtocolError::ExternalApp(
        "Supporté uniquement sur Windows".into(),
    ))
}

#[cfg(not(windows))]
fn launch_process_direct(_: &Path, _: &mut [u16]) -> ProtocolResult<u32> {
    Err(ProtocolError::ExternalApp(
        "Supporté uniquement sur Windows".into(),
    ))
}
