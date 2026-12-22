use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use tauri::{AppHandle, Emitter, Manager};

use crate::rdp_manager::hide_all_rdp_sessions;
use crate::state::AppState;
use crate::web_manager::hide_all_web_sessions;

#[path = "session_lock_policy.rs"]
mod policy;

pub use policy::{
    LockOutcome, LockTrigger, WM_POWERBROADCAST_MSG, apply_vault_lock_policy,
    classify_system_lock_event, evaluate_idle_tick,
};
#[cfg(test)]
pub use policy::{
    PBT_APMSUSPEND_EVT, WM_WTSSESSION_CHANGE_MSG, WTS_CONSOLE_DISCONNECT_EVT,
    WTS_REMOTE_DISCONNECT_EVT, WTS_SESSION_LOCK_EVT,
};

pub fn trigger_vault_lock(app: &AppHandle, trigger: LockTrigger) -> LockOutcome {
    let state = app.state::<AppState>();
    let settings = state.lock_settings().map(|s| s.clone()).unwrap_or_default();
    let outcome = if let Ok(mut mgr) = state.lock_manager() {
        apply_vault_lock_policy(&mut mgr, &settings, trigger)
    } else {
        LockOutcome {
            locked_count: 0,
            remaining_unlocked: 0,
            should_show_lock_screen: false,
        }
    };

    tracing::info!(
        "Vault lock triggered: reason={}, locked_count={}, remaining_unlocked={}",
        trigger.reason_str(),
        outcome.locked_count,
        outcome.remaining_unlocked
    );

    if outcome.locked_count == 0 && !outcome.should_show_lock_screen {
        return outcome;
    }

    state.purge_clipboard_if_owned();

    if !outcome.should_show_lock_screen {
        let _ = app.emit("vaults:changed", ());
        let _ = app.emit("workspace:changed", ());
        return outcome;
    }

    state.app_locked.store(true, Ordering::SeqCst);
    hide_all_rdp_sessions(app);
    hide_all_web_sessions(app);

    let _ = app.emit("vaults:locked", ());
    let _ = app.emit("vaults:changed", ());
    let _ = app.emit("app:locked", trigger.reason_str());

    outcome
}

pub fn lock_application(app: &AppHandle, reason: &str) -> usize {
    let trigger = match reason {
        "tray" => LockTrigger::TrayMinimize,
        "idle" | "idle_timeout" => LockTrigger::IdleTimeout,
        "windows_lock" => LockTrigger::WindowsSessionLock,
        "console_disconnect" => LockTrigger::WindowsConsoleDisconnect,
        "remote_disconnect" => LockTrigger::WindowsRemoteDisconnect,
        "system_suspend" => LockTrigger::SystemSuspend,
        _ => LockTrigger::Manual,
    };
    trigger_vault_lock(app, trigger).locked_count
}

fn has_active_unlocked_session(state: &AppState) -> bool {
    if state.app_locked.load(Ordering::SeqCst) {
        return false;
    }
    let Ok(mgr) = state.lock_manager() else {
        return false;
    };
    !mgr.registry().vaults().is_empty() && mgr.unlocked_vault_count() > 0
}

pub fn spawn_session_security_watchers(app: AppHandle) {
    #[cfg(windows)]
    win32_wts::spawn_wts_listener(app.clone());

    tauri::async_runtime::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(15));
        let mut locked_for_idle = false;
        let settings_notify = {
            let state = app.state::<AppState>();
            Arc::clone(&state.settings_notify)
        };
        loop {
            tokio::select! {
                _ = interval.tick() => {}
                () = settings_notify.notified() => {}
            }
            let state = app.state::<AppState>();
            let idle_mins = state
                .lock_settings()
                .map(|s| s.idle_lock_minutes)
                .unwrap_or(0);
            if idle_mins == 0 {
                locked_for_idle = false;
                continue;
            }

            let Some(idle_secs) = get_system_idle_secs() else {
                continue;
            };
            let (should_lock, next_flag) =
                evaluate_idle_tick(idle_mins, idle_secs, locked_for_idle);
            locked_for_idle = next_flag;
            if should_lock && has_active_unlocked_session(&state) {
                trigger_vault_lock(&app, LockTrigger::IdleTimeout);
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
        CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, MSG,
        PostQuitMessage, RegisterClassW, TranslateMessage, WINDOW_STYLE, WM_CLOSE, WM_DESTROY,
        WNDCLASSW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    };
    use windows::core::{PCWSTR, w};

    use super::{WM_POWERBROADCAST_MSG, classify_system_lock_event, trigger_vault_lock};
    use crate::state::AppState;

    static WTS_APP: OnceLock<AppHandle> = OnceLock::new();

    unsafe extern "system" fn wts_wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if let Some(trigger) = classify_system_lock_event(msg, wparam.0) {
            if let Some(app) = WTS_APP.get() {
                trigger_vault_lock(app, trigger);
            }
            return if msg == WM_POWERBROADCAST_MSG {
                LRESULT(1)
            } else {
                LRESULT(0)
            };
        }
        match msg {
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

                // Fenêtre top-level cachée (non HWND_MESSAGE) afin de recevoir à la fois
                // `WM_WTSSESSION_CHANGE` et les broadcasts `WM_POWERBROADCAST` (`PBT_APMSUSPEND`).
                let Ok(hwnd) = CreateWindowExW(
                    WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                    class_name,
                    w!("MalvisionSessionWatcher"),
                    WINDOW_STYLE(0),
                    0,
                    0,
                    0,
                    0,
                    None,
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

#[cfg(test)]
#[path = "session_lock_tests.rs"]
mod tests;
