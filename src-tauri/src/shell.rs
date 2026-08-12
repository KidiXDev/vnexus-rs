use crate::error::{AppError, AppResult};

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
