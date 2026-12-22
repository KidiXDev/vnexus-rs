use super::{
    components::{HOST_DLL, hook_dll, injector_exe},
    models::HookConfig,
};
use crate::error::{AppError, AppResult};
use std::{path::Path, sync::mpsc::Sender};

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThreadParam {
    pub process_id: u32,
    pub addr: u64,
    pub ctx: u64,
    pub ctx2: u64,
}

#[derive(Debug)]
pub enum HookEvent {
    Connect(u32),
    Disconnect(u32),
    ThreadCreate {
        param: ThreadParam,
        hook_code: String,
        name: String,
    },
    ThreadRemove {
        param: ThreadParam,
    },
    Output {
        param: ThreadParam,
        text: String,
    },
    HostInfo {
        kind: i32,
        message: String,
    },
}

#[cfg(windows)]
mod platform {
    use super::*;
    use std::ffi::{CStr, c_char};
    use std::os::windows::process::CommandExt;
    use std::sync::{Mutex, OnceLock};
    use windows::Win32::Foundation::HMODULE;
    use windows::Win32::System::LibraryLoader::{
        GetProcAddress, LOAD_LIBRARY_SEARCH_DEFAULT_DIRS, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR,
        LoadLibraryExW,
    };
    use windows::core::{PCSTR, s};

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const INJECT_SUCCESS: i32 = 1;

    type ConnectFn = unsafe extern "C" fn(u32);
    type CreateFn = unsafe extern "C" fn(*const u16, *const c_char, ThreadParam, bool);
    type DestroyFn = unsafe extern "C" fn(*const u16, *const c_char, ThreadParam);
    type OutputFn = unsafe extern "C" fn(*const u16, *const c_char, ThreadParam, *const u16);
    type HostInfoFn = unsafe extern "C" fn(i32, *const u16);
    type HookInsertFn = unsafe extern "C" fn(u32, u64, *const u16);
    type EmbedFn = unsafe extern "C" fn(*const u16, ThreadParam);
    type I18nFn = unsafe extern "C" fn(*const u16) -> *mut u16;
    type EmuFn = unsafe extern "C" fn(*const u16, *const u16, *const u16);
    #[allow(clippy::type_complexity)]
    type StartFn = unsafe extern "C" fn(
        ConnectFn,
        ConnectFn,
        CreateFn,
        DestroyFn,
        OutputFn,
        HostInfoFn,
        HookInsertFn,
        EmbedFn,
        I18nFn,
        EmuFn,
    );

    struct HostApi {
        start: StartFn,
        reset_lang: unsafe extern "C" fn(),
        settings: unsafe extern "C" fn(i32, i32, i32, i32, bool),
        connect: unsafe extern "C" fn(u32),
        check_inject: unsafe extern "C" fn(u32) -> bool,
        detach: unsafe extern "C" fn(u32),
        insert_hook: unsafe extern "C" fn(u32, *const u16),
        sync_thread: unsafe extern "C" fn(ThreadParam, bool),
        alloc_string: unsafe extern "C" fn(*const u16) -> *mut u16,
    }

    unsafe impl Send for HostApi {}
    unsafe impl Sync for HostApi {}

    static HOST: OnceLock<HostApi> = OnceLock::new();
    static EVENTS: OnceLock<Sender<HookEvent>> = OnceLock::new();
    static INIT: Mutex<()> = Mutex::new(());

    fn emit(event: HookEvent) {
        if let Some(sender) = EVENTS.get() {
            let _ = sender.send(event);
        }
    }

    unsafe fn read_wide(ptr: *const u16) -> String {
        if ptr.is_null() {
            return String::new();
        }
        let mut len = 0;
        while unsafe { *ptr.add(len) } != 0 {
            len += 1;
        }
        String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(ptr, len) })
    }

    unsafe fn read_utf8(ptr: *const c_char) -> String {
        if ptr.is_null() {
            return String::new();
        }
        unsafe { CStr::from_ptr(ptr) }
            .to_string_lossy()
            .into_owned()
    }

    unsafe extern "C" fn on_connect(pid: u32) {
        emit(HookEvent::Connect(pid));
    }

    unsafe extern "C" fn on_disconnect(pid: u32) {
        emit(HookEvent::Disconnect(pid));
    }

    unsafe extern "C" fn on_create(
        hook_code: *const u16,
        name: *const c_char,
        param: ThreadParam,
        _embeddable: bool,
    ) {
        emit(HookEvent::ThreadCreate {
            param,
            hook_code: unsafe { read_wide(hook_code) },
            name: unsafe { read_utf8(name) },
        });
    }

    unsafe extern "C" fn on_destroy(
        _hook_code: *const u16,
        _name: *const c_char,
        param: ThreadParam,
    ) {
        emit(HookEvent::ThreadRemove { param });
    }

    unsafe extern "C" fn on_output(
        _hook_code: *const u16,
        _name: *const c_char,
        param: ThreadParam,
        text: *const u16,
    ) {
        emit(HookEvent::Output {
            param,
            text: unsafe { read_wide(text) },
        });
    }

    unsafe extern "C" fn on_hostinfo(kind: i32, log: *const u16) {
        emit(HookEvent::HostInfo {
            kind,
            message: unsafe { read_wide(log) },
        });
    }

    unsafe extern "C" fn on_hookinsert(_pid: u32, _addr: u64, _hook_code: *const u16) {}

    unsafe extern "C" fn on_embed(_text: *const u16, _param: ThreadParam) {}

    unsafe extern "C" fn on_i18n(text: *const u16) -> *mut u16 {
        match HOST.get() {
            Some(host) => unsafe { (host.alloc_string)(text) },
            None => std::ptr::null_mut(),
        }
    }

    unsafe extern "C" fn on_emugame(_id: *const u16, _title: *const u16, _version: *const u16) {}

    fn wide_path(path: &Path) -> Vec<u16> {
        use std::os::windows::ffi::OsStrExt;
        path.as_os_str().encode_wide().chain(Some(0)).collect()
    }

    unsafe fn load_fn<T>(module: HMODULE, name: PCSTR) -> AppResult<T> {
        let proc = unsafe { GetProcAddress(module, name) }.ok_or_else(|| {
            AppError::new("io", "The LunaTranslator host is missing an entry point")
        })?;
        Ok(unsafe { std::mem::transmute_copy::<_, T>(&proc) })
    }

    fn load_host(dir: &Path) -> AppResult<HostApi> {
        let path = wide_path(&dir.join(HOST_DLL));
        let module = unsafe {
            LoadLibraryExW(
                windows::core::PCWSTR(path.as_ptr()),
                None,
                LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_DEFAULT_DIRS,
            )
        }
        .map_err(|error| {
            log::error!("loading the LunaTranslator host failed: {error}");
            AppError::new("io", "The LunaTranslator host library could not be loaded")
        })?;
        unsafe {
            Ok(HostApi {
                start: load_fn(module, s!("Luna_Start"))?,
                reset_lang: load_fn(module, s!("Luna_ResetLang"))?,
                settings: load_fn(module, s!("Luna_Settings"))?,
                connect: load_fn(module, s!("Luna_ConnectProcess"))?,
                check_inject: load_fn(module, s!("Luna_CheckIfNeedInject"))?,
                detach: load_fn(module, s!("Luna_DetachProcess"))?,
                insert_hook: load_fn(module, s!("Luna_InsertHookCode"))?,
                sync_thread: load_fn(module, s!("Luna_SyncThread"))?,
                alloc_string: load_fn(module, s!("Luna_AllocString"))?,
            })
        }
    }

    pub fn start(dir: &Path, sender: Sender<HookEvent>) -> AppResult<()> {
        let _guard = INIT
            .lock()
            .map_err(|_| AppError::new("io", "The text hook is unavailable"))?;
        let _ = EVENTS.set(sender);
        if HOST.get().is_some() {
            return Ok(());
        }
        let host = load_host(dir)?;
        unsafe {
            (host.start)(
                on_connect,
                on_disconnect,
                on_create,
                on_destroy,
                on_output,
                on_hostinfo,
                on_hookinsert,
                on_embed,
                on_i18n,
                on_emugame,
            );
            (host.reset_lang)();
        }
        let _ = HOST.set(host);
        Ok(())
    }

    pub fn started() -> bool {
        HOST.get().is_some()
    }

    pub fn apply_settings(config: &HookConfig) {
        if let Some(host) = HOST.get() {
            unsafe {
                (host.settings)(
                    config.flush_delay_ms as i32,
                    config.codepage as i32,
                    config.max_buffer as i32,
                    1_000_000,
                    false,
                );
            }
        }
    }

    pub fn connect(pid: u32) {
        if let Some(host) = HOST.get() {
            unsafe { (host.connect)(pid) };
        }
    }

    pub fn needs_injection(pid: u32) -> bool {
        HOST.get()
            .map(|host| unsafe { (host.check_inject)(pid) })
            .unwrap_or(false)
    }

    pub fn detach(pid: u32) {
        if let Some(host) = HOST.get() {
            unsafe { (host.detach)(pid) };
        }
    }

    pub fn insert_hook_code(pid: u32, hook_code: &str) {
        if let Some(host) = HOST.get() {
            let wide: Vec<u16> = hook_code.encode_utf16().chain(Some(0)).collect();
            unsafe { (host.insert_hook)(pid, wide.as_ptr()) };
        }
    }

    pub fn sync_thread(param: ThreadParam, sync: bool) {
        if let Some(host) = HOST.get() {
            unsafe { (host.sync_thread)(param, sync) };
        }
    }

    pub fn inject(dir: &Path, pid: u32, is_64bit: bool) -> AppResult<()> {
        let injector = dir.join(injector_exe(is_64bit));
        let dll = dir.join(hook_dll(is_64bit));
        let status = std::process::Command::new(&injector)
            .arg("dllinject")
            .arg(pid.to_string())
            .arg(&dll)
            .creation_flags(CREATE_NO_WINDOW)
            .status();
        match status {
            Ok(status) if status.code() == Some(INJECT_SUCCESS) => Ok(()),
            _ => inject_elevated(&injector, pid, &dll),
        }
    }

    const ELEVATED_INJECT_TIMEOUT_MS: u32 = 30_000;

    fn inject_elevated(injector: &Path, pid: u32, dll: &Path) -> AppResult<()> {
        use windows::Win32::Foundation::{CloseHandle, WAIT_OBJECT_0};
        use windows::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject};
        use windows::Win32::UI::Shell::{
            SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW,
        };
        use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;
        use windows::core::PCWSTR;

        let verb = wide_path(Path::new("runas"));
        let file = wide_path(injector);
        let parameters: Vec<u16> = format!("dllinject {pid} \"{}\"", dll.display())
            .encode_utf16()
            .chain(Some(0))
            .collect();
        let mut info = SHELLEXECUTEINFOW {
            cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
            fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC,
            lpVerb: PCWSTR(verb.as_ptr()),
            lpFile: PCWSTR(file.as_ptr()),
            lpParameters: PCWSTR(parameters.as_ptr()),
            nShow: SW_HIDE.0,
            ..Default::default()
        };
        unsafe { ShellExecuteExW(&mut info) }.map_err(|error| {
            log::error!("elevated injection could not start: {error}");
            AppError::new(
                "io",
                "The game could not be hooked. Try running VNexus as administrator.",
            )
        })?;
        if info.hProcess.is_invalid() {
            return Err(AppError::new("io", "The game could not be hooked"));
        }
        let mut code = 0_u32;
        let result = unsafe {
            let waited =
                WaitForSingleObject(info.hProcess, ELEVATED_INJECT_TIMEOUT_MS) == WAIT_OBJECT_0;
            let read = GetExitCodeProcess(info.hProcess, &mut code).is_ok();
            let _ = CloseHandle(info.hProcess);
            waited && read
        };
        if result && code as i32 == INJECT_SUCCESS {
            Ok(())
        } else {
            Err(AppError::new("io", "The game could not be hooked"))
        }
    }
}

#[cfg(windows)]
pub use platform::{
    apply_settings, connect, detach, inject, insert_hook_code, needs_injection, start, started,
    sync_thread,
};

#[cfg(not(windows))]
mod stub {
    use super::*;

    pub fn start(_dir: &Path, _sender: Sender<HookEvent>) -> AppResult<()> {
        Err(AppError::new(
            "unsupported",
            "Text hooking requires Windows",
        ))
    }
    pub fn started() -> bool {
        false
    }
    pub fn apply_settings(_config: &HookConfig) {}
    pub fn connect(_pid: u32) {}
    pub fn needs_injection(_pid: u32) -> bool {
        false
    }
    pub fn detach(_pid: u32) {}
    pub fn insert_hook_code(_pid: u32, _hook_code: &str) {}
    pub fn sync_thread(_param: ThreadParam, _sync: bool) {}
    pub fn inject(_dir: &Path, _pid: u32, _is_64bit: bool) -> AppResult<()> {
        Err(AppError::new(
            "unsupported",
            "Text hooking requires Windows",
        ))
    }
}

#[cfg(not(windows))]
pub use stub::{
    apply_settings, connect, detach, inject, insert_hook_code, needs_injection, start, started,
    sync_thread,
};

pub fn thread_key(hook_code: &str, param: &ThreadParam) -> String {
    format!(
        "{}|{:04x}|{:04x}",
        hook_code,
        param.ctx & 0xFFFF,
        param.ctx2 & 0xFFFF
    )
}
