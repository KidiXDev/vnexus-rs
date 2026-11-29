use crate::{
    error::{AppError, AppResult},
    models::TransferProgress,
};
use reqwest::{StatusCode, header::ACCEPT};
use serde::{Deserialize, Serialize};
#[cfg(windows)]
use std::time::Duration;
use tauri::{AppHandle, ipc::Channel};
#[cfg(windows)]
use tauri::{Manager, WebviewWindow};
#[cfg(windows)]
use tauri_plugin_updater::{Update, UpdaterExt};

const LATEST_RELEASE_URL: &str = "https://api.github.com/repos/KidiXDev/vnexus-rs/releases/latest";

#[derive(Deserialize)]
struct Release {
    tag_name: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppUpdate {
    version: String,
    can_install: bool,
}

#[tauri::command]
pub async fn check_for_update(app: AppHandle) -> AppResult<Option<AppUpdate>> {
    #[cfg(windows)]
    if app.config().plugins.0.contains_key("updater") {
        match signed_update(&app).await {
            Ok(update) => {
                return Ok(update.map(|update| AppUpdate {
                    version: update.version,
                    can_install: true,
                }));
            }
            // Releases published before signing was enabled only have a manual installer.
            Err(tauri_plugin_updater::Error::ReleaseNotFound) => {}
            Err(error) => return Err(update_error("Could not check for updates", error)),
        }
    }
    #[cfg(not(windows))]
    let _ = app;

    let client = crate::metadata_client()
        .map_err(|_| AppError::new("network", "The update client could not start"))?;
    let response = client
        .get(LATEST_RELEASE_URL)
        .header(ACCEPT, "application/vnd.github+json")
        .send()
        .await
        .map_err(|error| {
            log::warn!("update check failed: {error}");
            AppError::new("offline", "GitHub could not be reached")
        })?;
    if response.status() == StatusCode::NOT_FOUND {
        return Err(AppError::new(
            "not_found",
            "No published releases were found",
        ));
    }
    if !response.status().is_success() {
        return Err(AppError::new(
            "network",
            format!("GitHub returned {}", response.status()),
        ));
    }
    let release: Release = response
        .json()
        .await
        .map_err(|_| AppError::new("network", "GitHub returned an unreadable release"))?;
    let latest = release.tag_name.trim_start_matches('v');
    Ok(is_newer(latest, current_version()).then(|| AppUpdate {
        version: latest.to_string(),
        can_install: false,
    }))
}

#[tauri::command]
pub async fn install_update(
    window: tauri::WebviewWindow,
    version: String,
    progress: Channel<TransferProgress>,
) -> AppResult<()> {
    #[cfg(windows)]
    if window.label() == "main" && window.config().plugins.0.contains_key("updater") {
        return install_windows_update(window, version, progress).await;
    }
    #[cfg(not(windows))]
    let _ = (window, version, progress);

    Err(AppError::new(
        "update_unavailable",
        "In-app updates are unavailable in this window or build",
    ))
}

#[cfg(windows)]
async fn install_windows_update(
    window: WebviewWindow,
    version: String,
    progress: Channel<TransferProgress>,
) -> AppResult<()> {
    static INSTALL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    let _install = INSTALL
        .try_lock()
        .map_err(|_| AppError::new("update_busy", "An update is already in progress"))?;
    let app = window.app_handle();
    ensure_games_closed(app)?;
    let mut update = signed_update(app)
        .await
        .map_err(|error| update_error("Could not check for updates", error))?
        .filter(|update| update.version == version)
        .ok_or_else(|| {
            AppError::new(
                "update_changed",
                "Check for updates again to install the latest release",
            )
        })?;
    update.timeout = Some(Duration::from_secs(600));
    let report = |phase: &str, completed: u64, total: u64| {
        let _ = progress.send(TransferProgress {
            phase: phase.to_string(),
            completed,
            total,
        });
    };
    let mut downloaded = 0;
    let installer = update
        .download(
            |chunk, total| {
                downloaded += chunk as u64;
                report("download", downloaded, total.unwrap_or(0));
            },
            || {},
        )
        .await
        .map_err(|error| update_error("Could not download or verify the update", error))?;
    ensure_games_closed(app)?;
    report("install", 0, 0);
    update
        .install(installer)
        .map_err(|error| update_error("Could not install the update", error))
}

#[cfg(windows)]
async fn signed_update(app: &AppHandle) -> tauri_plugin_updater::Result<Option<Update>> {
    app.updater_builder()
        .timeout(Duration::from_secs(15))
        .build()?
        .check()
        .await
}

#[cfg(windows)]
fn ensure_games_closed(app: &AppHandle) -> AppResult<()> {
    if !app
        .state::<crate::app::AppState>()
        .sessions
        .list()
        .is_empty()
    {
        return Err(AppError::new(
            "games_running",
            "Close your running games before installing the update",
        ));
    }
    Ok(())
}

#[cfg(windows)]
fn update_error(message: &str, error: tauri_plugin_updater::Error) -> AppError {
    log::warn!("{message}: {error}");
    AppError::new("update", message)
}

fn current_version() -> &'static str {
    if crate::APP_VERSION == "dev" {
        env!("CARGO_PKG_VERSION")
    } else {
        crate::APP_VERSION
    }
}

fn is_newer(candidate: &str, current: &str) -> bool {
    match (precedence(candidate), precedence(current)) {
        (Some(candidate), Some(current)) => candidate > current,
        _ => false,
    }
}

fn precedence(version: &str) -> Option<([u64; 3], bool)> {
    let (core, prerelease) = version
        .split_once('-')
        .map_or((version, None), |(core, tag)| (core, Some(tag)));
    let mut parts = core.split('.').map(|part| part.parse().ok());
    let parsed = [parts.next()??, parts.next()??, parts.next()??];
    parts
        .next()
        .is_none()
        .then_some((parsed, prerelease.is_none()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_release_versions() {
        assert!(is_newer("0.2.0", "0.1.9"));
        assert!(is_newer("1.0.0", "1.0.0-beta.1"));
        assert!(!is_newer("1.0.0", "1.0.0"));
        assert!(!is_newer("1.0.0-beta.1", "1.0.0"));
        assert!(!is_newer("0.9.10", "0.10.0"));
        assert!(!is_newer("nightly", "0.1.0"));
    }
}
