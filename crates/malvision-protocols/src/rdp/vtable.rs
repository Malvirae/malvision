use std::ffi::c_void;
use std::mem::ManuallyDrop;

use malvision_core::KeyboardHookMode;
use windows::Win32::Foundation::{
    HWND, S_OK, SysAllocStringLen, SysFreeString, VARIANT_BOOL, VARIANT_TRUE,
};
use windows::Win32::System::Variant::{VARIANT, VARIANT_0, VARIANT_0_0, VARIANT_0_0_0, VT_BOOL};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};
use windows_core::{BSTR, GUID, HRESULT, IUnknown, Interface};
use zeroize::Zeroize;

use crate::rdp::config::{RdpSessionConfig, resolve_rdp_identity};

pub const IID_IMS_RDP_CLIENT_9: GUID = GUID::from_u128(0x28904001_04b6_436c_a55b_0af1a0883dc9);
pub const IID_IMS_RDP_CLIENT_ADVANCED_SETTINGS_8: GUID =
    GUID::from_u128(0x89acb528_2557_4d16_8625_226a30e97e9a);
pub const IID_IMS_RDP_CLIENT_NON_SCRIPTABLE_3: GUID =
    GUID::from_u128(0xb3378d90_0728_45c7_8ed7_b6159fb92219);
pub const IID_IMS_RDP_CLIENT_NON_SCRIPTABLE_5: GUID =
    GUID::from_u128(0x4f6996d5_d7b1_412c_b0ff_063718566907);
pub const IID_IMS_RDP_EXTENDED_SETTINGS: GUID =
    GUID::from_u128(0x302d8188_0052_4807_806a_362b628f9ac5);

#[inline]
pub(crate) unsafe fn vtable_entry(unk: &IUnknown, byte_offset: usize) -> *const c_void {
    unsafe {
        let obj_ptr = unk.as_raw() as *const *const *const c_void;
        let vtbl = *obj_ptr;
        let index = byte_offset / std::mem::size_of::<usize>();
        *vtbl.add(index)
    }
}

pub(crate) unsafe fn query_interface(unk: &IUnknown, iid: &GUID) -> Option<IUnknown> {
    unsafe {
        let mut ptr: *mut c_void = std::ptr::null_mut();
        let hr = (Interface::vtable(unk).QueryInterface)(Interface::as_raw(unk), iid, &mut ptr);
        if hr == S_OK && !ptr.is_null() {
            Some(IUnknown::from_raw(ptr))
        } else {
            None
        }
    }
}

pub(crate) unsafe fn query_subobject(unk: &IUnknown, offset: usize) -> Option<IUnknown> {
    unsafe {
        type GetObjFn = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HRESULT;
        let func: GetObjFn = std::mem::transmute(vtable_entry(unk, offset));
        let mut ptr: *mut c_void = std::ptr::null_mut();
        if func(unk.as_raw(), &mut ptr) == S_OK && !ptr.is_null() {
            Some(IUnknown::from_raw(ptr))
        } else {
            None
        }
    }
}

pub(crate) unsafe fn put_bstr(
    target: &IUnknown,
    offset: usize,
    value: &str,
) -> Result<(), HRESULT> {
    unsafe {
        type PutBstrFn = unsafe extern "system" fn(*mut c_void, *const c_void) -> HRESULT;
        let func: PutBstrFn = std::mem::transmute(vtable_entry(target, offset));
        let bstr = BSTR::from(value);
        let hr = func(target.as_raw(), bstr.as_ptr().cast());
        if hr == S_OK { Ok(()) } else { Err(hr) }
    }
}

/// Alloue un `BSTR` pour un secret, appelle le setter COM puis efface la mémoire UTF-16 avant `SysFreeString`.
pub(crate) unsafe fn put_secret_bstr(
    target: &IUnknown,
    offset: usize,
    secret: &str,
) -> Result<(), HRESULT> {
    unsafe {
        type PutBstrFn = unsafe extern "system" fn(*mut c_void, *const c_void) -> HRESULT;
        let func: PutBstrFn = std::mem::transmute(vtable_entry(target, offset));
        let mut utf16: Vec<u16> = secret.encode_utf16().collect();
        let bstr = ManuallyDrop::new(SysAllocStringLen(Some(&utf16)));
        let hr = func(target.as_raw(), bstr.as_ptr().cast());

        let ptr = bstr.as_ptr() as *mut u16;
        if !ptr.is_null() {
            for i in 0..utf16.len() {
                std::ptr::write_volatile(ptr.add(i), 0);
            }
        }
        SysFreeString(&bstr);
        utf16.zeroize();

        if hr == S_OK { Ok(()) } else { Err(hr) }
    }
}

pub(crate) unsafe fn put_i32(target: &IUnknown, offset: usize, value: i32) -> Result<(), HRESULT> {
    unsafe {
        type PutI32Fn = unsafe extern "system" fn(*mut c_void, i32) -> HRESULT;
        let func: PutI32Fn = std::mem::transmute(vtable_entry(target, offset));
        let hr = func(target.as_raw(), value);
        if hr == S_OK { Ok(()) } else { Err(hr) }
    }
}

pub(crate) unsafe fn put_u32(target: &IUnknown, offset: usize, value: u32) -> Result<(), HRESULT> {
    unsafe {
        type PutU32Fn = unsafe extern "system" fn(*mut c_void, u32) -> HRESULT;
        let func: PutU32Fn = std::mem::transmute(vtable_entry(target, offset));
        let hr = func(target.as_raw(), value);
        if hr == S_OK { Ok(()) } else { Err(hr) }
    }
}

pub(crate) unsafe fn put_bool(
    target: &IUnknown,
    offset: usize,
    value: bool,
) -> Result<(), HRESULT> {
    unsafe {
        type PutBoolFn = unsafe extern "system" fn(*mut c_void, VARIANT_BOOL) -> HRESULT;
        let func: PutBoolFn = std::mem::transmute(vtable_entry(target, offset));
        let vbool = if value { VARIANT_TRUE } else { VARIANT_BOOL(0) };
        let hr = func(target.as_raw(), vbool);
        if hr == S_OK { Ok(()) } else { Err(hr) }
    }
}

pub(crate) unsafe fn put_hwnd(target: &IUnknown, offset: usize, hwnd: HWND) {
    unsafe {
        type PutHwndFn = unsafe extern "system" fn(*mut c_void, *mut c_void) -> HRESULT;
        let func: PutHwndFn = std::mem::transmute(vtable_entry(target, offset));
        let _ = func(target.as_raw(), hwnd.0);
    }
}

unsafe fn put_extended_bool(client: &IUnknown, prop_name: &str, value: bool) {
    unsafe {
        let Some(ext) = query_interface(client, &IID_IMS_RDP_EXTENDED_SETTINGS) else {
            return;
        };
        type PutPropFn =
            unsafe extern "system" fn(*mut c_void, *const c_void, *mut VARIANT) -> HRESULT;
        let func: PutPropFn = std::mem::transmute(vtable_entry(&ext, 24));
        let name = BSTR::from(prop_name);
        let mut var = VARIANT {
            Anonymous: VARIANT_0 {
                Anonymous: ManuallyDrop::new(VARIANT_0_0 {
                    vt: VT_BOOL,
                    wReserved1: 0,
                    wReserved2: 0,
                    wReserved3: 0,
                    Anonymous: VARIANT_0_0_0 {
                        boolVal: if value { VARIANT_TRUE } else { VARIANT_BOOL(0) },
                    },
                }),
            },
        };
        let _ = func(ext.as_raw(), name.as_ptr().cast(), &mut var);
    }
}

pub(crate) unsafe fn apply_rdp_configuration(
    client: &IUnknown,
    parent_hwnd: HWND,
    config: &RdpSessionConfig,
) -> Result<(), String> {
    unsafe {
        let (effective_domain, effective_username) =
            resolve_rdp_identity(Some(&config.username), Some(&config.domain));
        tracing::debug!(
            has_domain = !effective_domain.is_empty(),
            has_username = !effective_username.is_empty(),
            "Applying RDP identity to MsTscAx"
        );
        put_bstr(client, 56, &config.host)
            .map_err(|hr| format!("Erreur configuration hôte RDP ({hr:?})"))?;
        put_bstr(client, 72, &effective_domain)
            .map_err(|hr| format!("Erreur configuration domaine RDP ({hr:?})"))?;
        put_bstr(client, 88, &effective_username)
            .map_err(|hr| format!("Erreur configuration utilisateur RDP ({hr:?})"))?;

        let (cw, ch) = if config.multi_monitor {
            // En multi-écrans ActiveX, passer la résolution de l'écran principal (et non SM_CXVIRTUALSCREEN)
            // afin de laisser MsTscAx énumérer librement tous les moniteurs.
            let sx = GetSystemMetrics(SM_CXSCREEN);
            let sy = GetSystemMetrics(SM_CYSCREEN);
            if sx > 0 && sy > 0 {
                ((sx as u32).clamp(640, 4096), (sy as u32).clamp(480, 2160))
            } else {
                (
                    config.width.clamp(640, 4096),
                    config.height.clamp(480, 2160),
                )
            }
        } else {
            let (raw_w, raw_h) = config
                .custom_resolution
                .unwrap_or((config.width, config.height));
            (raw_w.clamp(640, 4096), raw_h.clamp(480, 2160))
        };
        let _ = put_i32(client, 144, cw as i32);
        let _ = put_i32(client, 160, ch as i32);
        let _ = put_i32(client, 296, 32);

        let _ = put_bstr(
            client,
            120,
            &format!("Connexion RDP vers {}:{}…", config.host, config.port),
        );
        let _ = put_bstr(client, 104, "Session RDP terminée.");

        if let Some(adv) = query_subobject(client, 472)
            .or_else(|| query_interface(client, &IID_IMS_RDP_CLIENT_ADVANCED_SETTINGS_8))
        {
            put_i32(&adv, 280, i32::from(config.port))
                .map_err(|hr| format!("Erreur configuration port RDP ({hr:?})"))?;
            // Toujours activer SmartSizing en mode embarqué (pour éviter le rognage en split haut/bas < 480px)
            // et le désactiver en mode multi-écrans natif.
            let _ = put_bool(&adv, 832, !config.multi_monitor);
            let _ = put_bool(&adv, 1192, config.redirect_clipboard);
            let _ = put_bool(&adv, 968, config.redirect_drives);
            let _ = put_bool(&adv, 984, config.redirect_printers);
            let _ = put_i32(&adv, 1208, if config.redirect_audio { 0 } else { 2 });
            let _ = put_bool(&adv, 1384, true);
            let _ = put_u32(&adv, 1176, 2);
            let _ = put_bool(&adv, 904, true);
            let _ = put_i32(&adv, 136, 0);
            let _ = put_bool(&adv, 920, false);
            // Borner les caches bitmap MsTscAx (offsets vérifiés dans mstscax.dll TypeLib)
            // pour éviter ~30+ Mo d'empreinte résidente par session RDP.
            let _ = put_i32(&adv, 72, 0);
            let _ = put_i32(&adv, 800, 0);
            let _ = put_i32(&adv, 520, 4);
            let _ = put_i32(&adv, 1032, 6);
            let _ = put_i32(&adv, 1048, 8);
            let _ = put_i32(&adv, 1288, 8);

            if let Some(pw) = config.password.as_ref()
                && !pw.expose_secret().is_empty()
            {
                let _ = put_secret_bstr(&adv, 896, pw.expose_secret());
            }
        }

        if let Some(secured) = query_subobject(client, 320).or_else(|| query_subobject(client, 240))
        {
            let mode_val: i32 = match config.keyboard_hook_mode {
                KeyboardHookMode::OnLocal => 0,
                KeyboardHookMode::OnRemote => 1,
                KeyboardHookMode::InFullScreenOnly => 2,
            };
            let _ = put_i32(&secured, 88, i32::from(config.multi_monitor));
            let _ = put_i32(&secured, 104, mode_val);
            let _ = put_i32(&secured, 120, if config.redirect_audio { 0 } else { 2 });
        }

        if let Some(non_scriptable) = query_interface(client, &IID_IMS_RDP_CLIENT_NON_SCRIPTABLE_3)
        {
            put_hwnd(&non_scriptable, 120, parent_hwnd);
            let _ = put_bool(&non_scriptable, 168, true);
            let _ = put_bool(&non_scriptable, 184, true);
            let _ = put_bstr(&non_scriptable, 280, "Malvision 2.0 — Bureau à distance");

            if let Some(pw) = config.password.as_ref()
                && !pw.expose_secret().is_empty()
            {
                let _ = put_secret_bstr(&non_scriptable, 24, pw.expose_secret());
                let _ = put_bool(&non_scriptable, 152, false);
            } else {
                type ResetPwdFn = unsafe extern "system" fn(*mut c_void) -> HRESULT;
                let reset_fn: ResetPwdFn = std::mem::transmute(vtable_entry(&non_scriptable, 96));
                let _ = reset_fn(non_scriptable.as_raw());
                let _ = put_bool(&non_scriptable, 152, true);
            }
        }

        if let Some(ns5) = query_interface(client, &IID_IMS_RDP_CLIENT_NON_SCRIPTABLE_5) {
            put_bool(&ns5, 424, config.multi_monitor).map_err(|hr| {
                format!(
                    "Erreur configuration UseMultimon RDP (HRESULT 0x{:08X})",
                    hr.0 as u32
                )
            })?;
        } else if config.multi_monitor {
            return Err(
                "Interface IMsRdpClientNonScriptable5 indisponible pour le mode multi-écrans"
                    .to_string(),
            );
        }

        if config.multi_monitor {
            put_extended_bool(client, "UseMultimon", true);
            put_extended_bool(client, "SpanMonitors", false);
        }

        if let Some(gw) = config
            .gateway_host
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            && let Some(ts) = query_subobject(client, 416)
        {
            let _ = put_bstr(&ts, 56, gw);
            let _ = put_u32(&ts, 72, 1);
            let _ = put_u32(&ts, 88, 1);
            let _ = put_u32(&ts, 104, 4);
        }

        // En dernier juste avant Connect() : FullScreen = VARIANT_TRUE en multi-écrans, VARIANT_FALSE sinon.
        put_bool(client, 336, config.multi_monitor).map_err(|hr| {
            format!(
                "Erreur configuration FullScreen RDP (HRESULT 0x{:08X})",
                hr.0 as u32
            )
        })?;

        Ok(())
    }
}

#[must_use]
pub fn virtual_key_to_scan_code(vk: VIRTUAL_KEY) -> u32 {
    match vk {
        VK_CONTROL | VK_LCONTROL | VK_RCONTROL => 0x1D,
        VK_MENU | VK_LMENU | VK_RMENU => 0x38,
        VK_END => 0x4F,
        VK_DELETE => 0x53,
        VK_INSERT => 0x52,
        VK_HOME => 0x47,
        VK_PRIOR => 0x49,
        VK_NEXT => 0x51,
        VK_LEFT => 0x4B,
        VK_UP => 0x48,
        VK_RIGHT => 0x4D,
        VK_DOWN => 0x50,
        _ => unsafe { MapVirtualKeyW(u32::from(vk.0), MAPVK_VK_TO_VSC) },
    }
}
