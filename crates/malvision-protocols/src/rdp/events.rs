use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use tokio::sync::mpsc::UnboundedSender;
use windows::Win32::Foundation::{E_NOINTERFACE, E_NOTIMPL, E_POINTER, S_OK, VARIANT_TRUE};
use windows::Win32::System::Com::{DISPATCH_FLAGS, DISPPARAMS, EXCEPINFO, IDispatch, ITypeInfo};
use windows::Win32::System::Variant::{VARIANT, VT_BYREF, VT_I2, VT_I4, VT_UI4};
use windows_core::{GUID, HRESULT, IUnknown, Interface, PCWSTR};

use crate::rdp::config::{
    LogonErrorClassification, RdpHostEvent, classify_logon_error, fallback_disconnect_reason,
};

pub const DIID_IMS_TSC_AX_EVENTS: GUID = GUID::from_u128(0x336d5562_efa8_482e_8cb3_c5c0fc7a7db6);

#[repr(C)]
struct RawDispatchVtbl {
    query_interface:
        unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
    add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
    get_type_info_count: unsafe extern "system" fn(*mut c_void, *mut u32) -> HRESULT,
    get_type_info: unsafe extern "system" fn(*mut c_void, u32, u32, *mut *mut ITypeInfo) -> HRESULT,
    get_ids_of_names: unsafe extern "system" fn(
        *mut c_void,
        *const GUID,
        *const PCWSTR,
        u32,
        u32,
        *mut i32,
    ) -> HRESULT,
    invoke: unsafe extern "system" fn(
        *mut c_void,
        i32,
        *const GUID,
        u32,
        DISPATCH_FLAGS,
        *const DISPPARAMS,
        *mut VARIANT,
        *mut EXCEPINFO,
        *mut u32,
    ) -> HRESULT,
}

#[repr(C)]
pub struct RdpEventSink {
    vtbl: *const RawDispatchVtbl,
    ref_count: AtomicU32,
    active: AtomicBool,
    event_tx: UnboundedSender<RdpHostEvent>,
}

static RDP_EVENT_SINK_VTBL: RawDispatchVtbl = RawDispatchVtbl {
    query_interface: sink_query_interface,
    add_ref: sink_add_ref,
    release: sink_release,
    get_type_info_count: sink_get_type_info_count,
    get_type_info: sink_get_type_info,
    get_ids_of_names: sink_get_ids_of_names,
    invoke: sink_invoke,
};

impl RdpEventSink {
    pub fn new_com_unknown(event_tx: UnboundedSender<RdpHostEvent>) -> IUnknown {
        let boxed = Box::new(Self {
            vtbl: &RDP_EVENT_SINK_VTBL,
            ref_count: AtomicU32::new(1),
            active: AtomicBool::new(true),
            event_tx,
        });
        unsafe { IUnknown::from_raw(Box::into_raw(boxed).cast()) }
    }

    pub(crate) unsafe fn deactivate(sink_unk: &IUnknown) {
        let raw = sink_unk.as_raw() as *const Self;
        if !raw.is_null() {
            unsafe { (*raw).active.store(false, Ordering::Release) };
        }
    }
}

unsafe extern "system" fn sink_query_interface(
    this: *mut c_void,
    riid: *const GUID,
    ppv: *mut *mut c_void,
) -> HRESULT {
    unsafe {
        if ppv.is_null() {
            return E_POINTER;
        }
        *ppv = std::ptr::null_mut();
        if riid.is_null() {
            return E_NOINTERFACE;
        }
        let iid = *riid;
        if iid == IUnknown::IID || iid == IDispatch::IID || iid == DIID_IMS_TSC_AX_EVENTS {
            *ppv = this;
            sink_add_ref(this);
            S_OK
        } else {
            E_NOINTERFACE
        }
    }
}

unsafe extern "system" fn sink_add_ref(this: *mut c_void) -> u32 {
    unsafe {
        let obj = &*(this as *const RdpEventSink);
        obj.ref_count.fetch_add(1, Ordering::Relaxed) + 1
    }
}

unsafe extern "system" fn sink_release(this: *mut c_void) -> u32 {
    unsafe {
        let obj = &*(this as *const RdpEventSink);
        let prev = obj.ref_count.fetch_sub(1, Ordering::Release);
        if prev == 1 {
            std::sync::atomic::fence(Ordering::Acquire);
            drop(Box::from_raw(this as *mut RdpEventSink));
            0
        } else {
            prev - 1
        }
    }
}

unsafe extern "system" fn sink_get_type_info_count(
    _this: *mut c_void,
    pctinfo: *mut u32,
) -> HRESULT {
    unsafe {
        if !pctinfo.is_null() {
            *pctinfo = 0;
        }
        S_OK
    }
}

unsafe extern "system" fn sink_get_type_info(
    _this: *mut c_void,
    _itinfo: u32,
    _lcid: u32,
    pptinfo: *mut *mut ITypeInfo,
) -> HRESULT {
    unsafe {
        if !pptinfo.is_null() {
            *pptinfo = std::ptr::null_mut();
        }
        E_NOTIMPL
    }
}

unsafe extern "system" fn sink_get_ids_of_names(
    _this: *mut c_void,
    _riid: *const GUID,
    _rgsznames: *const PCWSTR,
    _cnames: u32,
    _lcid: u32,
    _rgdispid: *mut i32,
) -> HRESULT {
    E_NOTIMPL
}

unsafe extern "system" fn sink_invoke(
    this: *mut c_void,
    dispidmember: i32,
    _riid: *const GUID,
    _lcid: u32,
    _wflags: DISPATCH_FLAGS,
    pdispparams: *const DISPPARAMS,
    _pvarresult: *mut VARIANT,
    _pexcepinfo: *mut EXCEPINFO,
    _puargerr: *mut u32,
) -> HRESULT {
    unsafe {
        let obj = &*(this as *const RdpEventSink);
        if !obj.active.load(Ordering::Acquire) {
            return S_OK;
        }

        let first_int_arg = || -> i32 {
            if pdispparams.is_null() {
                return 0;
            }
            let dp = &*pdispparams;
            if dp.cArgs == 0 || dp.rgvarg.is_null() {
                return 0;
            }
            let arg = &*dp.rgvarg.add((dp.cArgs - 1) as usize);
            let vt = arg.Anonymous.Anonymous.vt;
            if vt == VT_I4 || vt == VT_UI4 {
                arg.Anonymous.Anonymous.Anonymous.lVal
            } else if vt == VT_I2 {
                i32::from(arg.Anonymous.Anonymous.Anonymous.iVal)
            } else if (vt.0 & VT_BYREF.0) != 0 && (vt.0 & !VT_BYREF.0) == VT_I4.0 {
                let pl = arg.Anonymous.Anonymous.Anonymous.plVal;
                if !pl.is_null() { *pl } else { 0 }
            } else {
                0
            }
        };

        match dispidmember {
            1 => {
                let _ = obj.event_tx.send(RdpHostEvent::Connecting);
            }
            2 | 3 => {
                let _ = obj.event_tx.send(RdpHostEvent::Connected);
            }
            4 => {
                let code = first_int_arg();
                let _ = obj.event_tx.send(RdpHostEvent::Disconnected {
                    code,
                    reason: fallback_disconnect_reason(code, 0),
                });
            }
            5 => {
                let _ = obj.event_tx.send(RdpHostEvent::FullscreenChanged(true));
            }
            6 => {
                let _ = obj.event_tx.send(RdpHostEvent::FullscreenChanged(false));
            }
            10 => {
                let code = first_int_arg();
                let _ = obj.event_tx.send(RdpHostEvent::FatalError(format!(
                    "Erreur fatale RDP (code={code})"
                )));
            }
            15 => {
                if !pdispparams.is_null() {
                    let dp = &*pdispparams;
                    if dp.cArgs >= 1 && !dp.rgvarg.is_null() {
                        let arg = &*dp.rgvarg;
                        let pbool = arg.Anonymous.Anonymous.Anonymous.pboolVal;
                        if !pbool.is_null() {
                            *pbool = VARIANT_TRUE;
                        }
                    }
                }
            }
            17 | 34 => {
                let _ = obj.event_tx.send(RdpHostEvent::AutoReconnecting);
            }
            22 => {
                let code = first_int_arg();
                match classify_logon_error(code) {
                    LogonErrorClassification::Informational => {
                        tracing::debug!(code, "RDP OnLogonError informational code ignored");
                    }
                    LogonErrorClassification::Warning(message) => {
                        let _ = obj
                            .event_tx
                            .send(RdpHostEvent::LogonNotice { code, message });
                    }
                }
            }
            _ => {}
        }
        S_OK
    }
}
