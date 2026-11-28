use tauri::WebviewWindow;

const RATIO: f64 = 16.0 / 9.0;
const MIN_WIDTH: u32 = 1067;
const MIN_HEIGHT: u32 = 600;

pub fn normalized_size(width: u32, height: u32) -> (u32, u32) {
    let width = width.max(MIN_WIDTH);
    let height = height.max(MIN_HEIGHT);
    let by_width = (
        width,
        ((f64::from(width) / RATIO).round() as u32).max(MIN_HEIGHT),
    );
    let by_width = (
        ((f64::from(by_width.1) * RATIO).round() as u32).max(width),
        by_width.1,
    );
    let by_height = (
        ((f64::from(height) * RATIO).round() as u32).max(MIN_WIDTH),
        height,
    );
    let distance =
        |size: (u32, u32)| u64::from(size.0.abs_diff(width)) + u64::from(size.1.abs_diff(height));
    if distance(by_width) <= distance(by_height) {
        by_width
    } else {
        by_height
    }
}

#[cfg(windows)]
pub fn install(window: Option<&WebviewWindow>) -> Result<(), Box<dyn std::error::Error>> {
    use std::sync::OnceLock;
    use windows::Win32::{
        Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM},
        UI::WindowsAndMessaging::{
            CallWindowProcW, DefWindowProcW, GWLP_WNDPROC, SetWindowLongPtrW, WM_SIZING,
            WMSZ_BOTTOM, WMSZ_BOTTOMLEFT, WMSZ_BOTTOMRIGHT, WMSZ_LEFT, WMSZ_RIGHT, WMSZ_TOP,
            WMSZ_TOPLEFT, WMSZ_TOPRIGHT, WNDPROC,
        },
    };

    static ORIGINAL: OnceLock<isize> = OnceLock::new();

    unsafe extern "system" fn window_proc(
        hwnd: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if message == WM_SIZING && lparam.0 != 0 {
            let rectangle = unsafe { &mut *(lparam.0 as *mut RECT) };
            constrain(rectangle, wparam.0 as u32);
            return LRESULT(1);
        }
        let Some(previous) = ORIGINAL.get().copied() else {
            return unsafe { DefWindowProcW(hwnd, message, wparam, lparam) };
        };
        let previous: WNDPROC = Some(unsafe {
            std::mem::transmute::<
                isize,
                unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT,
            >(previous)
        });
        unsafe { CallWindowProcW(previous, hwnd, message, wparam, lparam) }
    }

    fn constrain(rectangle: &mut RECT, edge: u32) {
        let width = (rectangle.right - rectangle.left).max(1);
        let height = (rectangle.bottom - rectangle.top).max(1);
        let width_from_height = (f64::from(height) * RATIO).round() as i32;
        let height_from_width = (f64::from(width) / RATIO).round() as i32;
        let use_width = (width - width_from_height).abs() <= (height - height_from_width).abs();

        let horizontal = matches!(edge, WMSZ_LEFT | WMSZ_RIGHT);
        let vertical = matches!(edge, WMSZ_TOP | WMSZ_BOTTOM);
        if vertical || (!horizontal && use_width) {
            match edge {
                WMSZ_LEFT | WMSZ_TOPLEFT | WMSZ_BOTTOMLEFT => {
                    rectangle.left = rectangle.right - width_from_height;
                }
                WMSZ_RIGHT | WMSZ_TOPRIGHT | WMSZ_BOTTOMRIGHT => {
                    rectangle.right = rectangle.left + width_from_height;
                }
                _ => {
                    let center = rectangle.left + width / 2;
                    rectangle.left = center - width_from_height / 2;
                    rectangle.right = rectangle.left + width_from_height;
                }
            }
        } else {
            match edge {
                WMSZ_TOP | WMSZ_TOPLEFT | WMSZ_TOPRIGHT => {
                    rectangle.top = rectangle.bottom - height_from_width;
                }
                WMSZ_BOTTOM | WMSZ_BOTTOMLEFT | WMSZ_BOTTOMRIGHT => {
                    rectangle.bottom = rectangle.top + height_from_width;
                }
                _ => {
                    let center = rectangle.top + height / 2;
                    rectangle.top = center - height_from_width / 2;
                    rectangle.bottom = rectangle.top + height_from_width;
                }
            }
        }
    }

    let Some(window) = window else {
        return Err("main window is missing".into());
    };
    if ORIGINAL.get().is_some() {
        return Ok(());
    }
    let raw = window.hwnd()?.0;
    let hwnd = HWND(raw as _);
    let previous = unsafe {
        SetWindowLongPtrW(
            hwnd,
            GWLP_WNDPROC,
            window_proc as *const () as usize as isize,
        )
    };
    if previous == 0 {
        return Err("could not install the 16:9 window constraint".into());
    }
    let _ = ORIGINAL.set(previous);
    Ok(())
}

#[cfg(not(windows))]
pub fn install(_window: Option<&WebviewWindow>) -> Result<(), Box<dyn std::error::Error>> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restored_sizes_are_sixteen_by_nine_and_respect_minimums() {
        assert_eq!(normalized_size(1280, 720), (1280, 720));
        assert_eq!(normalized_size(800, 600), (1067, 600));
        let size = normalized_size(1600, 1000);
        assert!((f64::from(size.0) / f64::from(size.1) - RATIO).abs() < 0.002);
    }
}
