use std::path::Path;

use malvision_core::KeyboardHookMode;
use malvision_crypto::SecretString;
use malvision_protocols::ProtocolError;
use malvision_protocols::external::{
    ExternalPasswordMode, build_anydesk_command_line, build_rustdesk_command_line,
};
use malvision_protocols::rdp::{
    RdpHostBounds, RdpNativeHost, RdpSessionConfig, build_rdp_file_content,
    classify_disconnect_reason, is_normal_disconnect_code,
};
use tokio::sync::mpsc;

#[test]
fn rdp_session_config_debug_redacts_password() {
    let cfg = RdpSessionConfig {
        host: "10.0.0.10".into(),
        port: 3389,
        username: "admin".into(),
        domain: "CORP".into(),
        password: Some(SecretString::new("SuperSecretRdpPass!".into())),
        dynamic_resolution: true,
        custom_resolution: None,
        redirect_clipboard: true,
        redirect_drives: false,
        redirect_audio: true,
        redirect_printers: false,
        multi_monitor: false,
        gateway_host: Some("rdgw.corp.local".into()),
        keyboard_hook_mode: KeyboardHookMode::InFullScreenOnly,
        width: 1280,
        height: 720,
    };

    let dbg = format!("{cfg:?}");
    assert!(!dbg.contains("SuperSecretRdpPass!"));
    assert!(dbg.contains("[REDACTED]"));
}

#[cfg(windows)]
#[test]
fn mstscax_com_host_instantiates_resizes_and_destroys_cleanly() {
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::System::Ole::{OleInitialize, OleUninitialize};
    use windows::Win32::UI::WindowsAndMessaging::{
        CW_USEDEFAULT, CreateWindowExW, DestroyWindow, GWL_STYLE, GetWindowLongPtrW,
        WINDOW_EX_STYLE, WS_CHILD, WS_CLIPCHILDREN, WS_CLIPSIBLINGS, WS_OVERLAPPEDWINDOW,
    };
    use windows_core::w;

    unsafe {
        let _ = OleInitialize(None);
        let hinstance = GetModuleHandleW(None).expect("GetModuleHandleW");
        let parent = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("STATIC"),
            w!("MalvisionV2TestParent"),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            960,
            600,
            None,
            None,
            Some(hinstance.into()),
            None,
        )
        .expect("parent window");

        // Simule le conteneur frère WRY_WEBVIEW créé sans WS_CLIPSIBLINGS
        let sibling_webview = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("STATIC"),
            w!("SimulatedWryWebview"),
            WS_CHILD,
            0,
            0,
            960,
            600,
            Some(parent),
            None,
            Some(hinstance.into()),
            None,
        )
        .expect("sibling webview window");

        let (tx, _rx) = mpsc::unbounded_channel();
        let mut host = RdpNativeHost::create(
            parent.0 as isize,
            RdpHostBounds {
                x: 0,
                y: 0,
                width: 960,
                height: 600,
            },
            tx,
        )
        .expect("MsTscAx ActiveX instantiation");

        assert_ne!(host.hwnd_raw(), 0);
        assert_eq!(host.connection_state(), 0);
        assert_ne!(
            GetWindowLongPtrW(parent, GWL_STYLE) & (WS_CLIPCHILDREN.0 as isize),
            0,
            "parent HWND must have WS_CLIPCHILDREN enabled"
        );
        assert_ne!(
            GetWindowLongPtrW(sibling_webview, GWL_STYLE) & (WS_CLIPSIBLINGS.0 as isize),
            0,
            "sibling WRY_WEBVIEW child must have WS_CLIPSIBLINGS enabled"
        );

        let cfg = RdpSessionConfig {
            host: "10.0.0.10".into(),
            port: 3389,
            username: "admin".into(),
            domain: "CORP".into(),
            password: Some(SecretString::new("TestSecret!".into())),
            dynamic_resolution: true,
            custom_resolution: None,
            redirect_clipboard: true,
            redirect_drives: true,
            redirect_audio: true,
            redirect_printers: false,
            multi_monitor: false,
            gateway_host: Some("rdgw.corp.local".into()),
            keyboard_hook_mode: KeyboardHookMode::InFullScreenOnly,
            width: 1024,
            height: 768,
        };
        host.apply_configuration(&cfg)
            .expect("apply full RDP COM configuration");
        host.set_fullscreen(false)
            .expect("put_FullScreen(false) must succeed without E_POINTER");
        assert!(!host.is_full_screen());

        let _ = host.set_bounds(
            RdpHostBounds {
                x: 10,
                y: 20,
                width: 1024,
                height: 768,
            },
            true,
        );
        let desc = host.describe_disconnect(516);
        assert!(!desc.is_empty());

        let parent2 = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("STATIC"),
            w!("MalvisionV2TestParent2"),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            800,
            500,
            None,
            None,
            Some(hinstance.into()),
            None,
        )
        .expect("second parent window");
        let sibling2 = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("STATIC"),
            w!("SimulatedDetachedWryWebview"),
            WS_CHILD,
            0,
            0,
            800,
            500,
            Some(parent2),
            None,
            Some(hinstance.into()),
            None,
        )
        .expect("second sibling webview");

        host.reparent(
            parent2.0 as isize,
            RdpHostBounds {
                x: 0,
                y: 0,
                width: 800,
                height: 500,
            },
            true,
        )
        .expect("reparent MsTscAx");
        assert_ne!(
            GetWindowLongPtrW(parent2, GWL_STYLE) & (WS_CLIPCHILDREN.0 as isize),
            0
        );
        assert_ne!(
            GetWindowLongPtrW(sibling2, GWL_STYLE) & (WS_CLIPSIBLINGS.0 as isize),
            0
        );
        host.set_fullscreen(false)
            .expect("put_FullScreen(false) after reparent must succeed");

        host.disconnect_and_destroy();
        drop(host);
        let _ = DestroyWindow(sibling2);
        let _ = DestroyWindow(parent2);
        let _ = DestroyWindow(sibling_webview);
        let _ = DestroyWindow(parent);
        OleUninitialize();
    }
}

#[cfg(windows)]
#[test]
fn mstscax_use_multimon_com_roundtrip() {
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::System::Ole::{OleInitialize, OleUninitialize};
    use windows::Win32::UI::WindowsAndMessaging::{
        CW_USEDEFAULT, CreateWindowExW, DestroyWindow, WINDOW_EX_STYLE, WS_OVERLAPPEDWINDOW,
    };
    use windows_core::w;

    unsafe {
        let _ = OleInitialize(None);
        let hinstance = GetModuleHandleW(None).expect("GetModuleHandleW");
        let parent = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("STATIC"),
            w!("MalvisionV2MultimonTest"),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            800,
            600,
            None,
            None,
            Some(hinstance.into()),
            None,
        )
        .expect("parent window");

        let (tx, _rx) = mpsc::unbounded_channel();
        let mut host = RdpNativeHost::create(
            parent.0 as isize,
            RdpHostBounds {
                x: 0,
                y: 0,
                width: 800,
                height: 600,
            },
            tx,
        )
        .expect("MsTscAx ActiveX instantiation");

        host.set_use_multimon(true).expect("put_UseMultimon(true)");
        assert!(
            host.use_multimon().expect("get_UseMultimon()"),
            "UseMultimon must read back true after setting true"
        );

        host.set_use_multimon(false)
            .expect("put_UseMultimon(false)");
        assert!(
            !host.use_multimon().expect("get_UseMultimon()"),
            "UseMultimon must read back false after setting false"
        );

        let mm_cfg = RdpSessionConfig {
            host: "10.0.0.10".into(),
            port: 3389,
            username: "admin".into(),
            domain: "".into(),
            password: None,
            dynamic_resolution: true,
            custom_resolution: None,
            redirect_clipboard: true,
            redirect_drives: false,
            redirect_audio: false,
            redirect_printers: false,
            multi_monitor: true,
            gateway_host: None,
            keyboard_hook_mode: KeyboardHookMode::OnRemote,
            width: 800,
            height: 600,
        };
        host.apply_configuration(&mm_cfg)
            .expect("apply multi_monitor configuration");
        assert!(
            host.use_multimon().expect("get_UseMultimon after config"),
            "UseMultimon must stay enabled when multi_monitor=true"
        );
        match host.remote_monitor_count() {
            Ok(count) => assert!(count <= 64),
            Err(ProtocolError::Rdp(msg)) => {
                // MsTscAx renvoie E_FAIL (0x80004005) tant que la session n'est pas connectée.
                assert!(
                    msg.contains("0x80004005"),
                    "unexpected get_RemoteMonitorCount error while disconnected: {msg}"
                );
            }
            Err(other) => panic!("unexpected error variant: {other}"),
        }
        host.hide();

        host.disconnect_and_destroy();
        drop(host);
        let _ = DestroyWindow(parent);
        OleUninitialize();
    }
}

#[test]
fn external_command_builders_protect_passwords_and_block_injection() {
    let any_exe = Path::new(r"C:\Program Files (x86)\AnyDesk\AnyDesk.exe");
    let any_w = build_anydesk_command_line(any_exe, "123 456 789", true).expect("anydesk cmd");
    let any_str = String::from_utf16_lossy(&any_w[..any_w.len() - 1]);
    assert!(any_str.contains("--with-password"));
    assert!(!any_str.contains("MySecret"));

    assert!(build_anydesk_command_line(any_exe, "123 && calc", false).is_err());
    assert!(build_anydesk_command_line(any_exe, "-oProxyCommand=bad", false).is_err());

    let rust_exe = Path::new(r"C:\Program Files\RustDesk\rustdesk.exe");
    let secret = SecretString::new("RustDeskSecret!".into());

    let (safe_w, safe_mode) =
        build_rustdesk_command_line(rust_exe, "987654321", Some(&secret), false)
            .expect("rustdesk safe mode");
    let safe_str = String::from_utf16_lossy(&safe_w[..safe_w.len() - 1]);
    assert_eq!(safe_mode, ExternalPasswordMode::ClipboardRecommended);
    assert!(!safe_str.contains("--password"));
    assert!(!safe_str.contains("RustDeskSecret!"));

    let (optin_w, optin_mode) =
        build_rustdesk_command_line(rust_exe, "987654321", Some(&secret), true)
            .expect("rustdesk default auto-password mode");
    let optin_str = String::from_utf16_lossy(&optin_w[..optin_w.len() - 1]);
    assert_eq!(optin_mode, ExternalPasswordMode::CliOptIn);
    assert!(optin_str.contains("--connect \"987654321\""));
    assert!(optin_str.contains("--password \"RustDeskSecret!\""));

    let (no_pwd_w, no_pwd_mode) = build_rustdesk_command_line(rust_exe, "987654321", None, true)
        .expect("rustdesk without password");
    let no_pwd_str = String::from_utf16_lossy(&no_pwd_w[..no_pwd_w.len() - 1]);
    assert_eq!(no_pwd_mode, ExternalPasswordMode::None);
    assert!(!no_pwd_str.contains("--password"));

    let empty_secret = SecretString::new(String::new());
    let (empty_w, empty_mode) =
        build_rustdesk_command_line(rust_exe, "987654321", Some(&empty_secret), true)
            .expect("rustdesk with empty password");
    let empty_str = String::from_utf16_lossy(&empty_w[..empty_w.len() - 1]);
    assert_eq!(empty_mode, ExternalPasswordMode::None);
    assert!(!empty_str.contains("--password"));

    assert!(build_rustdesk_command_line(rust_exe, "123|evil", None, false).is_err());
}

#[test]
fn mstsc_native_rdp_file_generation_never_leaks_password() {
    let secret = "UltraSecretRdpPassword!42";
    let cfg = RdpSessionConfig {
        host: "192.168.10.25".into(),
        port: 3390,
        username: "admin".into(),
        domain: "CORP".into(),
        password: Some(SecretString::new(secret.into())),
        dynamic_resolution: true,
        custom_resolution: None,
        redirect_clipboard: true,
        redirect_drives: true,
        redirect_audio: false,
        redirect_printers: true,
        multi_monitor: true,
        gateway_host: Some("rdgw.corp.local".into()),
        keyboard_hook_mode: KeyboardHookMode::OnRemote,
        width: 1920,
        height: 1080,
    };

    let content = build_rdp_file_content(&cfg);
    assert!(!content.contains(secret));
    assert!(!content.contains("password 51"));
    assert!(content.contains("full address:s:192.168.10.25:3390"));
    assert!(content.contains("use multimon:i:1"));
    assert!(content.contains("screen mode id:i:2"));
    assert!(content.contains("smart sizing:i:0"));
    assert!(content.contains("redirectclipboard:i:1"));
    assert!(content.contains("drivestoredirect:s:*"));
    assert!(content.contains("audiomode:i:2"));
    assert!(content.contains("redirectprinters:i:1"));
    assert!(content.contains("gatewayhostname:s:rdgw.corp.local"));
    assert!(content.contains("username:s:CORP\\admin"));
}

#[test]
fn rdp_disconnect_codes_1_2_3_return_clean_french_messages_never_internal_error() {
    for code in [1, 2, 3] {
        assert!(is_normal_disconnect_code(code));
        let info = classify_disconnect_reason(code).expect("mapped");
        assert!(!info.is_error);
        assert!(!info.message.to_lowercase().contains("erreur interne"));
    }
    assert_eq!(
        classify_disconnect_reason(2).expect("2").message,
        "Vous avez fermé la session sur le poste distant."
    );
    assert_eq!(
        classify_disconnect_reason(3).expect("3").message,
        "La session a été fermée par le serveur distant."
    );
    for (code, expected_err) in [
        (5, false),
        (260, true),
        (264, true),
        (516, true),
        (2055, true),
        (2825, true),
    ] {
        let info = classify_disconnect_reason(code).expect("mapped");
        assert_eq!(info.is_error, expected_err);
        assert!(!info.message.to_lowercase().contains("erreur interne"));
    }
}
