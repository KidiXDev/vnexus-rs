use crate::error::{AppError, AppResult};
use reqwest::{StatusCode, header::ACCEPT};
use serde::Deserialize;
use std::time::Duration;

const LATEST_RELEASE_URL: &str = "https://api.github.com/repos/KidiXDev/vnexus-rs/releases/latest";

#[derive(Deserialize)]
struct Release {
    tag_name: String,
}

#[tauri::command]
pub async fn check_for_update() -> AppResult<Option<String>> {
    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(15))
        .user_agent(crate::user_agent())
        .build()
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
    Ok(is_newer(latest, current_version()).then(|| latest.to_string()))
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
