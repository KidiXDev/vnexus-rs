use crate::{
    error::{AppError, AppResult},
    luna_components::{MAGPIE_DEFAULT_CONFIG, MAGPIE_EXE},
    translator_models::MagpieConfig,
};
use std::path::Path;
use tauri::AppHandle;

const RUNTIME_CONFIG: &str = "magpie-runtime.json";

fn write_runtime_config(dir: &Path, config: &MagpieConfig) -> AppResult<std::path::PathBuf> {
    let source = std::fs::read(dir.join(MAGPIE_DEFAULT_CONFIG))?;
    let mut value: serde_json::Value = serde_json::from_slice(&source)
        .map_err(|_| AppError::new("io", "The Magpie configuration is invalid"))?;
    if let Some(profile) = value
        .get_mut("profiles")
        .and_then(|profiles| profiles.get_mut(0))
    {
        profile["scalingMode"] = serde_json::json!(config.scaling_mode);
    }
    let path = dir.join(RUNTIME_CONFIG);
    std::fs::write(&path, serde_json::to_vec_pretty(&value).unwrap_or(source))?;
    Ok(path)
}

#[cfg(windows)]
pub fn start(_app: &AppHandle, dir: &Path, hwnd: isize, config: &MagpieConfig) -> AppResult<()> {
    platform::ensure_running(dir, config)?;
    platform::send_start(hwnd, config.windowed);
    Ok(())
}

#[cfg(windows)]
pub fn toggle(
    _app: &AppHandle,
    dir: &Path,
    hwnd: isize,
    config: &MagpieConfig,
    windowed: bool,
) -> AppResult<()> {
    if platform::is_scaling() {
        platform::send_stop();
        Ok(())
    } else {
        platform::ensure_running(dir, config)?;
        platform::send_start(hwnd, windowed);
        Ok(())
    }
}

#[cfg(windows)]
pub fn stop(_app: &AppHandle, _dir: &Path) {
    platform::send_exit();
}

#[cfg(windows)]
mod platform {
    use super::*;
    use std::os::windows::process::CommandExt;
    use std::process::Child;
    use std::sync::Mutex;
    use std::time::{Duration, Instant};
    use windows::Win32::Foundation::{HWND, LPARAM, WAIT_OBJECT_0, WPARAM};
    use windows::Win32::System::Threading::{
        OpenEventW, SYNCHRONIZATION_SYNCHRONIZE, WaitForSingleObject,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        FindWindowW, RegisterWindowMessageW, SendMessageW,
    };
    use windows::core::{HSTRING, PCWSTR};

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const MESSAGE_CLASS: &str = "WNDCLS_Magpie_Core_CLI_Message";
    const SCALED_CLASS: &str = "Window_Magpie_967EB565-6F73-4E94-AE53-00CC42592A22";
    const PREPARE_TIMEOUT: Duration = Duration::from_secs(10);

    static CHILD: Mutex<Option<Child>> = Mutex::new(None);

    fn running_pid() -> Option<u32> {
        let mut guard = CHILD.lock().ok()?;
        if let Some(child) = guard.as_mut()
            && matches!(child.try_wait(), Ok(Some(_)) | Err(_))
        {
            *guard = None;
        }
        guard.as_ref().map(|child| child.id())
    }

    pub fn ensure_running(dir: &Path, config: &MagpieConfig) -> AppResult<()> {
        if running_pid().is_some() && message_window().is_some() {
            return Ok(());
        }
        let config_path = write_runtime_config(dir, config)?;
        let child = std::process::Command::new(dir.join(MAGPIE_EXE))
            .arg(&config_path)
            .current_dir(dir.join("Magpie"))
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|error| {
                log::error!("starting Magpie failed: {error}");
                AppError::new("io", "Magpie could not be started")
            })?;
        let pid = child.id();
        *CHILD.lock().expect("magpie lock") = Some(child);
        wait_for_prepared(pid);
        Ok(())
    }

    fn wait_for_prepared(pid: u32) {
        let name = HSTRING::from(format!("Magpie_notify_prepared_ok_{pid}"));
        let deadline = Instant::now() + PREPARE_TIMEOUT;
        while Instant::now() < deadline {
            if let Ok(handle) =
                unsafe { OpenEventW(SYNCHRONIZATION_SYNCHRONIZE, false, PCWSTR(name.as_ptr())) }
            {
                let waited = unsafe { WaitForSingleObject(handle, 5000) };
                let _ = unsafe { windows::Win32::Foundation::CloseHandle(handle) };
                if waited == WAIT_OBJECT_0 {
                    return;
                }
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    fn message_window() -> Option<HWND> {
        let class = HSTRING::from(MESSAGE_CLASS);
        unsafe { FindWindowW(PCWSTR(class.as_ptr()), PCWSTR::null()) }
            .ok()
            .filter(|hwnd| !hwnd.0.is_null())
    }

    fn send(message: &str, wparam: usize, lparam: isize) {
        let Some(window) = message_window() else {
            return;
        };
        let name = HSTRING::from(message);
        let id = unsafe { RegisterWindowMessageW(PCWSTR(name.as_ptr())) };
        if id == 0 {
            return;
        }
        let _ = unsafe { SendMessageW(window, id, Some(WPARAM(wparam)), Some(LPARAM(lparam))) };
    }

    pub fn send_start(hwnd: isize, windowed: bool) {
        let message = if windowed {
            "Magpie_Core_CLI_Message_Start_WindowedMode"
        } else {
            "Magpie_Core_CLI_Message_Start"
        };
        send(message, 0, hwnd);
    }

    pub fn send_stop() {
        send("Magpie_Core_CLI_Message_Stop", 0, 0);
    }

    pub fn send_exit() {
        send("Magpie_Core_CLI_Message_Exit", 0, 0);
        if let Some(mut child) = CHILD.lock().expect("magpie lock").take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    pub fn is_scaling() -> bool {
        let class = HSTRING::from(SCALED_CLASS);
        unsafe { FindWindowW(PCWSTR(class.as_ptr()), PCWSTR::null()) }
            .ok()
            .is_some_and(|hwnd| !hwnd.0.is_null())
    }
}

#[cfg(not(windows))]
pub fn start(_app: &AppHandle, _dir: &Path, _hwnd: isize, _config: &MagpieConfig) -> AppResult<()> {
    Err(AppError::new("unsupported", "Magpie requires Windows"))
}

#[cfg(not(windows))]
pub fn toggle(
    _app: &AppHandle,
    _dir: &Path,
    _hwnd: isize,
    _config: &MagpieConfig,
    _windowed: bool,
) -> AppResult<()> {
    Err(AppError::new("unsupported", "Magpie requires Windows"))
}

#[cfg(not(windows))]
pub fn stop(_app: &AppHandle, _dir: &Path) {}
