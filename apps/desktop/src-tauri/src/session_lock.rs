use std::sync::atomic::Ordering;
use std::time::Duration;

use malvision_core::VaultProtection;
use malvision_vault::VaultStatus;
use tauri::{AppHandle, Emitter, Manager};

use crate::state::AppState;

pub fn lock_all_protected_vaults(app: &AppHandle, reason: &str) -> usize {
    let state = app.state::<AppState>();
    let mut locked_count = 0usize;

    if let Ok(mut mgr) = state.lock_manager() {
        let ids: Vec<_> = mgr
            .registry()
            .vaults()
            .iter()
            .filter(|v| {
                v.protection == VaultProtection::MasterPassword
                    && mgr.status(v.id) == Some(&VaultStatus::Unlocked)
            })
            .map(|v| v.id)
            .collect();

        for id in ids {
            if mgr.lock_vault(id).is_ok() {
                locked_count += 1;
            }
        }
    }

    state.purge_clipboard_if_owned();

    if locked_count > 0 || reason == "manual" || reason == "tray" {
        let _ = app.emit("vaults:locked", ());
        let _ = app.emit("vaults:changed", ());
        let _ = app.emit("app:locked", reason);
    }

    locked_count
}

fn has_unlocked_protected_vault(state: &AppState) -> bool {
    let Ok(mgr) = state.lock_manager() else {
        return false;
    };
    mgr.registry().vaults().iter().any(|v| {
        v.protection == VaultProtection::MasterPassword
            && mgr.status(v.id) == Some(&VaultStatus::Unlocked)
    })
}

pub fn spawn_session_security_watchers(app: AppHandle) {
    #[cfg(windows)]
    win32_wts::spawn_wts_listener(app.clone());

    tauri::async_runtime::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(15));
        let mut locked_for_idle = false;
        loop {
            interval.tick().await;
            let state = app.state::<AppState>();
            let idle_mins = state
                .lock_settings()
                .map(|s| s.idle_lock_minutes)
                .unwrap_or(15);
            if idle_mins == 0 {
                locked_for_idle = false;
                continue;
            }

            let Some(idle_secs) = get_system_idle_secs() else {
                continue;
            };
            let threshold_secs = u64::from(idle_mins) * 60;
            if idle_secs >= threshold_secs {
                if !locked_for_idle && has_unlocked_protected_vault(&state) {
                    lock_all_protected_vaults(&app, "idle");
                    locked_for_idle = true;
                }
            } else {
                locked_for_idle = false;
            }
        }
    });
}

pub fn shutdown_session_lock_watcher(state: &AppState) {
    #[cfg(windows)]
    {
        let raw = state.session_lock_hwnd.swap(0, Ordering::SeqCst);
        if raw != 0 {
            use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
            use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CLOSE};
            unsafe {
                let _ = PostMessageW(Some(HWND(raw as *mut _)), WM_CLOSE, WPARAM(0), LPARAM(0));
            }
        }
    }
    #[cfg(not(windows))]
    let _ = state;
}

#[cfg(windows)]
fn get_system_idle_secs() -> Option<u64> {
    use windows::Win32::System::SystemInformation::GetTickCount;
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};

    let mut info = LASTINPUTINFO {
        cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    let ok = unsafe { GetLastInputInfo(&mut info).as_bool() };
    if !ok {
        return None;
    }
    let now_ticks = unsafe { GetTickCount() };
    let elapsed_ms = now_ticks.wrapping_sub(info.dwTime);
    Some(u64::from(elapsed_ms) / 1000)
}

#[cfg(not(windows))]
fn get_system_idle_secs() -> Option<u64> {
    None
}

#[cfg(windows)]
mod win32_wts {
    use std::sync::OnceLock;
    use std::sync::atomic::Ordering;

    use tauri::{AppHandle, Manager};
    use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::System::RemoteDesktop::{
        NOTIFY_FOR_THIS_SESSION, WTSRegisterSessionNotification, WTSUnRegisterSessionNotification,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW,
        HWND_MESSAGE, MSG, PostQuitMessage, RegisterClassW, TranslateMessage, WINDOW_EX_STYLE,
        WINDOW_STYLE, WM_CLOSE, WM_DESTROY, WM_WTSSESSION_CHANGE, WNDCLASSW, WTS_SESSION_LOCK,
    };
    use windows::core::{PCWSTR, w};

    use super::lock_all_protected_vaults;
    use crate::state::AppState;

    static WTS_APP: OnceLock<AppHandle> = OnceLock::new();

    unsafe extern "system" fn wts_wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match msg {
            WM_WTSSESSION_CHANGE if (wparam.0 as u32) == WTS_SESSION_LOCK => {
                if let Some(app) = WTS_APP.get() {
                    let should_lock = app
                        .state::<AppState>()
                        .lock_settings()
                        .map(|s| s.lock_on_windows_lock)
                        .unwrap_or(true);
                    if should_lock {
                        lock_all_protected_vaults(app, "windows_lock");
                    }
                }
                LRESULT(0)
            }
            WM_CLOSE => {
                unsafe {
                    let _ = WTSUnRegisterSessionNotification(hwnd);
                    let _ = DestroyWindow(hwnd);
                }
                LRESULT(0)
            }
            WM_DESTROY => {
                unsafe {
                    PostQuitMessage(0);
                }
                LRESULT(0)
            }
            _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
        }
    }

    pub fn spawn_wts_listener(app: AppHandle) {
        let _ = WTS_APP.set(app.clone());
        let _ = std::thread::Builder::new()
            .name("malvision-wts-lock".to_string())
            .spawn(move || unsafe {
                let Ok(module) = GetModuleHandleW(PCWSTR::null()) else {
                    return;
                };
                let hinstance = HINSTANCE(module.0);
                let class_name = w!("MalvisionWtsSessionWatcher");

                let wc = WNDCLASSW {
                    lpfnWndProc: Some(wts_wnd_proc),
                    hInstance: hinstance,
                    lpszClassName: class_name,
                    ..Default::default()
                };
                let _ = RegisterClassW(&wc);

                let Ok(hwnd) = CreateWindowExW(
                    WINDOW_EX_STYLE(0),
                    class_name,
                    w!("MalvisionSessionWatcher"),
                    WINDOW_STYLE(0),
                    0,
                    0,
                    0,
                    0,
                    Some(HWND_MESSAGE),
                    None,
                    Some(hinstance),
                    None,
                ) else {
                    return;
                };

                if WTSRegisterSessionNotification(hwnd, NOTIFY_FOR_THIS_SESSION).is_err() {
                    let _ = DestroyWindow(hwnd);
                    return;
                }

                app.state::<AppState>()
                    .session_lock_hwnd
                    .store(hwnd.0 as isize, Ordering::SeqCst);

                let mut msg = MSG::default();
                while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }

                app.state::<AppState>()
                    .session_lock_hwnd
                    .store(0, Ordering::SeqCst);
            });
    }
}
