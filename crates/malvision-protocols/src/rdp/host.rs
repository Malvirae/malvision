use std::ffi::c_void;

use tokio::sync::mpsc::UnboundedSender;
use windows::Win32::Foundation::{HWND, S_OK};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, CoCreateInstance, IConnectionPoint, IConnectionPointContainer,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, SetParent, WINDOW_EX_STYLE, WS_CHILD, WS_CLIPCHILDREN,
    WS_CLIPSIBLINGS, WS_VISIBLE,
};
use windows_core::{HRESULT, IUnknown, Interface, PCWSTR, w};

use crate::error::{ProtocolError, ProtocolResult};
use crate::rdp::bounds::RdpBoundsTracker;
use crate::rdp::config::{RdpHostBounds, RdpHostEvent, RdpSessionConfig};
use crate::rdp::events::{DIID_IMS_TSC_AX_EVENTS, RdpEventSink};
use crate::rdp::vtable::{
    IID_IMS_RDP_CLIENT_9, IID_IMS_RDP_CLIENT_NON_SCRIPTABLE_3, apply_rdp_configuration, put_hwnd,
    put_i32, query_interface, vtable_entry,
};
use crate::rdp::win32_layer::{
    RDP_CONTROL_CLSIDS, ensure_atl_initialized, ensure_parent_clipping, hide_rdp_hwnd,
    install_rdp_subclass, is_valid_hwnd, position_and_show_rdp_hwnd, remove_rdp_subclass,
};

pub struct RdpNativeHost {
    pub(crate) parent_hwnd: HWND,
    pub(crate) ax_hwnd: HWND,
    pub(crate) rdp_client: Option<IUnknown>,
    connection_point: Option<IConnectionPoint>,
    advise_cookie: u32,
    event_sink: Option<IUnknown>,
    pub(crate) dynamic_resolution: bool,
    pub(crate) custom_resolution: Option<(u32, u32)>,
    pub(crate) multi_monitor: bool,
    pub(crate) last_display_size: Option<(u32, u32)>,
    bounds_tracker: RdpBoundsTracker,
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

            let mut rdp_client_opt: Option<IUnknown> = None;
            for clsid in RDP_CONTROL_CLSIDS {
                let Ok(control_unk) =
                    CoCreateInstance::<_, IUnknown>(clsid, None, CLSCTX_INPROC_SERVER)
                else {
                    continue;
                };
                if let Some(client9) = query_interface(&control_unk, &IID_IMS_RDP_CLIENT_9) {
                    rdp_client_opt = Some(client9);
                    break;
                }
            }

            let rdp_client = rdp_client_opt.ok_or_else(|| {
                ProtocolError::Rdp("Contrôle ActiveX MsTscAx / IMsRdpClient9 indisponible".into())
            })?;

            // Créer un conteneur `AtlAxWin` vide (PCWSTR::null()) pour empêcher tout repli MSHTML,
            // puis y attacher directement l'instance COM vérifiée via `AtlAxAttachControl`.
            let created_hwnd = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("AtlAxWin"),
                PCWSTR::null(),
                WS_CHILD | WS_VISIBLE | WS_CLIPCHILDREN | WS_CLIPSIBLINGS,
                bounds.x,
                bounds.y,
                bounds.width.max(100),
                bounds.height.max(100),
                Some(parent_hwnd),
                None,
                Some(hinstance.into()),
                None,
            )
            .map_err(|e| ProtocolError::Rdp(format!("CreateWindowExW(AtlAxWin) : {e}")))?;

            if created_hwnd.is_invalid() {
                return Err(ProtocolError::Rdp(
                    "Handle AtlAxWin invalide à la création".into(),
                ));
            }

            let mut container_unk: Option<IUnknown> = None;
            let attach_hr =
                (atl.attach_control)(rdp_client.as_raw(), created_hwnd, &mut container_unk);
            if attach_hr.is_err() {
                let _ = DestroyWindow(created_hwnd);
                return Err(ProtocolError::Rdp(format!(
                    "AtlAxAttachControl échoué (HRESULT 0x{:08X})",
                    attach_hr.0 as u32
                )));
            }
            drop(container_unk);

            install_rdp_subclass(created_hwnd);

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
                rdp_client: Some(rdp_client),
                connection_point: Some(cp),
                advise_cookie,
                event_sink: Some(sink_unk),
                dynamic_resolution: true,
                custom_resolution: None,
                multi_monitor: false,
                last_display_size: None,
                bounds_tracker: RdpBoundsTracker::new(bounds, true),
            })
        }
    }

    #[inline]
    pub(crate) fn client_ref(&self) -> Option<&IUnknown> {
        self.rdp_client.as_ref()
    }

    pub fn apply_configuration(&mut self, config: &RdpSessionConfig) -> ProtocolResult<()> {
        let client = self
            .rdp_client
            .as_ref()
            .ok_or_else(|| ProtocolError::Rdp("Contrôle ActiveX RDP détruit".into()))?;
        self.dynamic_resolution = config.dynamic_resolution;
        self.custom_resolution = config.custom_resolution;
        self.multi_monitor = config.multi_monitor;
        self.last_display_size = None;
        unsafe {
            apply_rdp_configuration(client, self.parent_hwnd, config).map_err(ProtocolError::Rdp)
        }
    }

    pub fn connect(&mut self, config: &RdpSessionConfig) -> ProtocolResult<()> {
        if self.is_active() {
            return Err(ProtocolError::Rdp("Session RDP déjà active".into()));
        }
        self.apply_configuration(config)?;
        let client = self
            .rdp_client
            .as_ref()
            .ok_or_else(|| ProtocolError::Rdp("Contrôle ActiveX RDP détruit".into()))?;

        unsafe {
            type ConnectFn = unsafe extern "system" fn(*mut c_void) -> HRESULT;
            let connect_fn: ConnectFn = std::mem::transmute(vtable_entry(client, 264));
            let hr = connect_fn(client.as_raw());
            if hr != S_OK {
                return Err(ProtocolError::Rdp(format!(
                    "IMsRdpClient::Connect() échoué (HRESULT 0x{:08X})",
                    hr.0 as u32
                )));
            }
            if !config.multi_monitor
                && let Some(bounds) = self.bounds_tracker.last_bounds()
            {
                position_and_show_rdp_hwnd(self.parent_hwnd, self.ax_hwnd, bounds, true);
            }
            self.focus();
            Ok(())
        }
    }

    unsafe fn raw_connection_state(client: &IUnknown) -> i16 {
        unsafe {
            type GetConnectedFn = unsafe extern "system" fn(*mut c_void, *mut i16) -> HRESULT;
            let func: GetConnectedFn = std::mem::transmute(vtable_entry(client, 136));
            let mut state: i16 = 0;
            if func(client.as_raw(), &mut state) == S_OK {
                state
            } else {
                0
            }
        }
    }

    #[must_use]
    pub fn connection_state(&self) -> i16 {
        self.rdp_client
            .as_ref()
            .map_or(0, |c| unsafe { Self::raw_connection_state(c) })
    }

    #[must_use]
    pub fn is_active(&self) -> bool {
        self.connection_state() != 0
    }

    #[must_use]
    pub fn hwnd_raw(&self) -> isize {
        self.ax_hwnd.0 as isize
    }

    #[must_use]
    pub fn parent_hwnd_raw(&self) -> isize {
        self.parent_hwnd.0 as isize
    }

    /// Masque immédiatement le contrôle Win32 sans interrompre la session RDP.
    pub fn hide(&mut self) -> bool {
        if !self.bounds_tracker.try_hide() {
            return false;
        }
        unsafe {
            hide_rdp_hwnd(self.parent_hwnd, self.ax_hwnd);
        }
        true
    }

    /// Positionne le HWND enfant sans bloquer et indique si un appel `UpdateSessionDisplaySettings` est souhaité.
    pub fn set_bounds(&mut self, bounds: RdpHostBounds, visible: bool) -> Option<(u32, u32)> {
        if self.multi_monitor && self.is_active() {
            return None;
        }
        let normalized = self.bounds_tracker.try_update(bounds, visible)?;
        unsafe {
            if !is_valid_hwnd(self.ax_hwnd) {
                return None;
            }
            if visible {
                position_and_show_rdp_hwnd(self.parent_hwnd, self.ax_hwnd, normalized, false);
            } else {
                hide_rdp_hwnd(self.parent_hwnd, self.ax_hwnd);
            }

            let state = self.connection_state();
            if state == 0
                && self.custom_resolution.is_none()
                && !self.multi_monitor
                && let Some(client) = self.client_ref()
            {
                let _ = put_i32(client, 144, normalized.width.clamp(640, 4096));
                let _ = put_i32(client, 160, normalized.height.clamp(480, 2160));
                return None;
            }
            if visible
                && state == 1
                && !self.multi_monitor
                && self.dynamic_resolution
                && self.custom_resolution.is_none()
                && normalized.width >= 640
                && normalized.height >= 480
            {
                let target = (
                    (normalized.width as u32).clamp(640, 4096),
                    (normalized.height as u32).clamp(480, 2160),
                );
                if self.last_display_size != Some(target) {
                    return Some(target);
                }
            }
            None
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
                if let Some(client) = self.client_ref()
                    && let Some(ns3) = query_interface(client, &IID_IMS_RDP_CLIENT_NON_SCRIPTABLE_3)
                {
                    put_hwnd(&ns3, 120, new_parent);
                }
            }
            let normalized = self.bounds_tracker.force_set(bounds, visible);
            if visible {
                position_and_show_rdp_hwnd(self.parent_hwnd, self.ax_hwnd, normalized, true);
                self.focus();
            } else {
                hide_rdp_hwnd(self.parent_hwnd, self.ax_hwnd);
            }
        }
        Ok(())
    }

    /// Réapplique le clipping, la visibilité et le Z-order `HWND_TOP` après connexion ou sortie de plein écran.
    pub fn restore_embedded_view(&mut self) {
        if self.multi_monitor && self.is_full_screen() {
            return;
        }
        unsafe {
            if !is_valid_hwnd(self.ax_hwnd) {
                return;
            }
            if self.bounds_tracker.is_visible()
                && let Some(bounds) = self.bounds_tracker.last_bounds()
            {
                position_and_show_rdp_hwnd(self.parent_hwnd, self.ax_hwnd, bounds, true);
                self.focus();
            } else {
                hide_rdp_hwnd(self.parent_hwnd, self.ax_hwnd);
            }
        }
    }

    /// Teardown COM/OLE déterministe aligné sur Malvision v1 :
    /// désactivation du sink, `Unadvise`, `Disconnect()`, release de la référence client
    /// puis `DestroyWindow(ax_hwnd)` afin que `CAxHostWindow` désactive/ferme l'objet OLE une seule fois.
    /// Le trim du Working Set n'est effectué que par l'appelant lorsque la dernière session RDP est fermée.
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

            if let Some(client) = self.rdp_client.take() {
                if Self::raw_connection_state(&client) != 0 {
                    type DisconnectFn = unsafe extern "system" fn(*mut c_void) -> HRESULT;
                    let disc_fn: DisconnectFn = std::mem::transmute(vtable_entry(&client, 272));
                    let _ = disc_fn(client.as_raw());
                }
                drop(client);
            }

            if !self.ax_hwnd.is_invalid() {
                let hwnd = self.ax_hwnd;
                self.ax_hwnd = HWND::default();
                remove_rdp_subclass(hwnd);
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
