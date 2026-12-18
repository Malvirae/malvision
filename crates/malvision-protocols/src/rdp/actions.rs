use std::ffi::c_void;

use windows::Win32::Foundation::S_OK;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    VIRTUAL_KEY, VK_CONTROL, VK_DELETE, VK_END, VK_MENU,
};
use windows::Win32::UI::WindowsAndMessaging::{SW_SHOW, ShowWindow};
use windows_core::{BSTR, HRESULT, Interface};

use crate::error::{ProtocolError, ProtocolResult};
use crate::rdp::config::fallback_disconnect_reason;
use crate::rdp::host::RdpNativeHost;
use crate::rdp::vtable::{
    IID_IMS_RDP_CLIENT_NON_SCRIPTABLE_3, put_bool, put_bstr, put_hwnd, query_interface,
    virtual_key_to_scan_code, vtable_entry,
};
use crate::rdp::win32_layer::is_valid_hwnd;

impl RdpNativeHost {
    #[must_use]
    pub fn is_full_screen(&self) -> bool {
        unsafe {
            type GetFullScreenFn = unsafe extern "system" fn(*mut c_void, *mut i16) -> HRESULT;
            let func: GetFullScreenFn = std::mem::transmute(vtable_entry(&self.rdp_client, 344));
            let mut val: i16 = 0;
            if func(self.rdp_client.as_raw(), &mut val) == S_OK {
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
            if let Some(ns3) =
                query_interface(&self.rdp_client, &IID_IMS_RDP_CLIENT_NON_SCRIPTABLE_3)
            {
                put_hwnd(&ns3, 120, self.parent_hwnd);
                let _ = put_bstr(&ns3, 280, "Malvision 2.0 — Bureau à distance");
            }
            if full_screen {
                let _ = ShowWindow(self.ax_hwnd, SW_SHOW);
                self.focus();
            }
            put_bool(&self.rdp_client, 336, full_screen).map_err(|hr| {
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
            let ns3 = query_interface(&self.rdp_client, &IID_IMS_RDP_CLIENT_NON_SCRIPTABLE_3)
                .ok_or_else(|| {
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
        unsafe {
            type GetExtFn = unsafe extern "system" fn(*mut c_void, *mut u32) -> HRESULT;
            let get_ext: GetExtFn = std::mem::transmute(vtable_entry(&self.rdp_client, 328));
            let mut ext_reason: u32 = 0;
            let _ = get_ext(self.rdp_client.as_raw(), &mut ext_reason);

            type GetDescFn = unsafe extern "system" fn(*mut c_void, u32, u32, *mut BSTR) -> HRESULT;
            let get_desc: GetDescFn = std::mem::transmute(vtable_entry(&self.rdp_client, 432));
            let mut bstr_desc = BSTR::new();
            let hr = get_desc(
                self.rdp_client.as_raw(),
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
