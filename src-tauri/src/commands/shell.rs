use crate::error::{AppError, AppResult};
use std::path::Path;
use tauri::{AppHandle, Manager};

#[tauri::command]
pub fn open_logs_folder(app: AppHandle) -> AppResult<()> {
    let directory = app
        .path()
        .app_log_dir()
        .map_err(|_| AppError::new("io", "The log folder could not be found"))?;
    open_folder(&directory)
}

#[tauri::command]
pub fn open_screenshots_folder(app: AppHandle) -> AppResult<()> {
    open_folder(&crate::screenshot::folder(&app)?)
}

fn open_folder(directory: &Path) -> AppResult<()> {
    std::fs::create_dir_all(directory)?;
    tauri_plugin_opener::open_path(directory, None::<&str>).map_err(|error| {
        log::error!("failed to open {}: {error}", directory.display());
        AppError::new("io", "Windows could not open the folder")
    })
}

#[tauri::command]
pub fn open_external_url(url: String) -> AppResult<()> {
    let parsed = reqwest::Url::parse(&url)
        .map_err(|_| AppError::invalid("url", "Enter a valid HTTPS URL"))?;
    if parsed.scheme() != "https" || parsed.host_str().is_none() {
        return Err(AppError::invalid("url", "Only HTTPS links can be opened"));
    }

    tauri_plugin_opener::open_url(parsed.as_str(), None::<&str>).map_err(|error| {
        log::error!("failed to open external URL: {error}");
        AppError::new("io", "Windows could not open the link")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_non_https_links_before_opening() {
        let error = open_external_url("file:///C:/secret.txt".into()).unwrap_err();
        assert_eq!(error.code, "invalid_input");
    }
}
