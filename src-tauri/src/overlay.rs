use crate::{
    commands::AppState,
    translator_models::{GrowDirection, OverlayBounds, OverlayConfig, ToolbarPosition},
};
use tauri::{
    AppHandle, LogicalPosition, LogicalSize, Manager, Monitor, PhysicalPosition, WebviewUrl,
    WebviewWindow, WebviewWindowBuilder, WindowEvent,
};

pub const LABEL: &str = "overlay";
const MIN_HEIGHT: f64 = 80.0;
const TOOLBAR_HEIGHT: f64 = 36.0;
const DEFAULT_VERTICAL_ANCHOR: f64 = 0.78;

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
    apply_bounds(app, &window, config);
    platform::show_without_activating(&window);
    platform::start_tick(app.clone());
}

pub fn close(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(LABEL) {
        let _ = window.destroy();
        crate::persist_config(app.clone());
    }
}

pub fn toggle(app: &AppHandle, can_show: bool) {
    let Some(window) = app.get_webview_window(LABEL) else {
        return;
    };
    if window.is_visible().unwrap_or(false) {
        platform::hide(&window);
    } else if can_show {
        platform::show_without_activating(&window);
    }
}

pub fn fit_height(app: &AppHandle, height: f64) {
    let Some(window) = app.get_webview_window(LABEL) else {
        return;
    };
    let scale = window.scale_factor().unwrap_or(1.0);
    let max = window
        .current_monitor()
        .ok()
        .flatten()
        .map(|monitor| f64::from(monitor.size().height) * 0.6)
        .unwrap_or(f64::MAX);
    let target = (height * scale).clamp(MIN_HEIGHT * scale, max.max(MIN_HEIGHT * scale));
    let anchor_bottom = overlay_config(app).grow_direction == GrowDirection::Up;
    platform::animate_height(&window, target.round() as i32, anchor_bottom);
}

fn create(app: &AppHandle, config: &OverlayConfig) -> tauri::Result<WebviewWindow> {
    let window = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("index.html".into()))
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
        )
        .build()?;
    let observed = window.clone();
    window.on_window_event(move |event| {
        if matches!(event, WindowEvent::Moved(_) | WindowEvent::Resized(_)) {
            capture_bounds(&observed);
        }
    });
    Ok(window)
}

fn apply_bounds(app: &AppHandle, window: &WebviewWindow, config: &OverlayConfig) {
    let bounds = &config.bounds;
    let _ = window.set_size(LogicalSize::new(
        f64::from(bounds.width),
        f64::from(bounds.height),
    ));
    let saved = bounds
        .x
        .zip(bounds.y)
        .filter(|&(x, y)| toolbar_on_screen(window, config, x, y));
    match saved {
        Some((x, y)) => {
            let _ = window.set_position(LogicalPosition::new(f64::from(x), f64::from(y)));
        }
        None => place_default(app, window),
    }
}

fn toolbar_on_screen(window: &WebviewWindow, config: &OverlayConfig, x: i32, y: i32) -> bool {
    let Ok(scale) = window.scale_factor() else {
        return false;
    };
    let bounds = &config.bounds;
    let strip_y = match config.toolbar_position {
        ToolbarPosition::Top => f64::from(y) + TOOLBAR_HEIGHT / 2.0,
        ToolbarPosition::Bottom => f64::from(y) + f64::from(bounds.height) - TOOLBAR_HEIGHT / 2.0,
    };
    let point = LogicalPosition::new(f64::from(x) + f64::from(bounds.width) / 2.0, strip_y)
        .to_physical::<i32>(scale);
    window
        .available_monitors()
        .is_ok_and(|monitors| monitors.iter().any(|monitor| contains(monitor, point)))
}

fn contains(monitor: &Monitor, point: PhysicalPosition<i32>) -> bool {
    let origin = monitor.position();
    let size = monitor.size();
    let right = i64::from(origin.x) + i64::from(size.width);
    let bottom = i64::from(origin.y) + i64::from(size.height);
    point.x >= origin.x
        && i64::from(point.x) < right
        && point.y >= origin.y
        && i64::from(point.y) < bottom
}

fn place_default(app: &AppHandle, window: &WebviewWindow) {
    let game_monitor = app
        .state::<AppState>()
        .translator
        .game_hwnd()
        .and_then(platform::window_center)
        .and_then(|(x, y)| window.monitor_from_point(x, y).ok().flatten());
    let Some(monitor) = game_monitor.or_else(|| window.primary_monitor().ok().flatten()) else {
        return;
    };
    let Ok(size) = window.outer_size() else {
        return;
    };
    let origin = monitor.position();
    let area = monitor.size();
    let x = origin.x + (area.width as i32 - size.width as i32) / 2;
    let y = origin.y + (f64::from(area.height) * DEFAULT_VERTICAL_ANCHOR) as i32
        - size.height as i32 / 2;
    let _ = window.set_position(PhysicalPosition::new(x, y));
}

fn capture_bounds(window: &WebviewWindow) {
    let (Ok(scale), Ok(position), Ok(size)) = (
        window.scale_factor(),
        window.outer_position(),
        window.inner_size(),
    ) else {
        return;
    };
    if size.width == 0 || size.height == 0 {
        return;
    }
    let position = position.to_logical::<i32>(scale);
    let size = size.to_logical::<u32>(scale);
    window
        .app_handle()
        .state::<AppState>()
        .config
        .write()
        .expect("config poisoned")
        .translator
        .overlay
        .bounds = OverlayBounds {
        x: Some(position.x),
        y: Some(position.y),
        width: size.width,
        height: size.height,
    };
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

// Win32 window control
#[cfg(windows)]
mod platform {
    use super::*;
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
    use std::time::Duration;
    use windows::Win32::Foundation::{HWND, POINT, RECT};
    use windows::Win32::UI::WindowsAndMessaging::{
        GWL_EXSTYLE, GetCursorPos, GetWindowLongW, GetWindowRect, HWND_NOTOPMOST, HWND_TOPMOST,
        SW_HIDE, SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
        SetWindowLongW, SetWindowPos, ShowWindow, WS_EX_LAYERED, WS_EX_TRANSPARENT,
    };

    static TICKING: AtomicBool = AtomicBool::new(false);
    static ANIMATION: AtomicU64 = AtomicU64::new(0);
    const ANIMATION_STEPS: i32 = 14;
    const ANIMATION_FRAME: Duration = Duration::from_millis(12);

    fn hwnd_of(window: &WebviewWindow) -> Option<HWND> {
        window.hwnd().ok().map(|handle| HWND(handle.0 as _))
    }

    pub fn show_without_activating(window: &WebviewWindow) {
        if let Some(hwnd) = hwnd_of(window) {
            let _ = unsafe { ShowWindow(hwnd, SW_SHOWNOACTIVATE) };
        }
    }

    pub fn hide(window: &WebviewWindow) {
        if let Some(hwnd) = hwnd_of(window) {
            let _ = unsafe { ShowWindow(hwnd, SW_HIDE) };
        }
    }

    pub fn window_center(hwnd: isize) -> Option<(f64, f64)> {
        let mut rect = RECT::default();
        unsafe { GetWindowRect(HWND(hwnd as _), &mut rect) }.ok()?;
        Some((
            f64::from(rect.left + rect.right) / 2.0,
            f64::from(rect.top + rect.bottom) / 2.0,
        ))
    }

    pub fn animate_height(window: &WebviewWindow, target: i32, anchor_bottom: bool) {
        let Some(hwnd) = hwnd_of(window) else {
            return;
        };
        let mut rect = RECT::default();
        if unsafe { GetWindowRect(hwnd, &mut rect) }.is_err() {
            return;
        }
        let start = rect.bottom - rect.top;
        if start == target {
            return;
        }
        let width = rect.right - rect.left;
        let (left, bottom) = (rect.left, rect.bottom);
        let flags = if anchor_bottom {
            SWP_NOZORDER | SWP_NOACTIVATE
        } else {
            SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE
        };
        let generation = ANIMATION.fetch_add(1, Ordering::AcqRel) + 1;
        let raw = hwnd.0 as isize;
        std::thread::spawn(move || {
            let hwnd = HWND(raw as _);
            for step in 1..=ANIMATION_STEPS {
                if ANIMATION.load(Ordering::Acquire) != generation {
                    return;
                }
                let progress = f64::from(step) / f64::from(ANIMATION_STEPS);
                let eased = 1.0 - (1.0 - progress).powi(3);
                let height = start + (f64::from(target - start) * eased).round() as i32;
                let _ = unsafe {
                    SetWindowPos(hwnd, None, left, bottom - height, width, height, flags)
                };
                std::thread::sleep(ANIMATION_FRAME);
            }
        });
    }

    pub fn start_tick(app: AppHandle) {
        if TICKING.swap(true, Ordering::AcqRel) {
            return;
        }
        std::thread::Builder::new()
            .name("vnexus-overlay".into())
            .spawn(move || {
                let mut last_game = RECT::default();
                let mut last_topmost = None;
                loop {
                    std::thread::sleep(Duration::from_millis(100));
                    let Some(window) = app.get_webview_window(LABEL) else {
                        TICKING.store(false, Ordering::Release);
                        if app.get_webview_window(LABEL).is_some()
                            && !TICKING.swap(true, Ordering::AcqRel)
                        {
                            last_game = RECT::default();
                            last_topmost = None;
                            continue;
                        }
                        break;
                    };
                    if !window.is_visible().unwrap_or(false) {
                        continue;
                    }
                    let Some(overlay) = hwnd_of(&window) else {
                        continue;
                    };
                    let config = overlay_config(&app);
                    keep_on_top(overlay, config.always_on_top, &mut last_topmost);
                    follow(&app, &window, overlay, &mut last_game, &config);
                    click_through(&window, overlay, &config);
                }
            })
            .ok();
    }

    fn keep_on_top(overlay: HWND, always_on_top: bool, last: &mut Option<bool>) {
        if !always_on_top && *last == Some(false) {
            return;
        }
        *last = Some(always_on_top);
        let after = if always_on_top {
            HWND_TOPMOST
        } else {
            HWND_NOTOPMOST
        };
        let _ = unsafe {
            SetWindowPos(
                overlay,
                Some(after),
                0,
                0,
                0,
                0,
                SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE,
            )
        };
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
        let pass_through =
            config.click_through && !cursor_over_toolbar(window, overlay, config.toolbar_position);
        set_pass_through(overlay, pass_through);
    }

    fn cursor_over_toolbar(
        window: &WebviewWindow,
        overlay: HWND,
        position: ToolbarPosition,
    ) -> bool {
        let mut cursor = POINT::default();
        let mut rect = RECT::default();
        if unsafe { GetCursorPos(&mut cursor) }.is_err()
            || unsafe { GetWindowRect(overlay, &mut rect) }.is_err()
        {
            return false;
        }
        let strip = (TOOLBAR_HEIGHT * window.scale_factor().unwrap_or(1.0)).round() as i32;
        let (top, bottom) = match position {
            ToolbarPosition::Top => (rect.top, rect.top + strip),
            ToolbarPosition::Bottom => (rect.bottom - strip, rect.bottom),
        };
        cursor.x >= rect.left && cursor.x <= rect.right && cursor.y >= top && cursor.y <= bottom
    }

    fn set_pass_through(overlay: HWND, enabled: bool) {
        let style = unsafe { GetWindowLongW(overlay, GWL_EXSTYLE) };
        let transparent = WS_EX_TRANSPARENT.0 as i32;
        let next = if enabled {
            style | transparent | WS_EX_LAYERED.0 as i32
        } else {
            style & !transparent
        };
        if next != style {
            unsafe { SetWindowLongW(overlay, GWL_EXSTYLE, next) };
        }
    }
}

#[cfg(not(windows))]
mod platform {
    use super::*;

    pub fn show_without_activating(window: &WebviewWindow) {
        let _ = window.show();
    }

    pub fn hide(window: &WebviewWindow) {
        let _ = window.hide();
    }

    pub fn window_center(_hwnd: isize) -> Option<(f64, f64)> {
        None
    }

    pub fn animate_height(window: &WebviewWindow, target: i32, _anchor_bottom: bool) {
        if let Ok(size) = window.outer_size() {
            let _ = window.set_size(tauri::PhysicalSize::new(size.width, target.max(0) as u32));
        }
    }

    pub fn start_tick(_app: AppHandle) {}
}
