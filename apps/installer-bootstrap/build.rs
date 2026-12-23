use std::env;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use flate2::Compression;
use flate2::write::GzEncoder;

fn write_gzip_file(src: &Path, dst: &Path) {
    let mut input = match File::open(src) {
        Ok(f) => f,
        Err(e) => panic!("Cannot open '{}': {e}", src.display()),
    };
    let output = match File::create(dst) {
        Ok(f) => f,
        Err(e) => panic!("Cannot create '{}': {e}", dst.display()),
    };
    let mut encoder = GzEncoder::new(output, Compression::best());
    if let Err(e) = io::copy(&mut input, &mut encoder) {
        panic!("Cannot gzip '{}': {e}", src.display());
    }
    if let Err(e) = encoder.finish() {
        panic!("Cannot finish gzip '{}': {e}", dst.display());
    }
}

fn write_stub_gzip(dst: &Path, content: &[u8]) {
    let output = match File::create(dst) {
        Ok(f) => f,
        Err(e) => panic!("Cannot create stub '{}': {e}", dst.display()),
    };
    let mut encoder = GzEncoder::new(output, Compression::fast());
    if let Err(e) = io::Write::write_all(&mut encoder, content) {
        panic!("Cannot write stub gzip '{}': {e}", dst.display());
    }
    if let Err(e) = encoder.finish() {
        panic!("Cannot finish stub gzip '{}': {e}", dst.display());
    }
}

fn stage_payloads(out_dir: &Path) -> bool {
    println!("cargo:rustc-check-cfg=cfg(malvision_real_payload)");
    println!("cargo:rerun-if-env-changed=MALVISION_SETUP_STAGE_DIR");

    let ui_gz = out_dir.join("ui_exe.gz");
    let wv2_gz = out_dir.join("wv2_dll.gz");
    let payload_out = out_dir.join("payload.zip");

    if let Ok(stage_raw) = env::var("MALVISION_SETUP_STAGE_DIR")
        && !stage_raw.trim().is_empty()
    {
        let stage = PathBuf::from(stage_raw.trim());
        let ui_src = stage.join("malvision-installer-ui.exe");
        let wv2_src = stage.join("WebView2Loader.dll");
        let payload_src = stage.join("payload.zip");

        for req in [&ui_src, &wv2_src, &payload_src] {
            let meta = match fs::metadata(req) {
                Ok(m) => m,
                Err(e) => panic!("Missing setup stage file '{}': {e}", req.display()),
            };
            if meta.len() == 0 {
                panic!("Setup stage file '{}' is empty", req.display());
            }
            println!("cargo:rerun-if-changed={}", req.display());
        }

        write_gzip_file(&ui_src, &ui_gz);
        write_gzip_file(&wv2_src, &wv2_gz);
        if let Err(e) = fs::copy(&payload_src, &payload_out) {
            panic!("Cannot copy payload.zip: {e}");
        }
        println!("cargo:rustc-cfg=malvision_real_payload");
        true
    } else {
        write_stub_gzip(&ui_gz, b"STUB_UI");
        write_stub_gzip(&wv2_gz, b"STUB_WV2");
        if let Err(e) = fs::write(&payload_out, b"STUB_PAYLOAD") {
            panic!("Cannot write stub payload.zip: {e}");
        }
        false
    }
}

fn compile_windows_resources(out_dir: &Path) {
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os != "windows" {
        return;
    }

    let manifest_dir = match env::var("CARGO_MANIFEST_DIR") {
        Ok(v) => PathBuf::from(v),
        Err(e) => panic!("Missing CARGO_MANIFEST_DIR: {e}"),
    };
    let icon_path = manifest_dir.join("../desktop/src-tauri/icons/icon.ico");
    println!("cargo:rerun-if-changed={}", icon_path.display());

    let manifest_xml = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <assemblyIdentity version="2.0.13.0" processorArchitecture="amd64" name="Malvirae.Malvision.Setup" type="win32"/>
  <description>Malvision 2.0 Setup</description>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="requireAdministrator" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">
    <application>
      <supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/>
    </application>
  </compatibility>
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/PM</dpiAware>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
    </windowsSettings>
  </application>
</assembly>
"#;
    let manifest_path = out_dir.join("setup.manifest");
    if let Err(e) = fs::write(&manifest_path, manifest_xml) {
        panic!("Cannot write setup.manifest: {e}");
    }

    let icon_escaped = icon_path.to_string_lossy().replace('\\', "\\\\");
    let manifest_escaped = manifest_path.to_string_lossy().replace('\\', "\\\\");

    let rc_content = format!(
        r#"1 ICON "{icon_escaped}"
1 24 "{manifest_escaped}"

1 VERSIONINFO
FILEVERSION 2,0,11,0
PRODUCTVERSION 2,0,11,0
FILEFLAGSMASK 0x3fL
FILEFLAGS 0x0L
FILEOS 0x40004L
FILETYPE 0x1L
FILESUBTYPE 0x0L
BEGIN
    BLOCK "StringFileInfo"
    BEGIN
        BLOCK "040C04B0"
        BEGIN
            VALUE "CompanyName", "Malvirae"
            VALUE "FileDescription", "Programme d'installation de Malvision 2.0"
            VALUE "FileVersion", "2.0.13.0"
            VALUE "InternalName", "Malvision-Setup"
            VALUE "LegalCopyright", "Copyright (c) 2026 Malvirae"
            VALUE "OriginalFilename", "Malvision-2.0.13-Setup.exe"
            VALUE "ProductName", "Malvision"
            VALUE "ProductVersion", "2.0.13"
        END
    END
    BLOCK "VarFileInfo"
    BEGIN
        VALUE "Translation", 0x040C, 1200
    END
END
"#
    );

    let rc_path = out_dir.join("setup.rc");
    let res_obj = out_dir.join("setup_res.o");
    if let Err(e) = fs::write(&rc_path, rc_content) {
        panic!("Cannot write setup.rc: {e}");
    }

    let status = Command::new("windres")
        .arg("-i")
        .arg(&rc_path)
        .arg("-O")
        .arg("coff")
        .arg("-o")
        .arg(&res_obj)
        .status();
    match status {
        Ok(s) if s.success() => {
            println!(
                "cargo:rustc-link-arg-bin=malvision-installer-bootstrap={}",
                res_obj.display()
            );
        }
        Ok(s) => panic!("windres failed with exit code {s}"),
        Err(e) => panic!("Failed to invoke windres: {e}"),
    }
}

fn main() {
    let out_dir = match env::var("OUT_DIR") {
        Ok(v) => PathBuf::from(v),
        Err(e) => panic!("Missing OUT_DIR: {e}"),
    };
    let has_real_payload = stage_payloads(&out_dir);
    if has_real_payload {
        compile_windows_resources(&out_dir);
    }
}
