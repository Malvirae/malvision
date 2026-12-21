use std::ffi::c_void;

use windows::Win32::Foundation::S_OK;
use windows::Win32::System::Ole::{IOleObject, OLEIVERB_UIACTIVATE};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SetFocus, VIRTUAL_KEY, VK_CONTROL, VK_DELETE, VK_END, VK_MENU,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GW_CHILD, GetClientRect, GetWindow, SW_SHOW, ShowWindow,
};
use windows_core::{BSTR, HRESULT, Interface};

use crate::error::{ProtocolError, ProtocolResult};
use crate::rdp::config::{classify_disconnect_reason, fallback_disconnect_reason};
use crate::rdp::host::RdpNativeHost;
use crate::rdp::vtable::{
    IID_IMS_RDP_CLIENT_NON_SCRIPTABLE_3, IID_IMS_RDP_CLIENT_NON_SCRIPTABLE_5, put_bool, put_bstr,
    put_hwnd, query_interface, virtual_key_to_scan_code, vtable_entry,
};
use crate::rdp::win32_layer::is_valid_hwnd;

impl RdpNativeHost {
    pub fn set_use_multimon(&self, enabled: bool) -> ProtocolResult<()> {
        unsafe {
            let client = self
                .client_ref()
                .ok_or_else(|| ProtocolError::Rdp("Contrôle ActiveX RDP détruit".into()))?;
            let ns5 =
                query_interface(client, &IID_IMS_RDP_CLIENT_NON_SCRIPTABLE_5).ok_or_else(|| {
                    ProtocolError::Rdp("IMsRdpClientNonScriptable5 indisponible".into())
                })?;
            put_bool(&ns5, 424, enabled).map_err(|hr| {
                ProtocolError::Rdp(format!(
                    "put_UseMultimon({enabled}) HRESULT 0x{:08X}",
                    hr.0 as u32
                ))
            })
        }
    }

    pub fn use_multimon(&self) -> ProtocolResult<bool> {
        unsafe {
            let client = self
                .client_ref()
                .ok_or_else(|| ProtocolError::Rdp("Contrôle ActiveX RDP détruit".into()))?;
            let ns5 =
                query_interface(client, &IID_IMS_RDP_CLIENT_NON_SCRIPTABLE_5).ok_or_else(|| {
                    ProtocolError::Rdp("IMsRdpClientNonScriptable5 indisponible".into())
                })?;
            type GetBoolFn = unsafe extern "system" fn(*mut c_void, *mut i16) -> HRESULT;
            let func: GetBoolFn = std::mem::transmute(vtable_entry(&ns5, 432));
            let mut val: i16 = 0;
            let hr = func(ns5.as_raw(), &mut val);
            if hr == S_OK {
                Ok(val != 0)
            } else {
                Err(ProtocolError::Rdp(format!(
                    "get_UseMultimon() HRESULT 0x{:08X}",
                    hr.0 as u32
                )))
            }
        }
    }

    pub fn remote_monitor_count(&self) -> ProtocolResult<u32> {
        unsafe {
            let client = self
                .client_ref()
                .ok_or_else(|| ProtocolError::Rdp("Contrôle ActiveX RDP détruit".into()))?;
            let ns5 =
                query_interface(client, &IID_IMS_RDP_CLIENT_NON_SCRIPTABLE_5).ok_or_else(|| {
                    ProtocolError::Rdp("IMsRdpClientNonScriptable5 indisponible".into())
                })?;
            type GetCountFn = unsafe extern "system" fn(*mut c_void, *mut u32) -> HRESULT;
            let func: GetCountFn = std::mem::transmute(vtable_entry(&ns5, 440));
            let mut count: u32 = 0;
            let hr = func(ns5.as_raw(), &mut count);
            if hr == S_OK {
                Ok(count)
            } else {
                Err(ProtocolError::Rdp(format!(
                    "get_RemoteMonitorCount() HRESULT 0x{:08X}",
                    hr.0 as u32
                )))
            }
        }
    }

    pub fn focus(&self) {
        unsafe {
            if is_valid_hwnd(self.ax_hwnd) {
                let _ = SetFocus(Some(self.ax_hwnd));
                if let Ok(child) = GetWindow(self.ax_hwnd, GW_CHILD)
                    && is_valid_hwnd(child)
                {
                    let _ = SetFocus(Some(child));
                }
            }
            if let Some(client) = self.client_ref()
                && let Ok(ole_obj) = client.cast::<IOleObject>()
            {
                let mut rect = Default::default();
                let _ = GetClientRect(self.ax_hwnd, &mut rect);
                let _ = ole_obj.DoVerb(
                    OLEIVERB_UIACTIVATE.0,
                    std::ptr::null_mut(),
                    None,
                    0,
                    self.ax_hwnd,
                    &rect,
                );
            }
        }
    }

    pub fn apply_display_settings(&mut self, width: u32, height: u32) {
        if self.connection_state() != 1
            || self.multi_monitor
            || !self.dynamic_resolution
            || self.custom_resolution.is_some()
            || width < 640
            || height < 480
        {
            return;
        }
        let uw = width.clamp(640, 4096);
        let uh = height.clamp(480, 2160);
        let Some(client) = self.client_ref() else {
            return;
        };
        unsafe {
            type UpdateDisplayFn = unsafe extern "system" fn(
                *mut c_void,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
            ) -> HRESULT;
            let update_fn: UpdateDisplayFn = std::mem::transmute(vtable_entry(client, 552));
            if update_fn(client.as_raw(), uw, uh, uw, uh, 0, 100, 100) == S_OK {
                self.last_display_size = Some((uw, uh));
            }
        }
    }
    #[must_use]
    pub fn is_full_screen(&self) -> bool {
        let Some(client) = self.client_ref() else {
            return false;
        };
        unsafe {
            type GetFullScreenFn = unsafe extern "system" fn(*mut c_void, *mut i16) -> HRESULT;
            let func: GetFullScreenFn = std::mem::transmute(vtable_entry(client, 344));
            let mut val: i16 = 0;
            if func(client.as_raw(), &mut val) == S_OK {
                val != 0
            } else {
                false
            }
        }
    }

    pub fn set_fullscreen(&mut self, full_screen: bool) -> ProtocolResult<()> {
        if full_screen && self.connection_state() != 1 {
            return Err(ProtocolError::Rdp(
                "La session RDP n'est pas connectée".into(),
            ));
        }
        unsafe {
            if !is_valid_hwnd(self.ax_hwnd) {
                return Err(ProtocolError::Rdp(
                    "Fenêtre ActiveX RDP invalide ou détruite".into(),
                ));
            }
            let client = self
                .client_ref()
                .ok_or_else(|| ProtocolError::Rdp("Contrôle ActiveX RDP détruit".into()))?;
            if let Some(ns3) = query_interface(client, &IID_IMS_RDP_CLIENT_NON_SCRIPTABLE_3) {
                put_hwnd(&ns3, 120, self.parent_hwnd);
                let _ = put_bstr(&ns3, 280, "Malvision 2.0 — Bureau à distance");
            }
            if full_screen {
                let _ = ShowWindow(self.ax_hwnd, SW_SHOW);
                self.focus();
            }
            put_bool(client, 336, full_screen).map_err(|hr| {
                ProtocolError::Rdp(format!(
                    "put_FullScreen({full_screen}) HRESULT 0x{:08X}",
                    hr.0 as u32
                ))
            })?;
            if !full_screen && self.connection_state() == 1 {
                self.restore_embedded_view();
            }
            Ok(())
        }
    }

    pub fn send_ctrl_alt_del(&self) -> ProtocolResult<()> {
        self.send_keys(&[
            (VK_CONTROL, false),
            (VK_MENU, false),
            (VK_DELETE, false),
            (VK_DELETE, true),
            (VK_MENU, true),
            (VK_CONTROL, true),
        ])
    }

    pub fn send_ctrl_alt_end(&self) -> ProtocolResult<()> {
        self.send_keys(&[
            (VK_CONTROL, false),
            (VK_MENU, false),
            (VK_END, false),
            (VK_END, true),
            (VK_MENU, true),
            (VK_CONTROL, true),
        ])
    }

    fn send_keys(&self, keys: &[(VIRTUAL_KEY, bool)]) -> ProtocolResult<()> {
        if self.connection_state() != 1 {
            return Err(ProtocolError::Rdp("Session RDP non connectée".into()));
        }
        unsafe {
            let client = self
                .client_ref()
                .ok_or_else(|| ProtocolError::Rdp("Contrôle ActiveX RDP détruit".into()))?;
            let ns3 =
                query_interface(client, &IID_IMS_RDP_CLIENT_NON_SCRIPTABLE_3).ok_or_else(|| {
                    ProtocolError::Rdp("IMsRdpClientNonScriptable3 indisponible".into())
                })?;
            self.focus();
            type SendKeysFn =
                unsafe extern "system" fn(*mut c_void, i32, *const i16, *const i32) -> HRESULT;
            let func: SendKeysFn = std::mem::transmute(vtable_entry(&ns3, 112));
            let num_keys = keys.len().min(20) as i32;
            let mut up_array = Vec::with_capacity(num_keys as usize);
            let mut key_data = Vec::with_capacity(num_keys as usize);
            for (vk, is_up) in keys.iter().take(num_keys as usize) {
                up_array.push(if *is_up { 1 } else { 0 });
                key_data.push(virtual_key_to_scan_code(*vk) as i32);
            }
            let hr = func(ns3.as_raw(), num_keys, up_array.as_ptr(), key_data.as_ptr());
            if hr == S_OK {
                Ok(())
            } else {
                Err(ProtocolError::Rdp(format!(
                    "SendKeys HRESULT 0x{:08X}",
                    hr.0 as u32
                )))
            }
        }
    }

    #[must_use]
    pub fn describe_disconnect(&self, disconnect_reason: i32) -> String {
        if let Some(info) = classify_disconnect_reason(disconnect_reason) {
            return info.message;
        }
        let Some(client) = self.client_ref() else {
            return fallback_disconnect_reason(disconnect_reason, 0);
        };
        unsafe {
            type GetExtFn = unsafe extern "system" fn(*mut c_void, *mut u32) -> HRESULT;
            let get_ext: GetExtFn = std::mem::transmute(vtable_entry(client, 328));
            let mut ext_reason: u32 = 0;
            let _ = get_ext(client.as_raw(), &mut ext_reason);

            type GetDescFn = unsafe extern "system" fn(*mut c_void, u32, u32, *mut BSTR) -> HRESULT;
            let get_desc: GetDescFn = std::mem::transmute(vtable_entry(client, 432));
            let mut bstr_desc = BSTR::new();
            let hr = get_desc(
                client.as_raw(),
                disconnect_reason as u32,
                ext_reason,
                &mut bstr_desc,
            );
            if hr == S_OK && !bstr_desc.is_empty() {
                bstr_desc.to_string().trim().replace(['\r', '\n'], " ")
            } else {
                fallback_disconnect_reason(disconnect_reason, ext_reason)
            }
        }
    }
}
