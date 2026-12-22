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

#[tauri::command]
pub fn copy_text(window: tauri::WebviewWindow, text: String) -> AppResult<()> {
    clipboard::write(&window, &text).ok_or_else(|| {
        log::warn!("the clipboard could not be written");
        AppError::new("clipboard", "The text could not be copied")
    })
}

#[cfg(windows)]
mod clipboard {
    use std::time::Duration;
    use tauri::WebviewWindow;
    use windows::Win32::{
        Foundation::{GlobalFree, HANDLE, HGLOBAL, HWND},
        System::{
            DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData},
            Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock},
        },
    };

    const CF_UNICODETEXT: u32 = 13;
    const OPEN_ATTEMPTS: usize = 10;
    const OPEN_RETRY: Duration = Duration::from_millis(10);

    struct OpenedClipboard;

    impl Drop for OpenedClipboard {
        fn drop(&mut self) {
            let _ = unsafe { CloseClipboard() };
        }
    }

    pub fn write(window: &WebviewWindow, text: &str) -> Option<()> {
        let owner = HWND(window.hwnd().ok()?.0 as _);
        let _opened = open(owner)?;
        unsafe { EmptyClipboard() }.ok()?;
        let memory = global_text(text)?;
        if unsafe { SetClipboardData(CF_UNICODETEXT, Some(HANDLE(memory.0))) }.is_err() {
            let _ = unsafe { GlobalFree(Some(memory)) };
            return None;
        }
        Some(())
    }

    fn open(owner: HWND) -> Option<OpenedClipboard> {
        (0..OPEN_ATTEMPTS).find_map(|attempt| {
            if attempt > 0 {
                std::thread::sleep(OPEN_RETRY);
            }
            unsafe { OpenClipboard(Some(owner)) }
                .ok()
                .map(|()| OpenedClipboard)
        })
    }

    fn global_text(text: &str) -> Option<HGLOBAL> {
        let wide: Vec<u16> = text.encode_utf16().chain([0]).collect();
        unsafe {
            let memory = GlobalAlloc(GMEM_MOVEABLE, size_of_val(wide.as_slice())).ok()?;
            let target = GlobalLock(memory).cast::<u16>();
            if target.is_null() {
                let _ = GlobalFree(Some(memory));
                return None;
            }
            target.copy_from_nonoverlapping(wide.as_ptr(), wide.len());
            let _ = GlobalUnlock(memory);
            Some(memory)
        }
    }
}

#[cfg(not(windows))]
mod clipboard {
    pub fn write(_window: &tauri::WebviewWindow, _text: &str) -> Option<()> {
        None
    }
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
