use super::{
    frame::Frame,
    gpu::SharedTexture,
    graphics_api,
    hook_files::HookFiles,
    hook_info::{
        CAPTURE_TYPE_MEMORY, CAPTURE_TYPE_TEXTURE, HOOK_VERSION_MAJOR, HookInfo, SharedTextures,
    },
    window::RepaintRequests,
};
use crate::{
    error::{AppError, AppResult},
    game_window,
};
use std::{
    ptr::addr_of_mut,
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Foundation::{HANDLE, HWND, WAIT_ABANDONED, WAIT_OBJECT_0},
        System::{
            Memory::{
                FILE_MAP_ALL_ACCESS, FILE_MAP_READ, FILE_MAP_WRITE, MEMORY_MAPPED_VIEW_ADDRESS,
                MapViewOfFile, OpenFileMappingW, UnmapViewOfFile,
            },
            Threading::{
                CreateMutexW, EVENT_MODIFY_STATE, OpenEventW, OpenMutexW, ReleaseMutex,
                SYNCHRONIZATION_SYNCHRONIZE, SetEvent, WaitForSingleObject,
            },
        },
        UI::WindowsAndMessaging::{GA_ROOT, GetAncestor},
    },
    core::{HSTRING, Owned},
};

const KEEPALIVE: &str = "CaptureHook_KeepAlive";
const RESTART: &str = "CaptureHook_Restart";
const FRAME_TIMEOUT: Duration = Duration::from_secs(3);
const BLACK_SCENE_DELAY: Duration = Duration::from_millis(500);
const REPAINT_DELAY: Duration = Duration::from_secs(1);
const POLL_INTERVAL: Duration = Duration::from_millis(5);

pub fn capture(files: &HookFiles, window: HWND, pid: u32) -> AppResult<(Frame, &'static str)> {
    if mutex(KEEPALIVE, pid).is_ok() {
        return Err(failed("another program is already capturing the game"));
    }
    let is_64bit = game_window::process_is_64bit(pid);
    let offsets = files.offsets(is_64bit)?;
    let keepalive = unsafe { CreateMutexW(None, false, &object_name(KEEPALIVE, pid)) }
        .map(|handle| unsafe { Owned::new(handle) })
        .map_err(|error| failed(error.message()))?;

    let restart = event(RESTART, pid).or_else(|_| {
        log::info!("Found {} - Injecting...", graphics_api::describe(pid));
        files.inject(pid, is_64bit)?;
        event(RESTART, pid)
    })?;
    let ready = event("CaptureHook_HookReady", pid)?;
    let initialize = event("CaptureHook_Initialize", pid)?;
    let info =
        View::<HookInfo>::open(&format!("CaptureHook_HookInfo{pid}"), size_of::<HookInfo>())?;
    let active = ActiveCapture {
        keepalive: Some(keepalive),
        stop: event("CaptureHook_Stop", pid)?,
    };

    info.configure(offsets);
    is_signalled(*ready);
    signal(*initialize)?;
    signal(*restart)?;

    let frame = wait_for_frame(&info, *ready, window, pid);
    drop(active);
    frame
}

fn wait_for_frame(
    info: &View<HookInfo>,
    ready: HANDLE,
    window: HWND,
    pid: u32,
) -> AppResult<(Frame, &'static str)> {
    let locks = [
        mutex("CaptureHook_TextureMutex1", pid)?,
        mutex("CaptureHook_TextureMutex2", pid)?,
    ];
    let started = Instant::now();
    let mut repaint = RepaintRequests::new(window, REPAINT_DELAY);
    let mut source = None;
    while started.elapsed() < FRAME_TIMEOUT {
        if is_signalled(ready) {
            source = Source::open(info.read())?;
        }
        if let Some(source) = &source
            && let Some(frame) = source.read(&locks)?
        {
            return Ok((frame, source.method()));
        }
        repaint.send_when_due();
        std::thread::sleep(POLL_INTERVAL);
    }
    Err(failed("the game did not present a frame in time"))
}

enum Source {
    Memory {
        info: Box<HookInfo>,
        view: View<SharedTextures>,
    },
    Texture {
        texture: SharedTexture,
        flipped: bool,
        opened: Instant,
    },
}

impl Source {
    fn open(info: HookInfo) -> AppResult<Option<Self>> {
        if info.version_major != HOOK_VERSION_MAJOR {
            return Err(failed("the capture hook has an unsupported version"));
        }
        match info.capture_type {
            CAPTURE_TYPE_MEMORY => Ok(open_shared(&info).ok().map(|view| Self::Memory {
                info: Box::new(info),
                view,
            })),
            CAPTURE_TYPE_TEXTURE => {
                let Ok(handle) = open_shared::<u32>(&info).map(|view| view.read()) else {
                    return Ok(None);
                };
                let texture = SharedTexture::open(HANDLE(handle as usize as *mut _))
                    .map_err(|error| failed(error.message()))?
                    .ok_or_else(|| failed("no graphics card can open the shared texture"))?;
                Ok(Some(Self::Texture {
                    texture,
                    flipped: info.flipped != 0,
                    opened: Instant::now(),
                }))
            }
            _ => Err(failed("the capture hook uses an unknown capture type")),
        }
    }

    fn method(&self) -> &'static str {
        match self {
            Self::Memory { .. } => "OBS hook, shared memory",
            Self::Texture { .. } => "OBS hook, shared texture",
        }
    }

    fn read(&self, locks: &[Owned<HANDLE>; 2]) -> AppResult<Option<Frame>> {
        let unsupported = || failed("the game uses an unsupported pixel format");
        match self {
            Self::Memory { info, view } => read_pixels(info, view, locks)?
                .map(|pixels| info.layout().to_frame(&pixels).ok_or_else(unsupported))
                .transpose(),
            Self::Texture {
                texture,
                flipped,
                opened,
            } => {
                let frame = texture
                    .read(*flipped)
                    .map_err(|error| failed(error.message()))?
                    .ok_or_else(unsupported)?;
                let filled = !frame.is_black() || opened.elapsed() >= BLACK_SCENE_DELAY;
                Ok(filled.then_some(frame))
            }
        }
    }
}

fn open_shared<T: Copy>(info: &HookInfo) -> AppResult<View<T>> {
    let window = HWND(info.window as usize as *mut _);
    let root = unsafe { GetAncestor(window, GA_ROOT) };
    View::open(
        &format!("CaptureHook_Texture_{}_{}", root.0 as usize, info.map_id),
        info.map_size as usize,
    )
}

fn read_pixels(
    info: &HookInfo,
    view: &View<SharedTextures>,
    locks: &[Owned<HANDLE>; 2],
) -> AppResult<Option<Vec<u8>>> {
    let textures = view.read();
    let Some(index) = usize::try_from(textures.last_texture)
        .ok()
        .filter(|&index| index < locks.len())
    else {
        return Ok(None);
    };
    let offset = textures.offsets[index];
    let length = info
        .layout()
        .byte_len()
        .filter(|_| info.holds_texture_at(offset))
        .ok_or_else(|| failed("the capture hook reported an invalid picture"))?;
    let lock = *locks[index];
    if !is_signalled(lock) {
        return Ok(None);
    }
    let mut pixels = Vec::<u8>::with_capacity(length);
    unsafe {
        std::ptr::copy_nonoverlapping(
            view.address.cast::<u8>().add(offset as usize),
            pixels.as_mut_ptr(),
            length,
        );
        pixels.set_len(length);
        let _ = ReleaseMutex(lock);
    }
    Ok(Some(pixels))
}

struct ActiveCapture {
    keepalive: Option<Owned<HANDLE>>,
    stop: Owned<HANDLE>,
}

impl Drop for ActiveCapture {
    fn drop(&mut self) {
        drop(self.keepalive.take());
        let _ = signal(*self.stop);
    }
}

struct View<T> {
    address: *mut T,
    _mapping: Owned<HANDLE>,
}

impl<T: Copy> View<T> {
    fn open(name: &str, size: usize) -> AppResult<Self> {
        if size < size_of::<T>() {
            return Err(failed("the capture hook reported an invalid size"));
        }
        let access = FILE_MAP_READ | FILE_MAP_WRITE;
        let mapping = unsafe { OpenFileMappingW(access.0, false, &HSTRING::from(name)) }
            .map(|handle| unsafe { Owned::new(handle) })
            .map_err(|error| failed(error.message()))?;
        let address = unsafe { MapViewOfFile(*mapping, FILE_MAP_ALL_ACCESS, 0, 0, size) }.Value;
        if address.is_null() {
            return Err(failed(windows::core::Error::from_thread().message()));
        }
        Ok(Self {
            address: address.cast(),
            _mapping: mapping,
        })
    }

    fn read(&self) -> T {
        unsafe { self.address.read_volatile() }
    }
}

impl View<HookInfo> {
    fn configure(&self, offsets: super::hook_info::GraphicsOffsets) {
        unsafe {
            addr_of_mut!((*self.address).offsets).write_volatile(offsets);
            addr_of_mut!((*self.address).frame_interval).write_volatile(0);
            addr_of_mut!((*self.address).force_shared_memory).write_volatile(0);
            addr_of_mut!((*self.address).capture_overlay).write_volatile(0);
        }
    }
}

impl<T> Drop for View<T> {
    fn drop(&mut self) {
        let _ = unsafe {
            UnmapViewOfFile(MEMORY_MAPPED_VIEW_ADDRESS {
                Value: self.address.cast(),
            })
        };
    }
}

fn object_name(name: &str, pid: u32) -> HSTRING {
    HSTRING::from(format!("{name}{pid}"))
}

fn event(name: &str, pid: u32) -> AppResult<Owned<HANDLE>> {
    unsafe {
        OpenEventW(
            EVENT_MODIFY_STATE | SYNCHRONIZATION_SYNCHRONIZE,
            false,
            &object_name(name, pid),
        )
    }
    .map(|handle| unsafe { Owned::new(handle) })
    .map_err(|error| failed(error.message()))
}

fn mutex(name: &str, pid: u32) -> AppResult<Owned<HANDLE>> {
    unsafe { OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, false, &object_name(name, pid)) }
        .map(|handle| unsafe { Owned::new(handle) })
        .map_err(|error| failed(error.message()))
}

fn signal(event: HANDLE) -> AppResult<()> {
    unsafe { SetEvent(event) }.map_err(|error| failed(error.message()))
}

fn is_signalled(handle: HANDLE) -> bool {
    matches!(
        unsafe { WaitForSingleObject(handle, 0) },
        WAIT_OBJECT_0 | WAIT_ABANDONED
    )
}

fn failed(reason: impl std::fmt::Display) -> AppError {
    AppError::new("capture_hook", format!("Hook capture failed: {reason}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::Threading::CreateEventW;

    #[test]
    fn leaves_a_game_alone_while_another_program_captures_it() {
        let pid = std::process::id();
        let restart = unsafe {
            Owned::new(CreateEventW(None, false, false, &object_name(RESTART, pid)).unwrap())
        };
        let _keepalive =
            unsafe { Owned::new(CreateMutexW(None, false, &object_name(KEEPALIVE, pid)).unwrap()) };
        let files = HookFiles::new("missing".into(), "missing".into());
        assert!(capture(&files, HWND::default(), pid).is_err());
        assert!(!is_signalled(*restart));
    }
}
