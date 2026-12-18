use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

#[cfg(windows)]
use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0};
#[cfg(windows)]
use windows::Win32::Security::{
    DuplicateTokenEx, SecurityImpersonation, TOKEN_ASSIGN_PRIMARY, TOKEN_DUPLICATE, TOKEN_QUERY,
    TokenPrimary,
};
#[cfg(windows)]
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
#[cfg(windows)]
use windows::Win32::System::Threading::{
    CreateProcessWithTokenW, LOGON_WITH_PROFILE, OpenProcess, OpenProcessToken,
    PROCESS_CREATION_FLAGS, PROCESS_NAME_WIN32, PROCESS_QUERY_INFORMATION,
    PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE,
    QueryFullProcessImageNameW, STARTUPINFOW, TerminateProcess, WaitForSingleObject,
};
#[cfg(windows)]
use windows::Win32::UI::WindowsAndMessaging::{GetShellWindow, GetWindowThreadProcessId};
#[cfg(windows)]
use windows_core::{PCWSTR, PWSTR};

#[cfg(windows)]
fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(windows)]
fn wait_for_pid_exit(pid: u32, timeout: Duration) -> bool {
    let handle = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, false, pid) };
    let Ok(h) = handle else {
        return true;
    };
    let res = unsafe { WaitForSingleObject(h, timeout.as_millis().min(u32::MAX as u128) as u32) };
    let _ = unsafe { CloseHandle(h) };
    res == WAIT_OBJECT_0
}

#[cfg(windows)]
fn process_image_path(pid: u32) -> Option<PathBuf> {
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.ok()?;
    let mut buf = vec![0u16; 1024];
    let mut size = buf.len() as u32;
    let ok = unsafe {
        QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &mut size,
        )
    }
    .is_ok();
    let _ = unsafe { CloseHandle(handle) };
    if !ok || size == 0 {
        return None;
    }
    Some(PathBuf::from(String::from_utf16_lossy(
        &buf[..size as usize],
    )))
}

#[cfg(windows)]
fn paths_match_prefix(image_path: &Path, target_dir: &Path) -> bool {
    let img = image_path
        .to_string_lossy()
        .replace('/', "\\")
        .to_lowercase();
    let mut dir = target_dir
        .to_string_lossy()
        .replace('/', "\\")
        .to_lowercase();
    if !dir.ends_with('\\') {
        dir.push('\\');
    }
    img.starts_with(&dir)
}

#[cfg(windows)]
pub fn stop_malvision_processes(target_dir: &Path, wait_pid: Option<u32>) -> Result<(), String> {
    if let Some(pid) = wait_pid
        && pid != std::process::id()
    {
        let _ = wait_for_pid_exit(pid, Duration::from_secs(8));
    }

    let current_pid = std::process::id();
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }
        .map_err(|e| format!("Échec énumération processus : {e}"))?;

    let mut entry = PROCESSENTRY32W {
        dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };

    let mut matching_pids = Vec::new();
    let mut has_entry = unsafe { Process32FirstW(snapshot, &mut entry) }.is_ok();
    while has_entry {
        let len = entry
            .szExeFile
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(entry.szExeFile.len());
        let name = String::from_utf16_lossy(&entry.szExeFile[..len]).to_lowercase();
        let pid = entry.th32ProcessID;

        if pid != current_pid
            && (name == "malvision.exe" || name == "malvision-desktop.exe")
            && let Some(img) = process_image_path(pid)
            && paths_match_prefix(&img, target_dir)
        {
            matching_pids.push(pid);
        }
        has_entry = unsafe { Process32NextW(snapshot, &mut entry) }.is_ok();
    }
    let _ = unsafe { CloseHandle(snapshot) };

    for pid in matching_pids {
        if let Ok(h) = unsafe { OpenProcess(PROCESS_TERMINATE | PROCESS_SYNCHRONIZE, false, pid) } {
            let _ = unsafe { TerminateProcess(h, 0) };
            let _ = unsafe { WaitForSingleObject(h, 5000) };
            let _ = unsafe { CloseHandle(h) };
        }
    }

    wait_for_files_unlocked(target_dir, Duration::from_secs(5));
    Ok(())
}

#[cfg(not(windows))]
pub fn stop_malvision_processes(_target_dir: &Path, _wait_pid: Option<u32>) -> Result<(), String> {
    Ok(())
}

pub fn wait_for_files_unlocked(target_dir: &Path, timeout: Duration) {
    let deadline = Instant::now() + timeout;
    let watch = ["Malvision.exe", "WebView2Loader.dll"];
    while Instant::now() < deadline {
        let mut all_free = true;
        for name in watch {
            let path = target_dir.join(name);
            if path.exists()
                && fs::OpenOptions::new()
                    .read(true)
                    .write(true)
                    .open(&path)
                    .is_err()
            {
                all_free = false;
                break;
            }
        }
        if all_free {
            return;
        }
        std::thread::sleep(Duration::from_millis(150));
    }
}

#[cfg(windows)]
fn try_launch_via_shell_token(exe_path: &Path) -> Result<(), String> {
    let shell_hwnd = unsafe { GetShellWindow() };
    if shell_hwnd.0.is_null() {
        return Err("Fenêtre Explorer introuvable".to_string());
    }
    let mut shell_pid: u32 = 0;
    unsafe { GetWindowThreadProcessId(shell_hwnd, Some(&mut shell_pid)) };
    if shell_pid == 0 {
        return Err("PID Explorer introuvable".to_string());
    }

    let shell_proc = unsafe { OpenProcess(PROCESS_QUERY_INFORMATION, false, shell_pid) }
        .map_err(|e| format!("OpenProcess(Explorer) échoué : {e}"))?;

    let mut shell_token = HANDLE::default();
    let open_tok = unsafe { OpenProcessToken(shell_proc, TOKEN_DUPLICATE, &mut shell_token) };
    let _ = unsafe { CloseHandle(shell_proc) };
    open_tok.map_err(|e| format!("OpenProcessToken(Explorer) échoué : {e}"))?;

    let mut primary_token = HANDLE::default();
    let dup = unsafe {
        DuplicateTokenEx(
            shell_token,
            TOKEN_ASSIGN_PRIMARY | TOKEN_DUPLICATE | TOKEN_QUERY,
            None,
            SecurityImpersonation,
            TokenPrimary,
            &mut primary_token,
        )
    };
    let _ = unsafe { CloseHandle(shell_token) };
    dup.map_err(|e| format!("DuplicateTokenEx échoué : {e}"))?;

    let app_w = to_wide_null(&exe_path.to_string_lossy());
    let work_dir = exe_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .to_string_lossy()
        .into_owned();
    let work_w = to_wide_null(&work_dir);
    let startup = STARTUPINFOW {
        cb: std::mem::size_of::<STARTUPINFOW>() as u32,
        ..Default::default()
    };
    let mut proc_info = windows::Win32::System::Threading::PROCESS_INFORMATION::default();
    let created = unsafe {
        CreateProcessWithTokenW(
            primary_token,
            LOGON_WITH_PROFILE,
            PCWSTR(app_w.as_ptr()),
            None,
            PROCESS_CREATION_FLAGS(0),
            None,
            PCWSTR(work_w.as_ptr()),
            &startup,
            &mut proc_info,
        )
    };
    let _ = unsafe { CloseHandle(primary_token) };
    created.map_err(|e| format!("CreateProcessWithTokenW échoué : {e}"))?;

    let _ = unsafe { CloseHandle(proc_info.hThread) };
    let _ = unsafe { CloseHandle(proc_info.hProcess) };
    Ok(())
}

#[cfg(windows)]
pub fn launch_non_elevated(exe_path: &Path) -> Result<(), String> {
    if !exe_path.exists() {
        return Err(format!("Exécutable introuvable : {}", exe_path.display()));
    }
    if try_launch_via_shell_token(exe_path).is_ok() {
        return Ok(());
    }
    std::process::Command::new("explorer.exe")
        .arg(exe_path)
        .spawn()
        .map_err(|e| format!("Impossible de relancer Malvision : {e}"))?;
    Ok(())
}

#[cfg(not(windows))]
pub fn launch_non_elevated(_exe_path: &Path) -> Result<(), String> {
    Ok(())
}
