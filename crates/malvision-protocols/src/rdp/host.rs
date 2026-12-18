use std::ffi::c_void;
use std::sync::OnceLock;

use tokio::sync::mpsc::UnboundedSender;
use windows::Win32::Foundation::{HWND, S_OK};
use windows::Win32::System::Com::{IConnectionPoint, IConnectionPointContainer};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress, LoadLibraryW};
use windows::Win32::System::Ole::{IOleObject, OLEIVERB_UIACTIVATE};
use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, GW_CHILD, GetClientRect, GetWindow, SetParent, WINDOW_EX_STYLE,
    WS_CHILD, WS_CLIPCHILDREN, WS_CLIPSIBLINGS, WS_VISIBLE,
};
use windows_core::{HRESULT, IUnknown, Interface, PCWSTR, s, w};

use crate::error::{ProtocolError, ProtocolResult};
use crate::rdp::config::{RdpHostBounds, RdpHostEvent, RdpSessionConfig};
use crate::rdp::events::{DIID_IMS_TSC_AX_EVENTS, RdpEventSink};
use crate::rdp::vtable::{
    IID_IMS_RDP_CLIENT_9, IID_IMS_RDP_CLIENT_NON_SCRIPTABLE_3, apply_rdp_configuration, put_hwnd,
    put_i32, query_interface, vtable_entry,
};
use crate::rdp::win32_layer::{
    ensure_parent_clipping, hide_rdp_hwnd, is_valid_hwnd, position_and_show_rdp_hwnd,
};

type AtlAxWinInitFn = unsafe extern "system" fn() -> i32;
type AtlAxGetControlFn = unsafe extern "system" fn(HWND, *mut Option<IUnknown>) -> HRESULT;

const RDP_CONTROL_IDENTIFIERS: &[PCWSTR] = &[
    w!("{3F859AA3-C2D4-4FAA-B0E4-FD0C9C4E5E3A}"),
    w!("{1DF7C823-B2D4-4B54-975A-F2AC5D7CF8B8}"),
    w!("{A0C63C30-F08D-4AB4-907C-34905D770C7D}"),
    w!("{8B918B82-7985-4C24-89DF-C33AD2BBFBCD}"),
    w!("{A3BC03A0-041D-42E3-AD22-882B7865C9C5}"),
    w!("MsTscAx.MsTscAx.13"),
    w!("MsTscAx.MsTscAx.12"),
    w!("MsTscAx.MsTscAx.11"),
    w!("MsTscAx.MsTscAx.10"),
    w!("MsTscAx.MsTscAx.9"),
];

#[derive(Clone, Copy)]
struct AtlProcs {
    get_control: AtlAxGetControlFn,
}

static ATL_INIT: OnceLock<Result<AtlProcs, String>> = OnceLock::new();

fn ensure_atl_initialized() -> ProtocolResult<AtlProcs> {
    let res = ATL_INIT.get_or_init(|| unsafe {
        let atl_mod = LoadLibraryW(w!("atl.dll"))
            .map_err(|e| format!("Impossible de charger atl.dll : {e}"))?;
        let init_proc = GetProcAddress(atl_mod, s!("AtlAxWinInit"))
            .ok_or_else(|| "AtlAxWinInit introuvable dans atl.dll".to_string())?;
        let get_ctrl_proc = GetProcAddress(atl_mod, s!("AtlAxGetControl"))
            .ok_or_else(|| "AtlAxGetControl introuvable dans atl.dll".to_string())?;

        let atl_ax_win_init: AtlAxWinInitFn = std::mem::transmute(init_proc);
        let get_control: AtlAxGetControlFn = std::mem::transmute(get_ctrl_proc);
        if atl_ax_win_init() == 0 {
            return Err("Échec de AtlAxWinInit()".to_string());
        }
        Ok(AtlProcs { get_control })
    });
    res.clone().map_err(ProtocolError::Rdp)
}

pub struct RdpNativeHost {
    pub(crate) parent_hwnd: HWND,
    pub(crate) ax_hwnd: HWND,
    pub(crate) rdp_client: IUnknown,
    connection_point: Option<IConnectionPoint>,
    advise_cookie: u32,
    event_sink: Option<IUnknown>,
    dynamic_resolution: bool,
    custom_resolution: Option<(u32, u32)>,
    last_display_size: Option<(u32, u32)>,
    last_bounds: RdpHostBounds,
    last_visible: bool,
}

impl RdpNativeHost {
    pub fn create(
        parent_hwnd_raw: isize,
        bounds: RdpHostBounds,
        event_tx: UnboundedSender<RdpHostEvent>,
    ) -> ProtocolResult<Self> {
        let atl = ensure_atl_initialized()?;
        let parent_hwnd = HWND(parent_hwnd_raw as *mut c_void);

        unsafe {
            ensure_parent_clipping(parent_hwnd);
            let hinstance = GetModuleHandleW(None)
                .map_err(|e| ProtocolError::Rdp(format!("GetModuleHandleW : {e}")))?;

            let mut created_hwnd = HWND::default();
            let mut rdp_client_opt: Option<IUnknown> = None;

            for &progid in RDP_CONTROL_IDENTIFIERS {
                let hwnd_res = CreateWindowExW(
                    WINDOW_EX_STYLE(0),
                    w!("AtlAxWin"),
                    progid,
                    WS_CHILD | WS_VISIBLE | WS_CLIPCHILDREN | WS_CLIPSIBLINGS,
                    bounds.x,
                    bounds.y,
                    bounds.width.max(100),
                    bounds.height.max(100),
                    Some(parent_hwnd),
                    None,
                    Some(hinstance.into()),
                    None,
                );

                if let Ok(hwnd) = hwnd_res
                    && !hwnd.is_invalid()
                {
                    let mut unk: Option<IUnknown> = None;
                    if (atl.get_control)(hwnd, &mut unk).is_ok()
                        && let Some(control_unk) = unk
                        && let Some(client9) = query_interface(&control_unk, &IID_IMS_RDP_CLIENT_9)
                    {
                        created_hwnd = hwnd;
                        rdp_client_opt = Some(client9);
                        break;
                    }
                    let _ = DestroyWindow(hwnd);
                }
            }

            let rdp_client = rdp_client_opt.ok_or_else(|| {
                ProtocolError::Rdp("Contrôle ActiveX MsTscAx / IMsRdpClient9 indisponible".into())
            })?;

            let cpc = rdp_client
                .cast::<IConnectionPointContainer>()
                .map_err(|e| ProtocolError::Rdp(format!("IConnectionPointContainer : {e}")))?;
            let cp = cpc
                .FindConnectionPoint(&DIID_IMS_TSC_AX_EVENTS)
                .map_err(|e| ProtocolError::Rdp(format!("FindConnectionPoint : {e}")))?;
            let sink_unk = RdpEventSink::new_com_unknown(event_tx);
            let advise_cookie = cp
                .Advise(&sink_unk)
                .map_err(|e| ProtocolError::Rdp(format!("IConnectionPoint::Advise : {e}")))?;

            position_and_show_rdp_hwnd(parent_hwnd, created_hwnd, bounds, true);

            Ok(Self {
                parent_hwnd,
                ax_hwnd: created_hwnd,
                rdp_client,
                connection_point: Some(cp),
                advise_cookie,
                event_sink: Some(sink_unk),
                dynamic_resolution: true,
                custom_resolution: None,
                last_display_size: None,
                last_bounds: bounds,
                last_visible: true,
            })
        }
    }

    pub fn apply_configuration(&mut self, config: &RdpSessionConfig) -> ProtocolResult<()> {
        self.dynamic_resolution = config.dynamic_resolution;
        self.custom_resolution = config.custom_resolution;
        self.last_display_size = None;
        unsafe {
            apply_rdp_configuration(&self.rdp_client, self.parent_hwnd, config)
                .map_err(ProtocolError::Rdp)
        }
    }

    pub fn connect(&mut self, config: &RdpSessionConfig) -> ProtocolResult<()> {
        if self.is_active() {
            return Err(ProtocolError::Rdp("Session RDP déjà active".into()));
        }
        self.apply_configuration(config)?;

        unsafe {
            type ConnectFn = unsafe extern "system" fn(*mut c_void) -> HRESULT;
            let connect_fn: ConnectFn = std::mem::transmute(vtable_entry(&self.rdp_client, 264));
            let hr = connect_fn(self.rdp_client.as_raw());
            if hr != S_OK {
                return Err(ProtocolError::Rdp(format!(
                    "IMsRdpClient::Connect() échoué (HRESULT 0x{:08X})",
                    hr.0 as u32
                )));
            }
            position_and_show_rdp_hwnd(self.parent_hwnd, self.ax_hwnd, self.last_bounds, true);
            self.focus();
            Ok(())
        }
    }

    #[must_use]
    pub fn connection_state(&self) -> i16 {
        unsafe {
            type GetConnectedFn = unsafe extern "system" fn(*mut c_void, *mut i16) -> HRESULT;
            let func: GetConnectedFn = std::mem::transmute(vtable_entry(&self.rdp_client, 136));
            let mut state: i16 = 0;
            if func(self.rdp_client.as_raw(), &mut state) == S_OK {
                state
            } else {
                0
            }
        }
    }

    #[must_use]
    pub fn is_active(&self) -> bool {
        self.connection_state() != 0
    }

    #[must_use]
    pub fn hwnd_raw(&self) -> isize {
        self.ax_hwnd.0 as isize
    }

    /// Positionne le HWND enfant sans bloquer et indique si un appel `UpdateSessionDisplaySettings` est souhaité.
    pub fn set_bounds(&mut self, bounds: RdpHostBounds, visible: bool) -> Option<(u32, u32)> {
        self.last_bounds = bounds;
        self.last_visible = visible;
        unsafe {
            if !is_valid_hwnd(self.ax_hwnd) {
                return None;
            }
            let w = bounds.width.max(100);
            let h = bounds.height.max(100);
            if visible {
                position_and_show_rdp_hwnd(self.parent_hwnd, self.ax_hwnd, bounds, false);
            } else {
                hide_rdp_hwnd(self.ax_hwnd);
            }

            let state = self.connection_state();
            if state == 0 && self.custom_resolution.is_none() {
                let _ = put_i32(&self.rdp_client, 144, w.clamp(640, 4096));
                let _ = put_i32(&self.rdp_client, 160, h.clamp(480, 2160));
                return None;
            }
            if visible && state == 1 && self.dynamic_resolution && self.custom_resolution.is_none()
            {
                let target = ((w as u32).clamp(640, 4096), (h as u32).clamp(480, 2160));
                if self.last_display_size != Some(target) {
                    return Some(target);
                }
            }
            None
        }
    }

    pub fn apply_display_settings(&mut self, width: u32, height: u32) {
        if self.connection_state() != 1
            || !self.dynamic_resolution
            || self.custom_resolution.is_some()
        {
            return;
        }
        let uw = width.clamp(640, 4096);
        let uh = height.clamp(480, 2160);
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
            let update_fn: UpdateDisplayFn =
                std::mem::transmute(vtable_entry(&self.rdp_client, 552));
            if update_fn(self.rdp_client.as_raw(), uw, uh, uw, uh, 0, 100, 100) == S_OK {
                self.last_display_size = Some((uw, uh));
            }
        }
    }

    pub fn reparent(
        &mut self,
        new_parent_hwnd_raw: isize,
        bounds: RdpHostBounds,
        visible: bool,
    ) -> ProtocolResult<()> {
        let new_parent = HWND(new_parent_hwnd_raw as *mut c_void);
        unsafe {
            if !is_valid_hwnd(self.ax_hwnd) {
                return Err(ProtocolError::Rdp(
                    "Fenêtre ActiveX RDP invalide ou détruite".into(),
                ));
            }
            ensure_parent_clipping(new_parent);
            if self.parent_hwnd != new_parent {
                let _ = SetParent(self.ax_hwnd, Some(new_parent));
                self.parent_hwnd = new_parent;
                if let Some(ns3) =
                    query_interface(&self.rdp_client, &IID_IMS_RDP_CLIENT_NON_SCRIPTABLE_3)
                {
                    put_hwnd(&ns3, 120, new_parent);
                }
            }
            self.last_bounds = bounds;
            self.last_visible = visible;
            if visible {
                position_and_show_rdp_hwnd(self.parent_hwnd, self.ax_hwnd, bounds, true);
                self.focus();
            } else {
                hide_rdp_hwnd(self.ax_hwnd);
            }
        }
        Ok(())
    }

    /// Réapplique le clipping, la visibilité et le Z-order `HWND_TOP` après connexion ou sortie de plein écran.
    pub fn restore_embedded_view(&mut self) {
        unsafe {
            if !is_valid_hwnd(self.ax_hwnd) {
                return;
            }
            if self.last_visible {
                position_and_show_rdp_hwnd(self.parent_hwnd, self.ax_hwnd, self.last_bounds, true);
                self.focus();
            } else {
                hide_rdp_hwnd(self.ax_hwnd);
            }
        }
    }

    pub fn focus(&self) {
        unsafe {
            if !self.ax_hwnd.is_invalid() {
                let _ = SetFocus(Some(self.ax_hwnd));
                if let Ok(child) = GetWindow(self.ax_hwnd, GW_CHILD)
                    && !child.is_invalid()
                {
                    let _ = SetFocus(Some(child));
                }
            }
            if let Ok(ole_obj) = self.rdp_client.cast::<IOleObject>() {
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

    pub fn disconnect_and_destroy(&mut self) {
        unsafe {
            if let Some(sink_unk) = &self.event_sink {
                RdpEventSink::deactivate(sink_unk);
            }
            if let Some(cp) = self.connection_point.take()
                && self.advise_cookie != 0
            {
                let _ = cp.Unadvise(self.advise_cookie);
                self.advise_cookie = 0;
            }
            self.event_sink = None;
            if self.is_active() {
                type DisconnectFn = unsafe extern "system" fn(*mut c_void) -> HRESULT;
                let disc_fn: DisconnectFn =
                    std::mem::transmute(vtable_entry(&self.rdp_client, 272));
                let _ = disc_fn(self.rdp_client.as_raw());
            }
            if !self.ax_hwnd.is_invalid() {
                let hwnd = self.ax_hwnd;
                self.ax_hwnd = HWND::default();
                let _ = DestroyWindow(hwnd);
            }
        }
    }
}

impl Drop for RdpNativeHost {
    fn drop(&mut self) {
        self.disconnect_and_destroy();
    }
}
