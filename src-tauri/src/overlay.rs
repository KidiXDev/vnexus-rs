use crate::{commands::AppState, translator_models::OverlayConfig};
use tauri::{
    AppHandle, LogicalPosition, LogicalSize, Manager, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};

pub const LABEL: &str = "overlay";

pub fn show(app: &AppHandle, config: &OverlayConfig) {
    let window = match app.get_webview_window(LABEL) {
        Some(window) => window,
        None => match create(app, config) {
            Ok(window) => window,
            Err(error) => {
                log::error!("creating the overlay window failed: {error}");
                return;
            }
        },
    };
    apply_bounds(&window, config);
    let _ = window.set_always_on_top(config.always_on_top);
    let _ = window.set_ignore_cursor_events(config.click_through);
    platform::show_without_activating(&window);
    platform::start_tick(app.clone());
}

pub fn hide(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(LABEL) {
        let _ = window.hide();
    }
}

fn create(app: &AppHandle, config: &OverlayConfig) -> tauri::Result<WebviewWindow> {
    let mut builder = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("index.html".into()))
        .title("VNexus Overlay")
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .skip_taskbar(true)
        .always_on_top(true)
        .focused(false)
        .focusable(false)
        .visible(false)
        .inner_size(
            f64::from(config.bounds.width),
            f64::from(config.bounds.height),
        );
    if let (Some(x), Some(y)) = (config.bounds.x, config.bounds.y) {
        builder = builder.position(f64::from(x), f64::from(y));
    }
    builder.build()
}

fn apply_bounds(window: &WebviewWindow, config: &OverlayConfig) {
    let _ = window.set_size(LogicalSize::new(
        f64::from(config.bounds.width),
        f64::from(config.bounds.height),
    ));
    if let (Some(x), Some(y)) = (config.bounds.x, config.bounds.y) {
        let _ = window.set_position(LogicalPosition::new(f64::from(x), f64::from(y)));
    }
}

fn overlay_config(app: &AppHandle) -> OverlayConfig {
    app.state::<AppState>()
        .config
        .read()
        .expect("config poisoned")
        .translator
        .overlay
        .clone()
}

#[cfg(windows)]
mod platform {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;
    use windows::Win32::Foundation::{HWND, POINT, RECT};
    use windows::Win32::UI::WindowsAndMessaging::{
        GetCursorPos, GetWindowRect, HWND_TOPMOST, SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SWP_NOMOVE,
        SWP_NOSIZE, SetWindowPos, ShowWindow,
    };

    static TICKING: AtomicBool = AtomicBool::new(false);
    const TOOLBAR_STRIP: i32 = 44;

    fn hwnd_of(window: &WebviewWindow) -> Option<HWND> {
        window.hwnd().ok().map(|handle| HWND(handle.0 as _))
    }

    pub fn show_without_activating(window: &WebviewWindow) {
        if let Some(hwnd) = hwnd_of(window) {
            let _ = unsafe { ShowWindow(hwnd, SW_SHOWNOACTIVATE) };
        } else {
            let _ = window.show();
        }
    }

    pub fn start_tick(app: AppHandle) {
        if TICKING.swap(true, Ordering::AcqRel) {
            return;
        }
        std::thread::Builder::new()
            .name("vnexus-overlay".into())
            .spawn(move || {
                let mut last_game = RECT::default();
                loop {
                    std::thread::sleep(Duration::from_millis(100));
                    let Some(window) = app.get_webview_window(LABEL) else {
                        break;
                    };
                    if !window.is_visible().unwrap_or(false) {
                        continue;
                    }
                    let Some(overlay) = hwnd_of(&window) else {
                        continue;
                    };
                    let config = overlay_config(&app);
                    if config.always_on_top {
                        let _ = unsafe {
                            SetWindowPos(
                                overlay,
                                Some(HWND_TOPMOST),
                                0,
                                0,
                                0,
                                0,
                                SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE,
                            )
                        };
                    }
                    follow(&app, &window, overlay, &mut last_game, &config);
                    click_through(&window, overlay, &config);
                }
                TICKING.store(false, Ordering::Release);
            })
            .ok();
    }

    fn follow(
        app: &AppHandle,
        window: &WebviewWindow,
        overlay: HWND,
        last_game: &mut RECT,
        config: &OverlayConfig,
    ) {
        if !config.follow_window {
            *last_game = RECT::default();
            return;
        }
        let Some(game) = app.state::<AppState>().translator.game_hwnd() else {
            return;
        };
        let mut rect = RECT::default();
        if unsafe { GetWindowRect(HWND(game as _), &mut rect) }.is_err() {
            return;
        }
        let previous = *last_game;
        *last_game = rect;
        if previous == RECT::default() {
            return;
        }
        let same_size = (previous.right - previous.left) == (rect.right - rect.left)
            && (previous.bottom - previous.top) == (rect.bottom - rect.top);
        let dx = rect.left - previous.left;
        let dy = rect.top - previous.top;
        if !same_size || (dx == 0 && dy == 0) {
            return;
        }
        let mut overlay_rect = RECT::default();
        if unsafe { GetWindowRect(overlay, &mut overlay_rect) }.is_ok() {
            let _ = window.set_position(tauri::PhysicalPosition::new(
                overlay_rect.left + dx,
                overlay_rect.top + dy,
            ));
        }
    }

    fn click_through(window: &WebviewWindow, overlay: HWND, config: &OverlayConfig) {
        if !config.click_through {
            return;
        }
        let mut cursor = POINT::default();
        if unsafe { GetCursorPos(&mut cursor) }.is_err() {
            return;
        }
        let mut rect = RECT::default();
        if unsafe { GetWindowRect(overlay, &mut rect) }.is_err() {
            return;
        }
        let over_toolbar = cursor.x >= rect.left
            && cursor.x <= rect.right
            && cursor.y >= rect.top
            && cursor.y <= rect.top + TOOLBAR_STRIP;
        let _ = window.set_ignore_cursor_events(!over_toolbar);
    }
}

#[cfg(not(windows))]
mod platform {
    use super::*;

    pub fn show_without_activating(window: &WebviewWindow) {
        let _ = window.show();
    }

    pub fn start_tick(_app: AppHandle) {}
}
