use crate::{
    app::AppState,
    error::{AppError, AppResult},
    game_window,
    translator::models::MagpieConfig,
};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager};

const WINDOW_POLL: Duration = Duration::from_millis(500);
const WINDOW_STABLE: Duration = Duration::from_millis(500);
const WINDOW_TIMEOUT: Duration = Duration::from_secs(120);

fn scaling_json(config: &MagpieConfig, windowed: bool) -> String {
    serde_json::json!({
        "schemaVersion": 1,
        "mode": if windowed { "windowed" } else { "fullscreen" },
        "effectId": config.effect,
    })
    .to_string()
}

pub fn auto_scale(app: &AppHandle, game_id: String) {
    let config = app
        .state::<AppState>()
        .config
        .read()
        .expect("config lock poisoned")
        .translator
        .magpie
        .clone();
    if !config.auto_scale {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        let Some(hwnd) = wait_for_window(&app, &game_id) else {
            return;
        };
        if let Err(error) = start(hwnd, &config, config.windowed) {
            log::warn!("Magpie could not start: {}", error.message);
        }
    });
}

pub(crate) fn wait_for_window(app: &AppHandle, game_id: &str) -> Option<isize> {
    let sessions = &app.state::<AppState>().sessions;
    let deadline = Instant::now() + WINDOW_TIMEOUT;
    let mut seen: Option<(isize, Instant)> = None;
    while Instant::now() < deadline && sessions.is_running(game_id) {
        match game_window::main_window_for(&sessions.process_ids(game_id)) {
            Some(hwnd) => match seen {
                Some((previous, since)) if previous == hwnd => {
                    if since.elapsed() >= WINDOW_STABLE {
                        return Some(hwnd);
                    }
                }
                _ => seen = Some((hwnd, Instant::now())),
            },
            None => seen = None,
        }
        std::thread::sleep(WINDOW_POLL);
    }
    None
}

pub fn toggle(hwnd: isize, config: &MagpieConfig, windowed: bool) -> AppResult<bool> {
    if platform::is_scaling() {
        platform::stop();
        Ok(false)
    } else {
        start(hwnd, config, windowed).map(|()| true)
    }
}

pub fn start(hwnd: isize, config: &MagpieConfig, windowed: bool) -> AppResult<()> {
    platform::start(hwnd, &scaling_json(config, windowed))
}

pub fn shutdown() {
    platform::shutdown();
}

#[cfg(windows)]
mod platform {
    use super::*;
    use std::ffi::{CString, c_char};
    use std::os::windows::ffi::OsStrExt;
    use std::sync::{Mutex, OnceLock};
    use windows::Win32::System::LibraryLoader::{
        GetProcAddress, LOAD_LIBRARY_SEARCH_DEFAULT_DIRS, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR,
        LoadLibraryExW,
    };
    use windows::core::{PCSTR, PCWSTR, s};

    const DLL: &str = "pixelift.dll";
    const ABI_MAJOR: u32 = 0;
    const PX_OK: i32 = 0;
    const STATE_STARTING: i32 = 1;
    const STATE_SCALING: i32 = 2;
    const STATE_WAITING: i32 = 3;
    const STATE_STOPPING: i32 = 4;
    const STOP_TIMEOUT: Duration = Duration::from_secs(5);

    #[repr(C)]
    struct Context {
        _private: [u8; 0],
    }

    struct Api {
        api_version: unsafe extern "C" fn() -> u32,
        create: unsafe extern "C" fn(*const c_char, *mut *mut Context) -> i32,
        start: unsafe extern "C" fn(*mut Context, usize, *const c_char) -> i32,
        stop: unsafe extern "C" fn(*mut Context) -> i32,
        get_state: unsafe extern "C" fn(*mut Context, *mut i32) -> i32,
        destroy: unsafe extern "C" fn(*mut Context) -> i32,
        last_error: unsafe extern "C" fn(*mut Context, *mut c_char, u32, *mut u32) -> i32,
    }

    struct Session(*mut Context);

    unsafe impl Send for Session {}

    static API: OnceLock<Result<Api, AppError>> = OnceLock::new();
    static SESSION: Mutex<Option<Session>> = Mutex::new(None);

    unsafe fn load_fn<T>(module: windows::Win32::Foundation::HMODULE, name: PCSTR) -> AppResult<T> {
        let proc = unsafe { GetProcAddress(module, name) }
            .ok_or_else(|| AppError::new("io", "pixelift.dll is missing an entry point"))?;
        Ok(unsafe { std::mem::transmute_copy::<_, T>(&proc) })
    }

    fn load() -> AppResult<Api> {
        let path = std::env::current_exe()?.with_file_name(DLL);
        let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
        let module = unsafe {
            LoadLibraryExW(
                PCWSTR(wide.as_ptr()),
                None,
                LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_DEFAULT_DIRS,
            )
        }
        .map_err(|error| {
            log::error!("loading {} failed: {error}", path.display());
            AppError::new("io", "Magpie could not be loaded")
        })?;
        let api = unsafe {
            Api {
                api_version: load_fn(module, s!("px_get_api_version"))?,
                create: load_fn(module, s!("px_create"))?,
                start: load_fn(module, s!("px_start"))?,
                stop: load_fn(module, s!("px_stop"))?,
                get_state: load_fn(module, s!("px_get_state"))?,
                destroy: load_fn(module, s!("px_destroy"))?,
                last_error: load_fn(module, s!("px_get_last_error"))?,
            }
        };
        if unsafe { (api.api_version)() } >> 16 != ABI_MAJOR {
            return Err(AppError::new(
                "io",
                "pixelift.dll has an incompatible version",
            ));
        }
        Ok(api)
    }

    fn api() -> AppResult<&'static Api> {
        API.get_or_init(load).as_ref().map_err(Clone::clone)
    }

    fn last_error(api: &Api, context: *mut Context) -> String {
        let mut size = 0;
        unsafe { (api.last_error)(context, std::ptr::null_mut(), 0, &mut size) };
        let mut buffer = vec![0_u8; size as usize];
        if size == 0
            || unsafe { (api.last_error)(context, buffer.as_mut_ptr().cast(), size, &mut size) }
                != PX_OK
        {
            return String::new();
        }
        buffer.truncate(
            buffer
                .iter()
                .position(|byte| *byte == 0)
                .unwrap_or(buffer.len()),
        );
        String::from_utf8_lossy(&buffer).into_owned()
    }

    fn fail(api: &Api, context: *mut Context, code: i32) -> AppError {
        log::error!("pixelift error {code}: {}", last_error(api, context));
        AppError::new("magpie", "Magpie could not scale this window")
    }

    fn state(api: &Api, context: *mut Context) -> i32 {
        let mut state = 0;
        unsafe { (api.get_state)(context, &mut state) };
        state
    }

    fn context(api: &Api, session: &mut Option<Session>) -> AppResult<*mut Context> {
        if let Some(Session(context)) = session {
            return Ok(*context);
        }
        let mut context = std::ptr::null_mut();
        let code = unsafe { (api.create)(std::ptr::null(), &mut context) };
        if code != PX_OK {
            return Err(fail(api, std::ptr::null_mut(), code));
        }
        *session = Some(Session(context));
        Ok(context)
    }

    pub fn start(hwnd: isize, json: &str) -> AppResult<()> {
        let api = api()?;
        let mut session = SESSION.lock().expect("magpie lock");
        let context = context(api, &mut session)?;
        let deadline = Instant::now() + STOP_TIMEOUT;
        while state(api, context) == STATE_STOPPING && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(20));
        }
        let json = CString::new(json).expect("scaling JSON has no NUL");
        let code = unsafe { (api.start)(context, hwnd as usize, json.as_ptr()) };
        if code != PX_OK {
            return Err(fail(api, context, code));
        }
        Ok(())
    }

    pub fn is_scaling() -> bool {
        let Ok(api) = api() else {
            return false;
        };
        let session = SESSION.lock().expect("magpie lock");
        session.as_ref().is_some_and(|Session(context)| {
            matches!(
                state(api, *context),
                STATE_STARTING | STATE_SCALING | STATE_WAITING
            )
        })
    }

    pub fn stop() {
        let Ok(api) = api() else {
            return;
        };
        if let Some(Session(context)) = SESSION.lock().expect("magpie lock").as_ref() {
            unsafe { (api.stop)(*context) };
        }
    }

    pub fn shutdown() {
        let Some(Ok(api)) = API.get() else {
            return;
        };
        let session = SESSION.lock().expect("magpie lock").take();
        if let Some(Session(context)) = session {
            unsafe { (api.destroy)(context) };
        }
    }
}

#[cfg(not(windows))]
mod platform {
    use super::*;

    pub fn start(_hwnd: isize, _json: &str) -> AppResult<()> {
        Err(AppError::new("unsupported", "Magpie requires Windows"))
    }

    pub fn is_scaling() -> bool {
        false
    }

    pub fn stop() {}

    pub fn shutdown() {}
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::translator::models::MagpieEffect;

    #[test]
    fn builds_pixelift_scaling_json() {
        let config = MagpieConfig {
            effect: MagpieEffect::CunnyNvlFast,
            ..MagpieConfig::default()
        };
        let value: serde_json::Value = serde_json::from_str(&scaling_json(&config, true)).unwrap();
        assert_eq!(
            value,
            serde_json::json!({
                "schemaVersion": 1,
                "mode": "windowed",
                "effectId": "cunny-nvl-fast",
            })
        );
        assert!(scaling_json(&config, false).contains("\"fullscreen\""));
    }
}
