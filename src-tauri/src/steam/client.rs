use crate::error::{AppError, AppResult};
use std::time::{Duration, Instant};

const STEAM_KEY: &str = r"Software\Valve\Steam";
const ACTIVE_PROCESS_KEY: &str = r"Software\Valve\Steam\ActiveProcess";
const STARTUP_TIMEOUT: Duration = Duration::from_secs(60);
const STARTUP_POLL: Duration = Duration::from_millis(500);

pub fn launch_environment(app_id: u32) -> Vec<(String, String)> {
    vec![
        ("SteamAppId".into(), app_id.to_string()),
        ("SteamGameId".into(), app_id.to_string()),
    ]
}

pub async fn ensure_running() -> AppResult<()> {
    if client_ready() {
        return Ok(());
    }
    let executable =
        steam_executable().ok_or_else(|| AppError::new("steam", "Steam is not installed"))?;
    std::process::Command::new(&executable)
        .arg("-silent")
        .spawn()
        .map_err(|error| {
            log::error!("starting Steam failed: {error}");
            AppError::new("steam", "Steam could not be started")
        })?;
    let started = Instant::now();
    while started.elapsed() < STARTUP_TIMEOUT {
        tokio::time::sleep(STARTUP_POLL).await;
        if client_ready() {
            return Ok(());
        }
    }
    Err(AppError::new("steam", "Steam could not be started"))
}

pub fn launch(app_id: u32, arguments: &[String]) -> AppResult<()> {
    let executable =
        steam_executable().ok_or_else(|| AppError::new("steam", "Steam is not installed"))?;
    std::process::Command::new(&executable)
        .arg("-applaunch")
        .arg(app_id.to_string())
        .args(arguments)
        .spawn()
        .map(drop)
        .map_err(|error| {
            log::error!("launching Steam app {app_id} failed: {error}");
            AppError::new("steam", "Steam could not launch the game")
        })
}

fn steam_executable() -> Option<std::path::PathBuf> {
    registry_string(STEAM_KEY, "SteamExe")
        .map(std::path::PathBuf::from)
        .or_else(|| super::steam_path().map(|path| path.join("steam.exe")))
        .filter(|path| path.is_file())
}

pub fn is_app_running(app_id: u32) -> bool {
    registry_dword(&format!(r"{STEAM_KEY}\Apps\{app_id}"), "Running") == Some(1)
}

pub(super) fn active_user() -> Option<u32> {
    registry_dword(ACTIVE_PROCESS_KEY, "ActiveUser").filter(|user| *user != 0)
}

fn client_ready() -> bool {
    active_user().is_some() && registry_dword(ACTIVE_PROCESS_KEY, "pid").is_some_and(is_live_steam)
}

pub(super) fn steam_path_value() -> Option<String> {
    registry_string(STEAM_KEY, "SteamPath")
}

#[cfg(windows)]
fn is_live_steam(pid: u32) -> bool {
    use windows::{
        Win32::{
            Foundation::{CloseHandle, WAIT_TIMEOUT},
            System::Threading::{
                OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
                PROCESS_SYNCHRONIZE, QueryFullProcessImageNameW, WaitForSingleObject,
            },
        },
        core::PWSTR,
    };
    if pid == 0 {
        return false;
    }
    let Ok(handle) = (unsafe {
        OpenProcess(
            PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE,
            false,
            pid,
        )
    }) else {
        return false;
    };
    let mut buffer = [0u16; 1024];
    let mut length = buffer.len() as u32;
    let running = unsafe { WaitForSingleObject(handle, 0) } == WAIT_TIMEOUT;
    let named = unsafe {
        QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(buffer.as_mut_ptr()),
            &mut length,
        )
    }
    .is_ok()
        && String::from_utf16_lossy(&buffer[..length as usize])
            .rsplit('\\')
            .next()
            .is_some_and(|name| name.eq_ignore_ascii_case("steam.exe"));
    unsafe {
        let _ = CloseHandle(handle);
    }
    running && named
}

#[cfg(not(windows))]
fn is_live_steam(_pid: u32) -> bool {
    false
}

#[cfg(windows)]
fn registry_value<const N: usize>(
    key: &str,
    name: &str,
    flags: windows::Win32::System::Registry::REG_ROUTINE_FLAGS,
) -> Option<([u16; N], u32)> {
    use windows::{
        Win32::{
            Foundation::ERROR_SUCCESS,
            System::Registry::{HKEY_CURRENT_USER, RegGetValueW},
        },
        core::HSTRING,
    };
    let (key, name) = (HSTRING::from(key), HSTRING::from(name));
    let mut buffer = [0u16; N];
    let mut bytes = size_of_val(&buffer) as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            &key,
            &name,
            flags,
            None,
            Some(buffer.as_mut_ptr().cast()),
            Some(&mut bytes),
        )
    };
    (status == ERROR_SUCCESS).then_some((buffer, bytes))
}

#[cfg(windows)]
fn registry_string(key: &str, name: &str) -> Option<String> {
    use windows::Win32::System::Registry::RRF_RT_REG_SZ;
    let (buffer, bytes) = registry_value::<1024>(key, name, RRF_RT_REG_SZ)?;
    let length = (bytes as usize / 2).saturating_sub(1);
    Some(String::from_utf16_lossy(&buffer[..length]))
}

#[cfg(windows)]
fn registry_dword(key: &str, name: &str) -> Option<u32> {
    use windows::Win32::System::Registry::RRF_RT_REG_DWORD;
    let (buffer, _) = registry_value::<2>(key, name, RRF_RT_REG_DWORD)?;
    Some(u32::from(buffer[0]) | (u32::from(buffer[1]) << 16))
}

#[cfg(not(windows))]
fn registry_string(_key: &str, _name: &str) -> Option<String> {
    None
}

#[cfg(not(windows))]
fn registry_dword(_key: &str, _name: &str) -> Option<u32> {
    None
}
