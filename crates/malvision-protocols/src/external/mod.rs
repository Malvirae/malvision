pub mod detect;
pub mod launcher;

pub use detect::{
    DetectedExternalApps, detect_anydesk_path, detect_external_apps, detect_rustdesk_path,
    resolve_executable_path, validate_executable_path,
};
pub use launcher::{
    ExternalAppKind, ExternalLaunchOutcome, ExternalPasswordMode, build_anydesk_command_line,
    build_rustdesk_command_line, launch_anydesk, launch_rustdesk, quote_win32_arg,
};
