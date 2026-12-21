use tauri::{AppHandle, Manager};

/// Restores OS keyboard focus to the main WebView2 DOM after hiding native child surfaces
/// (RDP `MsTscAx` or child WebView2 tabs) so overlays like `CommandPalette` receive keystrokes immediately.
pub fn restore_main_webview_focus_on_main(app: &AppHandle, window_label: &str) {
    if let Some(win) = app.get_window(window_label) {
        let _ = win.set_focus();
    }
    if let Some(wv) = app.get_webview(window_label) {
        let _ = wv.set_focus();
    }
    #[cfg(windows)]
    win32_focus::ensure_webview_child_focus(app, window_label);
}

/// Schedules focus restoration on the Tauri main thread.
pub fn restore_main_webview_focus(app: &AppHandle, window_label: &str) {
    let app_clone = app.clone();
    let label_owned = window_label.to_string();
    let _ = app.run_on_main_thread(move || {
        restore_main_webview_focus_on_main(&app_clone, &label_owned);
    });
}

#[tauri::command]
pub async fn focus_main_webview(
    window_label: Option<String>,
    app: AppHandle,
) -> Result<(), String> {
    let label = window_label.unwrap_or_else(|| "main".to_string());
    let app_clone = app.clone();
    crate::rdp_manager::run_on_main_async(&app, move || {
        restore_main_webview_focus_on_main(&app_clone, &label);
        Ok(())
    })
    .await
}

#[cfg(windows)]
mod win32_focus {
    use tauri::{AppHandle, Manager};
    use windows::Win32::Foundation::{HWND, LPARAM};
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetFocus, SetFocus};
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumChildWindows, GetClassNameW, IsChild, IsWindowVisible,
    };
    use windows::core::BOOL;

    struct SearchCtx {
        target: Option<HWND>,
    }

    unsafe extern "system" fn find_webview_child_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let ctx = unsafe { &mut *(lparam.0 as *mut SearchCtx) };
        let visible = unsafe { IsWindowVisible(hwnd).as_bool() };
        if !visible {
            return BOOL(1);
        }
        let mut buf = [0u16; 64];
        let len = unsafe { GetClassNameW(hwnd, &mut buf) };
        if len <= 0 {
            return BOOL(1);
        }
        let cls = String::from_utf16_lossy(&buf[..len as usize]);
        if cls == "Chrome_WidgetWin_1" || cls == "Chrome_WidgetWin_0" || cls == "WRY_WEBVIEW" {
            ctx.target = Some(hwnd);
            return BOOL(0);
        }
        BOOL(1)
    }

    pub fn ensure_webview_child_focus(app: &AppHandle, window_label: &str) {
        let Some(win) = app.get_window(window_label) else {
            return;
        };
        let Ok(raw_hwnd) = win.hwnd() else {
            return;
        };
        let parent = HWND(raw_hwnd.0);
        unsafe {
            let current = GetFocus();
            let already_on_visible_child = !current.is_invalid()
                && current != parent
                && IsChild(parent, current).as_bool()
                && IsWindowVisible(current).as_bool();
            if already_on_visible_child {
                let mut buf = [0u16; 64];
                let len = GetClassNameW(current, &mut buf);
                if len > 0 {
                    let cls = String::from_utf16_lossy(&buf[..len as usize]);
                    if cls == "Chrome_WidgetWin_1"
                        || cls == "Chrome_WidgetWin_0"
                        || cls == "WRY_WEBVIEW"
                    {
                        return;
                    }
                }
            }

            let mut ctx = SearchCtx { target: None };
            let _ = EnumChildWindows(
                Some(parent),
                Some(find_webview_child_proc),
                LPARAM((&mut ctx as *mut SearchCtx) as isize),
            );
            if let Some(child) = ctx.target {
                let _ = SetFocus(Some(child));
            }
        }
    }
}
