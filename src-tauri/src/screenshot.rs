#[cfg(windows)]
mod frame;
#[cfg(windows)]
mod gpu;
#[cfg(windows)]
mod graphics_api;
#[cfg(windows)]
mod hook;
#[cfg(windows)]
mod hook_files;
#[cfg(windows)]
mod hook_info;
#[cfg(windows)]
mod storage;
#[cfg(windows)]
mod window;

use crate::error::{AppError, AppResult};
use std::path::PathBuf;
use tauri::{AppHandle, Emitter, Manager};

pub const FAILED_EVENT: &str = "screenshot-failed";
#[cfg(windows)]
const HOOK_FOLDER: &str = "obs-hook";

pub struct Target {
    pub game_id: String,
    pub title: String,
    pub pids: Vec<u32>,
}

pub fn folder(app: &AppHandle) -> AppResult<PathBuf> {
    app.path()
        .picture_dir()
        .map(|pictures| pictures.join("VNexus"))
        .map_err(|_| AppError::new("io", "The Pictures folder could not be found"))
}

pub fn report_failure(app: &AppHandle, error: &AppError) {
    log::warn!("screenshot failed: {}", error.message);
    let _ = app.emit(FAILED_EVENT, error);
}

#[cfg(any(windows, test))]
fn focused_or_latest(mut targets: Vec<Target>, focused_pid: Option<u32>) -> Option<Target> {
    let focused = targets
        .iter()
        .position(|target| focused_pid.is_some_and(|pid| target.pids.contains(&pid)));
    match focused {
        Some(index) => Some(targets.swap_remove(index)),
        None => targets.pop(),
    }
}

#[cfg(windows)]
pub use graphics_api::module_names;

#[cfg(windows)]
pub use platform::Screenshots;

#[cfg(windows)]
use frame::Frame;

#[cfg(not(windows))]
pub struct Screenshots;

#[cfg(not(windows))]
impl Screenshots {
    pub fn new(_local_data: &std::path::Path) -> AppResult<Self> {
        Ok(Self)
    }

    pub fn prepare(&self) {}

    pub fn take(&self, _app: &AppHandle) -> AppResult<()> {
        Err(AppError::new("unsupported", "Screenshots need Windows"))
    }
}

#[cfg(windows)]
mod platform {
    use super::*;
    use crate::{app::AppState, game_window};
    use hook_files::HookFiles;
    use std::{
        path::Path,
        sync::atomic::{AtomicBool, Ordering},
        time::Instant,
    };
    use windows::{
        Win32::{
            Foundation::HWND,
            Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT},
            System::{Diagnostics::Debug::MessageBeep, SystemInformation::GetLocalTime},
            UI::WindowsAndMessaging::{IsIconic, MB_ICONERROR},
        },
        core::PCWSTR,
    };

    static CAPTURE_SOUND: &[u8] = include_bytes!("screenshot/capture-sfx.wav");

    pub struct Screenshots {
        hook_files: HookFiles,
        busy: AtomicBool,
    }

    impl Screenshots {
        pub fn new(local_data: &Path) -> AppResult<Self> {
            let mut bundled = std::env::current_exe()?;
            bundled.pop();
            let hook_files = HookFiles::new(bundled, local_data.join(HOOK_FOLDER));
            hook_files.remove_old_versions();
            Ok(Self {
                hook_files,
                busy: AtomicBool::new(false),
            })
        }

        pub fn prepare(&self) {
            self.hook_files.prepare_offsets();
        }

        pub fn take(&self, app: &AppHandle) -> AppResult<()> {
            if self.busy.swap(true, Ordering::AcqRel) {
                return Err(AppError::new("busy", "A screenshot is already being taken"));
            }
            let _turn = Turn(&self.busy);
            play_capture_sound();
            self.capture_running_game(app).inspect_err(|error| {
                report_failure(app, error);
                let _ = unsafe { MessageBeep(MB_ICONERROR) };
            })
        }

        fn capture_running_game(&self, app: &AppHandle) -> AppResult<()> {
            let sessions = &app.state::<AppState>().sessions;
            let targets = sessions.screenshot_targets();
            if targets.is_empty() && !sessions.list().is_empty() {
                return Err(AppError::new(
                    "steam_game",
                    "Steam handles screenshots for this game",
                ));
            }
            let focused = game_window::foreground_window().map(game_window::window_pid);
            let target = focused_or_latest(targets, focused)
                .ok_or_else(|| AppError::new("not_running", "No game is running"))?;
            let window = game_window::main_window_for(&target.pids)
                .ok_or_else(|| AppError::new("not_running", "The game has no window yet"))?;
            let started = Instant::now();
            let (frame, method) = capture(&self.hook_files, window)?;
            log::info!(
                "captured {}x{} in {} ms ({method})",
                frame.width,
                frame.height,
                started.elapsed().as_millis()
            );
            let started = Instant::now();
            let path = storage::save(
                &frame,
                &folder(app)?.join(storage::folder_name(&target.title, &target.game_id)),
                &local_timestamp(),
            )?;
            log::info!(
                "screenshot saved in {} ms to {}",
                started.elapsed().as_millis(),
                path.display()
            );
            Ok(())
        }
    }

    struct Turn<'a>(&'a AtomicBool);

    impl Drop for Turn<'_> {
        fn drop(&mut self) {
            self.0.store(false, Ordering::Release);
        }
    }

    pub(super) fn capture(
        hook_files: &HookFiles,
        window: isize,
    ) -> AppResult<(Frame, &'static str)> {
        let pid = game_window::window_pid(window);
        let handle = HWND(window as *mut _);
        if unsafe { IsIconic(handle) }.as_bool() {
            return Err(AppError::new("minimized", "The game is minimized"));
        }
        let hook_error = match hook::capture(hook_files, handle, pid) {
            Ok(captured) => return Ok(captured),
            Err(error) => error,
        };
        log::info!("{}, using window capture", hook_error.message);
        if game_window::exclusive_fullscreen(&[pid]) {
            return Err(AppError::new(
                "exclusive_fullscreen",
                "This game can't be captured in exclusive fullscreen",
            ));
        }
        window::capture(handle).map(|frame| (frame, "Windows Graphics Capture"))
    }

    fn play_capture_sound() {
        let _ = unsafe {
            PlaySoundW(
                PCWSTR(CAPTURE_SOUND.as_ptr().cast()),
                None,
                SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
            )
        };
    }

    fn local_timestamp() -> String {
        let now = unsafe { GetLocalTime() };
        format!(
            "{:04}-{:02}-{:02} {:02}-{:02}-{:02}",
            now.wYear, now.wMonth, now.wDay, now.wHour, now.wMinute, now.wSecond
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target(id: &str, pid: u32) -> Target {
        Target {
            game_id: id.into(),
            title: id.into(),
            pids: vec![pid],
        }
    }

    fn chosen(focused_pid: Option<u32>) -> String {
        focused_or_latest(vec![target("first", 1), target("last", 2)], focused_pid)
            .unwrap()
            .game_id
    }

    #[test]
    fn prefers_the_focused_game_over_the_latest() {
        assert_eq!(chosen(Some(1)), "first");
        assert_eq!(chosen(Some(9)), "last");
        assert_eq!(chosen(None), "last");
        assert!(focused_or_latest(Vec::new(), Some(1)).is_none());
    }

    #[cfg(windows)]
    #[test]
    #[ignore = "needs a running game in VNEXUS_SCREENSHOT_PID"]
    fn captures_a_running_game() {
        let pid = std::env::var("VNEXUS_SCREENSHOT_PID")
            .unwrap()
            .parse()
            .unwrap();
        let bundled = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(HOOK_FOLDER);
        let output = std::env::temp_dir().join("vnexus-screenshot-test");
        let files = hook_files::HookFiles::new(bundled, output.join(HOOK_FOLDER));
        let window = crate::game_window::main_window_for(&[pid]).unwrap();
        let handle = windows::Win32::Foundation::HWND(window as *mut _);
        println!("found {}", graphics_api::describe(pid));
        files.prepare_offsets();
        let started = std::time::Instant::now();
        let save = |frame: &Frame, name: &str| {
            println!("{name} captured at {:?}", started.elapsed());
            let path = storage::save(frame, &output, name).unwrap();
            println!("saved at {:?} to {}", started.elapsed(), path.display());
        };
        match hook::capture(&files, handle, pid) {
            Ok((frame, method)) => save(&frame, method),
            Err(error) => println!("{}", error.message),
        }
        save(&window::capture(handle).unwrap(), "window");
        save(&platform::capture(&files, window).unwrap().0, "combined");
    }
}
