use crate::{error::AppResult, models::StartupMode};

pub const AUTOSTART_ARG: &str = "--autostart";

#[cfg(windows)]
pub fn register(mode: StartupMode) -> AppResult<()> {
    use crate::error::AppError;
    use std::os::windows::ffi::OsStrExt;
    use windows::{
        Win32::{
            Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS},
            System::Registry::{HKEY_CURRENT_USER, REG_SZ, RegDeleteKeyValueW, RegSetKeyValueW},
        },
        core::w,
    };

    let key = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
    let name = w!("VNexus");
    let status = if mode == StartupMode::Off {
        let status = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, key, name) };
        if status == ERROR_FILE_NOT_FOUND {
            ERROR_SUCCESS
        } else {
            status
        }
    } else {
        let mut command: Vec<u16> = "\"".encode_utf16().collect();
        command.extend(std::env::current_exe()?.as_os_str().encode_wide());
        command.extend(format!("\" {AUTOSTART_ARG}\0").encode_utf16());
        unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                key,
                name,
                REG_SZ.0,
                Some(command.as_ptr().cast()),
                (command.len() * size_of::<u16>()) as u32,
            )
        }
    };
    if status != ERROR_SUCCESS {
        log::error!("startup registration failed: {status:?}");
        return Err(AppError::new(
            "io",
            "Windows could not update the startup entry",
        ));
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn register(_mode: StartupMode) -> AppResult<()> {
    Ok(())
}
