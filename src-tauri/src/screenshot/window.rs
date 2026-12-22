use super::{frame::Frame, gpu::Gpu};
use crate::error::{AppError, AppResult};
use std::time::{Duration, Instant};
use windows::{
    Graphics::{
        Capture::{
            Direct3D11CaptureFrame, Direct3D11CaptureFramePool, GraphicsCaptureItem,
            GraphicsCaptureSession,
        },
        DirectX::{Direct3D11::IDirect3DDevice, DirectXPixelFormat},
    },
    Win32::{
        Foundation::{HWND, POINT, RECT},
        Graphics::{
            Direct3D11::{D3D11_BOX, D3D11_TEXTURE2D_DESC, ID3D11Texture2D},
            Dwm::{DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute},
            Dxgi::IDXGIDevice,
            Gdi::{ClientToScreen, RDW_ALLCHILDREN, RDW_INVALIDATE, RedrawWindow},
        },
        System::WinRT::{
            Direct3D11::{CreateDirect3D11DeviceFromDXGIDevice, IDirect3DDxgiInterfaceAccess},
            Graphics::Capture::IGraphicsCaptureItemInterop,
        },
        UI::WindowsAndMessaging::GetClientRect,
    },
    core::{Interface, Result},
};

const FRAME_TIMEOUT: Duration = Duration::from_secs(1);
const POLL_INTERVAL: Duration = Duration::from_millis(10);
const REPAINT_DELAY: Duration = Duration::from_millis(500);
const REPAINT_INTERVAL: Duration = Duration::from_millis(100);
const BUFFERS: i32 = 2;

pub fn capture(window: HWND) -> AppResult<Frame> {
    let unavailable = |error: windows::core::Error| {
        log::warn!("window capture failed: {error}");
        AppError::new("capture", "The game window could not be captured")
    };
    let capture = WindowCapture::start(window).map_err(unavailable)?;
    let started = Instant::now();
    let mut repaint = RepaintRequests::new(window, REPAINT_DELAY);
    while started.elapsed() < FRAME_TIMEOUT {
        if let Some(frame) = capture.next_frame().map_err(unavailable)?
            && !frame.is_black()
        {
            return Ok(frame);
        }
        repaint.send_when_due();
        std::thread::sleep(POLL_INTERVAL);
    }
    Err(AppError::new("capture", "The game only gave black frames"))
}

pub struct RepaintRequests {
    window: HWND,
    next: Instant,
}

impl RepaintRequests {
    pub fn new(window: HWND, delay: Duration) -> Self {
        Self {
            window,
            next: Instant::now() + delay,
        }
    }

    pub fn send_when_due(&mut self) {
        if Instant::now() < self.next {
            return;
        }
        self.next += REPAINT_INTERVAL;
        let flags = RDW_INVALIDATE | RDW_ALLCHILDREN;
        let _ = unsafe { RedrawWindow(Some(self.window), None, None, flags) };
    }
}

struct WindowCapture {
    window: HWND,
    gpu: Gpu,
    pool: Direct3D11CaptureFramePool,
    session: GraphicsCaptureSession,
}

impl WindowCapture {
    fn start(window: HWND) -> Result<Self> {
        let gpu = Gpu::new(None)?;
        let dxgi: IDXGIDevice = gpu.device.cast()?;
        let capture_device: IDirect3DDevice =
            unsafe { CreateDirect3D11DeviceFromDXGIDevice(&dxgi)? }.cast()?;
        let interop = windows::core::factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()?;
        let item: GraphicsCaptureItem = unsafe { interop.CreateForWindow(window)? };
        let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(
            &capture_device,
            DirectXPixelFormat::B8G8R8A8UIntNormalized,
            BUFFERS,
            item.Size()?,
        )?;
        let session = pool.CreateCaptureSession(&item)?;
        let _ = session.SetIsCursorCaptureEnabled(false);
        let _ = session.SetIsBorderRequired(false);
        let capture = Self {
            window,
            gpu,
            pool,
            session,
        };
        capture.session.StartCapture()?;
        Ok(capture)
    }

    fn next_frame(&self) -> Result<Option<Frame>> {
        let Ok(captured) = self.pool.TryGetNextFrame() else {
            return Ok(None);
        };
        let frame = self.read(&captured);
        let _ = captured.Close();
        frame
    }

    fn read(&self, captured: &Direct3D11CaptureFrame) -> Result<Option<Frame>> {
        let size = captured.ContentSize()?;
        let access: IDirect3DDxgiInterfaceAccess = captured.Surface()?.cast()?;
        let texture: ID3D11Texture2D = unsafe { access.GetInterface()? };
        let mut description = D3D11_TEXTURE2D_DESC::default();
        unsafe { texture.GetDesc(&mut description) };
        let width = description.Width.min(size.Width.max(0) as u32);
        let height = description.Height.min(size.Height.max(0) as u32);
        let Some(crop) = client_crop(
            frame_bounds(self.window)?,
            client_bounds(self.window)?,
            width,
            height,
        ) else {
            return Ok(None);
        };
        self.gpu.read(&texture, Some(crop), false)
    }
}

impl Drop for WindowCapture {
    fn drop(&mut self) {
        let _ = self.session.Close();
        let _ = self.pool.Close();
    }
}

fn frame_bounds(window: HWND) -> Result<RECT> {
    let mut bounds = RECT::default();
    unsafe {
        DwmGetWindowAttribute(
            window,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            (&raw mut bounds).cast(),
            size_of::<RECT>() as u32,
        )?;
    }
    Ok(bounds)
}

fn client_bounds(window: HWND) -> Result<RECT> {
    let mut client = RECT::default();
    let mut origin = POINT::default();
    unsafe {
        GetClientRect(window, &mut client)?;
        ClientToScreen(window, &mut origin).ok()?;
    }
    Ok(RECT {
        left: origin.x,
        top: origin.y,
        right: origin.x + client.right,
        bottom: origin.y + client.bottom,
    })
}

fn client_crop(bounds: RECT, client: RECT, width: u32, height: u32) -> Option<D3D11_BOX> {
    let (bounds_width, bounds_height) = (bounds.right - bounds.left, bounds.bottom - bounds.top);
    if bounds_width <= 0 || bounds_height <= 0 {
        return None;
    }
    let scale = |distance: i32, texture: u32, window: i32| {
        (f64::from(distance) * f64::from(texture) / f64::from(window))
            .round()
            .clamp(0.0, f64::from(texture)) as u32
    };
    let crop = D3D11_BOX {
        left: scale(client.left - bounds.left, width, bounds_width),
        top: scale(client.top - bounds.top, height, bounds_height),
        front: 0,
        right: scale(client.right - bounds.left, width, bounds_width),
        bottom: scale(client.bottom - bounds.top, height, bounds_height),
        back: 1,
    };
    (crop.right > crop.left && crop.bottom > crop.top).then_some(crop)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
        RECT {
            left,
            top,
            right,
            bottom,
        }
    }

    fn edges(crop: D3D11_BOX) -> [u32; 4] {
        [crop.left, crop.top, crop.right, crop.bottom]
    }

    #[test]
    fn crops_title_bar_and_borders() {
        let bounds = rect(100, 100, 916, 739);
        let client = rect(108, 131, 907, 731);
        let crop = client_crop(bounds, client, 816, 639).unwrap();
        assert_eq!(edges(crop), [8, 31, 807, 631]);
    }

    #[test]
    fn scales_and_clamps_to_the_texture() {
        let scaled = client_crop(rect(0, 0, 400, 300), rect(0, 30, 400, 300), 800, 600).unwrap();
        assert_eq!(edges(scaled), [0, 60, 800, 600]);
        let clamped = client_crop(rect(0, 0, 100, 100), rect(-5, -5, 200, 200), 100, 100).unwrap();
        assert_eq!(edges(clamped), [0, 0, 100, 100]);
    }

    #[test]
    fn rejects_empty_areas() {
        let bounds = rect(0, 0, 100, 100);
        assert!(client_crop(bounds, rect(0, 0, 0, 0), 100, 100).is_none());
        assert!(client_crop(rect(0, 0, 0, 0), bounds, 100, 100).is_none());
    }
}
