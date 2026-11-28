use tauri::AppHandle;

#[cfg(windows)]
pub fn set_background(app: &AppHandle, background: bool) {
    use tauri::Manager;
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
        ICoreWebView2_19,
    };
    use windows_core::Interface;

    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let level = if background {
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
    } else {
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
    };
    let scheduled = window.with_webview(move |webview| {
        let applied = unsafe {
            webview
                .controller()
                .CoreWebView2()
                .and_then(|core| core.cast::<ICoreWebView2_19>())
                .and_then(|core| core.SetMemoryUsageTargetLevel(level))
        };
        if let Err(error) = applied {
            log::debug!("WebView2 memory target could not be changed: {error}");
        }
    });
    if let Err(error) = scheduled {
        log::debug!("WebView2 memory target could not be scheduled: {error}");
    }
}

#[cfg(not(windows))]
pub fn set_background(_app: &AppHandle, _background: bool) {}
