use std::ffi::c_void;

use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{RDW_ALLCHILDREN, RDW_INVALIDATE, RDW_UPDATENOW, RedrawWindow};
use windows::Win32::UI::Input::KeyboardAndMouse::{EnableWindow, GetFocus, SetFocus};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumChildWindows, GW_CHILD, GWL_STYLE, GetClientRect, GetParent, GetWindow, GetWindowLongPtrW,
    HWND_TOP, IsChild, IsWindow, SET_WINDOW_POS_FLAGS, SW_HIDE, SW_SHOWNOACTIVATE,
    SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SWP_SHOWWINDOW,
    SetWindowLongPtrW, SetWindowPos, ShowWindow, WS_CLIPCHILDREN, WS_CLIPSIBLINGS,
};
use windows_core::BOOL;

use crate::rdp::config::RdpHostBounds;

/// Vérifie qu'un handle de fenêtre Win32 est toujours valide auprès du gestionnaire de fenêtres.
#[inline]
pub(crate) unsafe fn is_valid_hwnd(hwnd: HWND) -> bool {
    !hwnd.is_invalid() && unsafe { IsWindow(Some(hwnd)) }.as_bool()
}

/// Active `WS_CLIPCHILDREN` sur la fenêtre parente et `WS_CLIPSIBLINGS` sur tous ses enfants directs
/// (dont le conteneur `WRY_WEBVIEW` WebView2), afin qu'il n'écrase jamais l'affichage RDP frère.
pub(crate) unsafe fn ensure_parent_clipping(parent_hwnd: HWND) {
    unsafe {
        if !is_valid_hwnd(parent_hwnd) {
            return;
        }
        let style = GetWindowLongPtrW(parent_hwnd, GWL_STYLE);
        let clip_children = WS_CLIPCHILDREN.0 as isize;
        if (style & clip_children) == 0 {
            let _ = SetWindowLongPtrW(parent_hwnd, GWL_STYLE, style | clip_children);
            let _ = SetWindowPos(
                parent_hwnd,
                None,
                0,
                0,
                0,
                0,
                SWP_FRAMECHANGED | SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER,
            );
        }
        let _ = EnumChildWindows(
            Some(parent_hwnd),
            Some(ensure_sibling_clip_proc),
            LPARAM(parent_hwnd.0 as isize),
        );
    }
}

unsafe extern "system" fn ensure_sibling_clip_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    unsafe {
        let target_parent = HWND(lparam.0 as *mut c_void);
        if GetParent(hwnd).ok() == Some(target_parent) {
            let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
            let clip_siblings = WS_CLIPSIBLINGS.0 as isize;
            if (style & clip_siblings) == 0 {
                let _ = SetWindowLongPtrW(hwnd, GWL_STYLE, style | clip_siblings);
                let _ = SetWindowPos(
                    hwnd,
                    None,
                    0,
                    0,
                    0,
                    0,
                    SWP_FRAMECHANGED | SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER,
                );
            }
        }
        BOOL(1)
    }
}

/// Force le clipping, place `ax_hwnd` au sommet du Z-order (`HWND_TOP`), redimensionne le contrôle interne et redessine.
pub(crate) unsafe fn position_and_show_rdp_hwnd(
    parent_hwnd: HWND,
    ax_hwnd: HWND,
    bounds: RdpHostBounds,
    frame_changed: bool,
) {
    unsafe {
        if !is_valid_hwnd(ax_hwnd) {
            return;
        }
        ensure_parent_clipping(parent_hwnd);

        let mut x = bounds.x.max(0);
        let mut y = bounds.y.max(0);
        let mut w = bounds.width.max(50);
        let mut h = bounds.height.max(50);

        let mut parent_rect = RECT::default();
        if is_valid_hwnd(parent_hwnd)
            && GetClientRect(parent_hwnd, &mut parent_rect).is_ok()
            && parent_rect.right > 0
            && parent_rect.bottom > 0
        {
            x = bounds.x.clamp(0, (parent_rect.right - 1).max(0));
            y = bounds.y.clamp(0, (parent_rect.bottom - 1).max(0));
            let max_w = (parent_rect.right - x).max(1);
            let max_h = (parent_rect.bottom - y).max(1);
            w = bounds.width.clamp(50.min(max_w), max_w);
            h = bounds.height.clamp(50.min(max_h), max_h);
        }

        let mut flags = SWP_SHOWWINDOW | SWP_NOACTIVATE;
        if frame_changed {
            flags |= SWP_FRAMECHANGED;
        } else {
            flags |= SET_WINDOW_POS_FLAGS(0);
        }

        let _ = EnableWindow(ax_hwnd, true);
        let _ = SetWindowPos(ax_hwnd, Some(HWND_TOP), x, y, w, h, flags);

        if let Ok(inner) = GetWindow(ax_hwnd, GW_CHILD)
            && is_valid_hwnd(inner)
        {
            let _ = SetWindowPos(inner, None, 0, 0, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
        }

        let _ = ShowWindow(ax_hwnd, SW_SHOWNOACTIVATE);
        let _ = RedrawWindow(
            Some(ax_hwnd),
            None,
            None,
            RDW_INVALIDATE | RDW_UPDATENOW | RDW_ALLCHILDREN,
        );
    }
}

/// Désactive et masque proprement `ax_hwnd`, puis rend le focus à la fenêtre parente uniquement s'il était dans RDP.
pub(crate) unsafe fn hide_rdp_hwnd(parent_hwnd: HWND, ax_hwnd: HWND) {
    unsafe {
        let valid_ax = is_valid_hwnd(ax_hwnd);
        let focused = GetFocus();
        let rdp_had_focus = !focused.is_invalid()
            && valid_ax
            && (focused == ax_hwnd || IsChild(ax_hwnd, focused).as_bool());
        if valid_ax {
            let _ = EnableWindow(ax_hwnd, false);
            let _ = ShowWindow(ax_hwnd, SW_HIDE);
        }
        if rdp_had_focus && is_valid_hwnd(parent_hwnd) {
            let _ = SetFocus(Some(parent_hwnd));
        }
    }
}
