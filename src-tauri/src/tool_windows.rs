use crate::error::{AppError, AppResult};
use tauri::{
    AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, window::Color,
};

pub struct ToolWindow {
    pub label: &'static str,
    title: &'static str,
    size: (f64, f64),
    min_size: (f64, f64),
}

pub const SETTINGS: ToolWindow = ToolWindow {
    label: "translator-settings",
    title: "VNexus Translator Settings",
    size: (1120.0, 780.0),
    min_size: (860.0, 560.0),
};

pub const PANELS: [ToolWindow; 3] = [
    ToolWindow {
        label: "translator-threads",
        title: "Text Threads",
        size: (620.0, 560.0),
        min_size: (420.0, 320.0),
    },
    ToolWindow {
        label: "translator-process",
        title: "Game Process",
        size: (480.0, 460.0),
        min_size: (380.0, 300.0),
    },
    ToolWindow {
        label: "translator-history",
        title: "Translation History",
        size: (620.0, 640.0),
        min_size: (420.0, 320.0),
    },
];

const BACKGROUND: Color = Color(0, 3, 9, 255);

pub fn panel(name: &str) -> Option<&'static ToolWindow> {
    let label = format!("translator-{name}");
    PANELS.iter().find(|panel| panel.label == label)
}

pub fn show(app: &AppHandle, spec: &ToolWindow, view: serde_json::Value) -> AppResult<()> {
    if let Some(window) = app.get_webview_window(spec.label) {
        let _ = window.emit_to(spec.label, "window-view", &view);
        let _ = window.unminimize();
        let _ = window.set_focus();
        return Ok(());
    }
    let window = WebviewWindowBuilder::new(app, spec.label, WebviewUrl::App("index.html".into()))
        .title(spec.title)
        .decorations(false)
        .shadow(false)
        .background_color(BACKGROUND)
        .initialization_script(format!("window.__VNX_VIEW__ = {view};"))
        .inner_size(spec.size.0, spec.size.1)
        .min_inner_size(spec.min_size.0, spec.min_size.1)
        .build()
        .map_err(|error| AppError::new("io", format!("{} could not open: {error}", spec.title)))?;
    platform::round_corners(&window);
    let _ = window.set_focus();
    Ok(())
}

pub fn close_panels(app: &AppHandle) {
    for panel in &PANELS {
        if let Some(window) = app.get_webview_window(panel.label) {
            let _ = window.destroy();
        }
    }
}

// Win32 window control
#[cfg(windows)]
mod platform {
    use super::WebviewWindow;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Dwm::{
        DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute,
    };

    pub fn round_corners(window: &WebviewWindow) {
        let Ok(handle) = window.hwnd() else {
            return;
        };
        let preference = DWMWCP_ROUND;
        let _ = unsafe {
            DwmSetWindowAttribute(
                HWND(handle.0 as _),
                DWMWA_WINDOW_CORNER_PREFERENCE,
                (&raw const preference).cast(),
                size_of_val(&preference) as u32,
            )
        };
    }
}

#[cfg(not(windows))]
mod platform {
    pub fn round_corners(_window: &super::WebviewWindow) {}
}
