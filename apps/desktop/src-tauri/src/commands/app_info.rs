use std::collections::BTreeMap;

use chrono::Utc;
use malvision_core::VaultKind;
use malvision_protocols::external::detect_external_apps;
use malvision_vault::{VaultManager, VaultStatus};
use serde::Serialize;
use tauri::{AppHandle, State};

use crate::state::{AppState, UiSettings};
use crate::updater::{UpdateCheckResultDto, check_for_updates, github_releases_page_url};
use crate::updater_install::download_and_install_update;

const CURRENT_RELEASE_NOTES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../RELEASE_NOTES_v2.0.10.md"
));

#[derive(Debug, Clone, Serialize)]
pub struct AppInfoDto {
    pub version: String,
    pub is_portable: bool,
    pub data_dir: String,
    pub vault_count: usize,
    pub connection_count: usize,
    pub rust_target: String,
    pub updater_configured: bool,
    pub releases_url: String,
    pub release_notes: String,
}

#[derive(Debug, Serialize)]
struct AnonVaultSummary {
    total: usize,
    unlocked: usize,
    locked: usize,
    shared: usize,
    personal: usize,
}

#[derive(Debug, Serialize)]
struct AnonMonitoringSummary {
    enabled: bool,
    interval_secs: u64,
    timeout_ms: u64,
    online_count: usize,
    offline_count: usize,
}

#[derive(Debug, Serialize)]
struct AnonExternalAppsSummary {
    anydesk_installed: bool,
    rustdesk_installed: bool,
}

#[derive(Debug, Serialize)]
struct AnonSecuritySummary {
    clipboard_clear_secs: u64,
    lock_on_windows_lock: bool,
    idle_lock_minutes: u32,
    lock_on_tray_minimize: bool,
    allow_rustdesk_cli_password: bool,
}

#[derive(Debug, Serialize)]
struct AnonDiagnosticsReport {
    app_version: &'static str,
    generated_at_utc: String,
    os: &'static str,
    arch: &'static str,
    is_portable: bool,
    vault_summary: AnonVaultSummary,
    connections_total: usize,
    connections_by_protocol: BTreeMap<String, usize>,
    folders_total: usize,
    tags_total: usize,
    snippets_total: usize,
    monitoring: AnonMonitoringSummary,
    external_apps_detected: AnonExternalAppsSummary,
    security_settings: AnonSecuritySummary,
}

fn build_anonymized_diagnostics(
    mgr: &VaultManager,
    settings: &UiSettings,
    is_portable: bool,
    online_count: usize,
    offline_count: usize,
) -> Result<String, String> {
    let vaults = mgr.registry().vaults();
    let unlocked = vaults
        .iter()
        .filter(|v| mgr.status(v.id) == Some(&VaultStatus::Unlocked))
        .count();
    let shared = vaults
        .iter()
        .filter(|v| v.kind == VaultKind::Shared)
        .count();
    let personal = vaults
        .iter()
        .filter(|v| v.kind == VaultKind::Personal)
        .count();

    let ws = mgr.merged_workspace().map_err(|e| e.to_string())?;
    let mut by_protocol: BTreeMap<String, usize> = BTreeMap::new();
    for conn in &ws.connections {
        *by_protocol
            .entry(conn.connection.protocol.display_name().to_lowercase())
            .or_insert(0) += 1;
    }

    let ext = detect_external_apps();
    let report = AnonDiagnosticsReport {
        app_version: env!("CARGO_PKG_VERSION"),
        generated_at_utc: Utc::now().to_rfc3339(),
        os: std::env::consts::OS,
        arch: std::env::consts::ARCH,
        is_portable,
        vault_summary: AnonVaultSummary {
            total: vaults.len(),
            unlocked,
            locked: vaults.len().saturating_sub(unlocked),
            shared,
            personal,
        },
        connections_total: ws.connections.len(),
        connections_by_protocol: by_protocol,
        folders_total: ws.folders.len(),
        tags_total: ws.tags.len(),
        snippets_total: ws.snippets.len(),
        monitoring: AnonMonitoringSummary {
            enabled: settings.enable_status_probes,
            interval_secs: settings.status_probe_interval_secs,
            timeout_ms: settings.status_probe_timeout_ms,
            online_count,
            offline_count,
        },
        external_apps_detected: AnonExternalAppsSummary {
            anydesk_installed: ext.anydesk_path.is_some(),
            rustdesk_installed: ext.rustdesk_path.is_some(),
        },
        security_settings: AnonSecuritySummary {
            clipboard_clear_secs: settings.clipboard_clear_secs,
            lock_on_windows_lock: settings.lock_on_windows_lock,
            idle_lock_minutes: settings.idle_lock_minutes,
            lock_on_tray_minimize: settings.lock_on_tray_minimize,
            allow_rustdesk_cli_password: settings.allow_rustdesk_cli_password,
        },
    };

    serde_json::to_string_pretty(&report).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn app_get_info(state: State<'_, AppState>) -> Result<AppInfoDto, String> {
    let mgr = state.lock_manager()?;
    let vault_count = mgr.registry().vaults().len();
    let connection_count = mgr
        .merged_workspace()
        .map(|ws| ws.connections.len())
        .unwrap_or(0);
    Ok(AppInfoDto {
        version: env!("CARGO_PKG_VERSION").to_string(),
        is_portable: state.is_portable,
        data_dir: state.data_dir.display().to_string(),
        vault_count,
        connection_count,
        rust_target: format!("{}-{}", std::env::consts::ARCH, std::env::consts::OS),
        updater_configured: true,
        releases_url: github_releases_page_url(),
        release_notes: CURRENT_RELEASE_NOTES.trim().to_string(),
    })
}

#[tauri::command]
pub fn app_open_data_dir(state: State<'_, AppState>) -> Result<(), String> {
    std::fs::create_dir_all(&state.data_dir)
        .map_err(|e| format!("Impossible d'accéder au dossier : {e}"))?;
    #[cfg(windows)]
    {
        std::process::Command::new("explorer.exe")
            .arg(&state.data_dir)
            .spawn()
            .map_err(|e| format!("Impossible d'ouvrir l'Explorateur : {e}"))?;
    }
    #[cfg(not(windows))]
    {
        std::process::Command::new("xdg-open")
            .arg(&state.data_dir)
            .spawn()
            .map_err(|e| format!("Impossible d'ouvrir le dossier : {e}"))?;
    }
    Ok(())
}

#[tauri::command]
pub async fn app_check_updates(state: State<'_, AppState>) -> Result<UpdateCheckResultDto, String> {
    check_for_updates(state.is_portable).await
}

#[tauri::command]
pub async fn app_download_and_install_update(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    download_and_install_update(app, &state).await
}

#[tauri::command]
pub fn app_open_external_url(url: String) -> Result<(), String> {
    let trimmed = url.trim();
    if !trimmed.starts_with("https://github.com/") {
        return Err(
            "URL externe refusée (seuls les liens GitHub HTTPS sont autorisés).".to_string(),
        );
    }
    #[cfg(windows)]
    {
        std::process::Command::new("explorer.exe")
            .arg(trimmed)
            .spawn()
            .map_err(|e| format!("Impossible d'ouvrir le navigateur : {e}"))?;
    }
    #[cfg(not(windows))]
    {
        std::process::Command::new("xdg-open")
            .arg(trimmed)
            .spawn()
            .map_err(|e| format!("Impossible d'ouvrir le navigateur : {e}"))?;
    }
    Ok(())
}

#[tauri::command]
pub fn app_export_diagnostics(state: State<'_, AppState>) -> Result<String, String> {
    let mgr = state.lock_manager()?;
    let settings = state.lock_settings()?.clone();
    let snapshot = state.lock_net()?.snapshot();
    let online_count = snapshot
        .iter()
        .filter(|r| r.state == malvision_net::ProbeState::Online)
        .count();
    let offline_count = snapshot
        .iter()
        .filter(|r| r.state == malvision_net::ProbeState::Offline)
        .count();

    build_anonymized_diagnostics(
        &mgr,
        &settings,
        state.is_portable,
        online_count,
        offline_count,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use malvision_core::{
        Connection, ConnectionId, FolderId, Protocol, ProtocolConfig, RdpConfig, Tag, TagId,
    };
    use malvision_crypto::{SecretString, WindowsDpapiSealer};
    use tempfile::tempdir;

    #[test]
    fn diagnostics_contains_zero_sensitive_data() {
        let dir = tempdir().expect("tempdir");
        let sealer = WindowsDpapiSealer;
        let mut mgr = VaultManager::initialize(dir.path(), &sealer).expect("init vault");
        let vault_id = mgr.personal_vault_id().expect("personal");
        let now = Utc::now();
        let tag_id = TagId::new();
        mgr.store_mut(vault_id)
            .expect("store")
            .upsert_tag(Tag {
                id: tag_id,
                vault_id,
                name: "Prod".to_string(),
                color: "#6366F1".to_string(),
            })
            .expect("tag");

        let conn = Connection {
            id: ConnectionId::new(),
            vault_id,
            folder_id: Option::<FolderId>::None,
            credential_id: None,
            name: "Prod-DC01-SensitiveName".to_string(),
            protocol: Protocol::Rdp,
            host: "10.42.99.123".to_string(),
            port: Some(3389),
            username: Some("admin_secret_user".to_string()),
            protocol_config: ProtocolConfig::Rdp(RdpConfig::default()),
            wol: None,
            tags: vec![tag_id],
            icon: None,
            color: None,
            notes_markdown: "Secret note 10.42.99.123".to_string(),
            is_priority: true,
            created_at: now,
            updated_at: now,
        };
        let secret = SecretString::new("SuperSecretPass!99".to_string());
        mgr.create_connection(vault_id, conn, Some(&secret))
            .expect("create connection");

        let report =
            build_anonymized_diagnostics(&mgr, &UiSettings::default(), true, 1, 0).expect("diag");

        assert!(report.contains(&format!(
            "\"app_version\": \"{}\"",
            env!("CARGO_PKG_VERSION")
        )));
        assert!(report.contains("\"is_portable\": true"));
        assert!(report.contains("\"rdp\": 1"));
        assert!(!report.contains("10.42.99.123"));
        assert!(!report.contains("admin_secret_user"));
        assert!(!report.contains("Prod-DC01-SensitiveName"));
        assert!(!report.contains("SuperSecretPass!99"));
        assert!(!report.contains(&dir.path().display().to_string()));
    }
}
