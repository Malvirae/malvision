use std::ffi::c_void;
use std::sync::OnceLock;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{RDW_ALLCHILDREN, RDW_INVALIDATE, RDW_UPDATENOW, RedrawWindow};
use windows::Win32::System::Com::CoFreeUnusedLibraries;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::Win32::System::Memory::{
    GetProcessHeap, HEAP_FLAGS, HeapCompact, SETPROCESSWORKINGSETSIZEEX_FLAGS,
    SetProcessWorkingSetSizeEx,
};
use windows::Win32::System::Threading::GetCurrentProcess;
use windows::Win32::UI::Input::KeyboardAndMouse::{EnableWindow, GetFocus, SetFocus};
use windows::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumChildWindows, GWL_STYLE, GetClientRect, GetParent, GetWindowLongPtrW, HWND_TOP, IsChild,
    IsWindow, SET_WINDOW_POS_FLAGS, SW_HIDE, SW_SHOWNOACTIVATE, SWP_FRAMECHANGED, SWP_NOACTIVATE,
    SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SWP_SHOWWINDOW, SetWindowLongPtrW, SetWindowPos,
    ShowWindow, WM_ERASEBKGND, WM_NCDESTROY, WM_SETCURSOR, WS_CLIPCHILDREN, WS_CLIPSIBLINGS,
};
use windows_core::{BOOL, GUID, HRESULT, IUnknown, s, w};

use crate::error::{ProtocolError, ProtocolResult};
use crate::rdp::config::RdpHostBounds;

type AtlAxWinInitFn = unsafe extern "system" fn() -> i32;
pub(crate) type AtlAxAttachControlFn =
    unsafe extern "system" fn(*mut c_void, HWND, *mut Option<IUnknown>) -> HRESULT;

/// CLSIDs ordonnés du contrôle ActiveX `MsTscAx` NotSafeForScripting vérifiés sur Windows 10/11.
/// Exclut `{3F859AA3-C2D4-4FAA-B0E4-FD0C9C4E5E3A}` (`CLASS_E_CLASSNOTAVAILABLE` sur Windows 11,
/// qui déclenchait un repli MSHTML/IE dans `AtlAxWin`).
pub(crate) const RDP_CONTROL_CLSIDS: &[GUID] = &[
    // MsRdpClient11NotSafeForScripting (v12)
    GUID::from_u128(0x1df7c823_b2d4_4b54_975a_f2ac5d7cf8b8),
    // MsRdpClient10NotSafeForScripting (v11)
    GUID::from_u128(0xa0c63c30_f08d_4ab4_907c_34905d770c7d),
    // MsRdpClient9NotSafeForScripting (v10)
    GUID::from_u128(0x8b918b82_7985_4c24_89df_c33ad2bbfbcd),
    // MsRdpClient8NotSafeForScripting (v9)
    GUID::from_u128(0xa3bc03a0_041d_42e3_ad22_882b7865c9c5),
];

#[derive(Clone, Copy)]
pub(crate) struct AtlProcs {
    pub(crate) attach_control: AtlAxAttachControlFn,
}

static ATL_INIT: OnceLock<Result<AtlProcs, String>> = OnceLock::new();

pub(crate) fn ensure_atl_initialized() -> ProtocolResult<AtlProcs> {
    let res = ATL_INIT.get_or_init(|| unsafe {
        let atl_mod = LoadLibraryW(w!("atl.dll"))
            .map_err(|e| format!("Impossible de charger atl.dll : {e}"))?;
        let init_proc = GetProcAddress(atl_mod, s!("AtlAxWinInit"))
            .ok_or_else(|| "AtlAxWinInit introuvable dans atl.dll".to_string())?;
        let attach_proc = GetProcAddress(atl_mod, s!("AtlAxAttachControl"))
            .ok_or_else(|| "AtlAxAttachControl introuvable dans atl.dll".to_string())?;

        let atl_ax_win_init: AtlAxWinInitFn = std::mem::transmute(init_proc);
        let attach_control: AtlAxAttachControlFn = std::mem::transmute(attach_proc);
        if atl_ax_win_init() == 0 {
            return Err("Échec de AtlAxWinInit()".to_string());
        }
        Ok(AtlProcs { attach_control })
    });
    res.clone().map_err(ProtocolError::Rdp)
}

const RDP_SUBCLASS_ID: usize = 0x4D56_5244;
const PARENT_CURSOR_SUBCLASS_ID: usize = 0x4D56_4352;

/// Vérifie qu'un handle de fenêtre Win32 est toujours valide auprès du gestionnaire de fenêtres.
#[inline]
pub(crate) unsafe fn is_valid_hwnd(hwnd: HWND) -> bool {
    !hwnd.is_invalid() && unsafe { IsWindow(Some(hwnd)) }.as_bool()
}

unsafe extern "system" fn rdp_host_subclass_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    uidsubclass: usize,
    _dwrefdata: usize,
) -> LRESULT {
    match msg {
        // Évite les effacements GDI parasites derrière la surface vidéo MsTscAx.
        WM_ERASEBKGND => LRESULT(1),
        WM_NCDESTROY => unsafe {
            let _ = RemoveWindowSubclass(hwnd, Some(rdp_host_subclass_proc), uidsubclass);
            DefSubclassProc(hwnd, msg, wparam, lparam)
        },
        _ => unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) },
    }
}

unsafe extern "system" fn parent_cursor_guard_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    uidsubclass: usize,
    _dwrefdata: usize,
) -> LRESULT {
    match msg {
        // Empêche `tao` de réécrire le curseur et d'émettre `RDW_INTERNALPAINT` lorsque
        // `WM_SETCURSOR` remonte depuis un HWND enfant (`MsTscAx` ou `WRY_WEBVIEW`).
        WM_SETCURSOR => {
            let target = HWND(wparam.0 as *mut c_void);
            if target != hwnd {
                LRESULT(0)
            } else {
                unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
            }
        }
        WM_NCDESTROY => unsafe {
            let _ = RemoveWindowSubclass(hwnd, Some(parent_cursor_guard_proc), uidsubclass);
            DefSubclassProc(hwnd, msg, wparam, lparam)
        },
        _ => unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) },
    }
}

/// Installe de façon idempotente la garde `WM_SETCURSOR` sur un HWND parent Tauri.
pub fn install_parent_cursor_guard_raw(parent_hwnd_raw: isize) {
    let parent_hwnd = HWND(parent_hwnd_raw as *mut c_void);
    unsafe {
        if is_valid_hwnd(parent_hwnd) {
            let _ = SetWindowSubclass(
                parent_hwnd,
                Some(parent_cursor_guard_proc),
                PARENT_CURSOR_SUBCLASS_ID,
                0,
            );
        }
    }
}

pub(crate) unsafe fn install_rdp_subclass(hwnd: HWND) {
    unsafe {
        if is_valid_hwnd(hwnd) {
            let _ = SetWindowSubclass(hwnd, Some(rdp_host_subclass_proc), RDP_SUBCLASS_ID, 0);
        }
    }
}

pub(crate) unsafe fn remove_rdp_subclass(hwnd: HWND) {
    unsafe {
        if is_valid_hwnd(hwnd) {
            let _ = RemoveWindowSubclass(hwnd, Some(rdp_host_subclass_proc), RDP_SUBCLASS_ID);
        }
    }
}

/// Libère les DLL COM inutilisées et compacte le Working Set uniquement lorsqu'aucune
/// session RDP active ne subsiste dans le processus.
pub fn trim_after_all_rdp_closed() {
    unsafe {
        CoFreeUnusedLibraries();
        if let Ok(heap) = GetProcessHeap() {
            let _ = HeapCompact(heap, HEAP_FLAGS(0));
        }
        let _ = SetProcessWorkingSetSizeEx(
            GetCurrentProcess(),
            usize::MAX,
            usize::MAX,
            SETPROCESSWORKINGSETSIZEEX_FLAGS(0),
        );
    }
}

/// Active `WS_CLIPCHILDREN` sur la fenêtre parente, installe la garde `WM_SETCURSOR`,
/// et active `WS_CLIPSIBLINGS` sur tous ses enfants directs (dont `WRY_WEBVIEW`).
pub(crate) unsafe fn ensure_parent_clipping(parent_hwnd: HWND) {
    unsafe {
        if !is_valid_hwnd(parent_hwnd) {
            return;
        }
        let _ = SetWindowSubclass(
            parent_hwnd,
            Some(parent_cursor_guard_proc),
            PARENT_CURSOR_SUBCLASS_ID,
            0,
        );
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

/// Positionne `ax_hwnd` au sommet du Z-order (`HWND_TOP`) avec `SWP_NOACTIVATE`
/// et laisse `CAxHostWindow::OnSize` redimensionner le contrôle ActiveX enfant via OLE.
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
        if frame_changed {
            ensure_parent_clipping(parent_hwnd);
        }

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
        let _ = ShowWindow(ax_hwnd, SW_SHOWNOACTIVATE);
        if frame_changed {
            let _ = RedrawWindow(
                Some(ax_hwnd),
                None,
                None,
                RDW_INVALIDATE | RDW_UPDATENOW | RDW_ALLCHILDREN,
            );
        }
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
