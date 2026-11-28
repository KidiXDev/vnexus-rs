use std::{os::windows::ffi::OsStrExt, path::Path};
use windows::{
    Win32::Storage::FileSystem::{REPLACE_FILE_FLAGS, ReplaceFileW},
    core::PCWSTR,
};

pub(crate) fn replace_file(
    target: &Path,
    temporary: &Path,
    backup: Option<&Path>,
) -> windows::core::Result<()> {
    let wide = |path: &Path| {
        path.as_os_str()
            .encode_wide()
            .chain(Some(0))
            .collect::<Vec<_>>()
    };
    let target = wide(target);
    let temporary = wide(temporary);
    let backup = backup.map(wide);
    unsafe {
        ReplaceFileW(
            PCWSTR::from_raw(target.as_ptr()),
            PCWSTR::from_raw(temporary.as_ptr()),
            backup
                .as_ref()
                .map_or(PCWSTR::null(), |path| PCWSTR::from_raw(path.as_ptr())),
            REPLACE_FILE_FLAGS(0),
            None,
            None,
        )
    }
}
