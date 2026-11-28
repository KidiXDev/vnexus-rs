use crate::installer::{PinnedArchive, install_valid};
use serde::Serialize;
use std::path::{Path, PathBuf};

const VERSION: &str = "12.1.4.2";
const DIRECTORY_PREFIX: &str = "luna-v";

pub const LUNA_ARCHIVE: PinnedArchive = PinnedArchive {
    label: "LunaTranslator components",
    url: "https://github.com/HIllya51/LunaTranslator/releases/download/v12.1.4.2/LunaTranslator_x64.zip",
    sha256: "093cebdee7476b1848b6d56730bb58860a775fd7ed3d3bbd747cc657e270cc55",
    max_archive: 128 * 1024 * 1024,
    max_unpacked: 160 * 1024 * 1024,
    entries: &[
        ("LunaTranslator_x64/files/LunaHook/", ""),
        (
            "LunaTranslator_x64/files/LunaSubprocess32.exe",
            "LunaSubprocess32.exe",
        ),
        (
            "LunaTranslator_x64/files/LunaSubprocess64.exe",
            "LunaSubprocess64.exe",
        ),
        (
            "LunaTranslator_x64/files/runtime3.13-64/concrt140.dll",
            "concrt140.dll",
        ),
        (
            "LunaTranslator_x64/files/runtime3.13-64/msvcp140.dll",
            "msvcp140.dll",
        ),
        (
            "LunaTranslator_x64/files/runtime3.13-64/msvcp140_1.dll",
            "msvcp140_1.dll",
        ),
        (
            "LunaTranslator_x64/files/runtime3.13-64/msvcp140_2.dll",
            "msvcp140_2.dll",
        ),
        (
            "LunaTranslator_x64/files/runtime3.13-64/vcruntime140.dll",
            "vcruntime140.dll",
        ),
        (
            "LunaTranslator_x64/files/runtime3.13-64/vcruntime140_1.dll",
            "vcruntime140_1.dll",
        ),
        ("LunaTranslator_x64/files/Magpie/", "Magpie/"),
        (
            "LunaTranslator_x64/LunaTranslator/defaultconfig/Magpie/config.json",
            "magpie-default.json",
        ),
    ],
    verify_files: &[
        "LunaHost64.dll",
        "LunaHook32.dll",
        "LunaHook64.dll",
        "LunaSubprocess32.exe",
        "LunaSubprocess64.exe",
        "Magpie/Magpie.Core.exe",
    ],
    marker: ".luna.sha256",
    version: Some(VERSION),
};

pub fn component_dir(local_data: &Path) -> PathBuf {
    local_data.join(format!("{DIRECTORY_PREFIX}{VERSION}"))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ComponentState {
    Missing,
    Current,
    UpdateAvailable,
    Reinstall,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ComponentStatus {
    pub state: ComponentState,
    installed_version: Option<String>,
    target_version: &'static str,
}

impl ComponentStatus {
    pub fn installed(&self) -> bool {
        self.state == ComponentState::Current
    }

    pub fn current() -> Self {
        Self::new(ComponentState::Current, Some(VERSION.to_owned()))
    }

    fn new(state: ComponentState, installed_version: Option<String>) -> Self {
        Self {
            state,
            installed_version,
            target_version: VERSION,
        }
    }
}

fn version_parts(version: &str) -> Option<[u32; 4]> {
    let mut parts = version.split('.').map(|part| part.parse().ok());
    let numbers = [
        parts.next()??,
        parts.next()??,
        parts.next()??,
        parts.next()??,
    ];
    parts.next().is_none().then_some(numbers)
}

#[cfg(windows)]
fn legacy_version(dir: &Path) -> Option<[u32; 4]> {
    use windows::Win32::Storage::FileSystem::{
        GetFileVersionInfoSizeW, GetFileVersionInfoW, VS_FIXEDFILEINFO, VerQueryValueW,
    };
    use windows::core::{HSTRING, w};

    fn file_version(path: &Path) -> Option<[u32; 4]> {
        let path = HSTRING::from(path.as_os_str());
        let size = unsafe { GetFileVersionInfoSizeW(&path, None) };
        if size == 0 {
            return None;
        }
        let mut data = vec![0_u8; size as usize];
        unsafe { GetFileVersionInfoW(&path, None, size, data.as_mut_ptr().cast()) }.ok()?;
        let mut value = std::ptr::null_mut();
        let mut len = 0;
        if !unsafe { VerQueryValueW(data.as_ptr().cast(), w!("\\"), &mut value, &mut len) }
            .as_bool()
            || value.is_null()
            || (len as usize) < std::mem::size_of::<VS_FIXEDFILEINFO>()
        {
            return None;
        }
        let info = unsafe { value.cast::<VS_FIXEDFILEINFO>().read_unaligned() };
        (info.dwSignature == 0xFEEF04BD).then_some([
            info.dwFileVersionMS >> 16,
            info.dwFileVersionMS & 0xFFFF,
            info.dwFileVersionLS >> 16,
            info.dwFileVersionLS & 0xFFFF,
        ])
    }

    if !install_valid(dir, LUNA_ARCHIVE.verify_files, LUNA_ARCHIVE.marker, None).unwrap_or(false) {
        return None;
    }
    let version = file_version(&dir.join(HOST_DLL))?;
    LUNA_ARCHIVE
        .verify_files
        .iter()
        .filter(|file| file.starts_with("Luna") && **file != HOST_DLL)
        .all(|file| file_version(&dir.join(file)) == Some(version))
        .then_some(version)
}

#[cfg(not(windows))]
fn legacy_version(_dir: &Path) -> Option<[u32; 4]> {
    None
}

pub fn detect(current: &Path) -> ComponentStatus {
    if LUNA_ARCHIVE.installed_sync(current) {
        return ComponentStatus::current();
    }
    let target_version = version_parts(VERSION);
    let current_version = legacy_version(current);
    if current_version.is_some() && current_version == target_version {
        return ComponentStatus::current();
    }
    let Some(parent) = current.parent() else {
        return ComponentStatus::new(ComponentState::Missing, None);
    };
    let has_components = |dir: &Path| {
        dir.join(LUNA_ARCHIVE.marker).is_file()
            || LUNA_ARCHIVE
                .verify_files
                .iter()
                .any(|file| dir.join(file).is_file())
    };
    let legacy = parent.join("luna");
    let mut found_components = has_components(current) || has_components(&legacy);
    let mut newest = current_version.max(legacy_version(&legacy));
    if let Ok(entries) = parent.read_dir() {
        for entry in entries.flatten() {
            let filename = entry.file_name();
            let Some(version) = filename
                .to_str()
                .and_then(|name| name.strip_prefix(DIRECTORY_PREFIX))
            else {
                continue;
            };
            let path = entry.path();
            if path == current
                || !entry.file_type().is_ok_and(|kind| kind.is_dir())
                || !has_components(&path)
            {
                continue;
            }
            found_components = true;
            if let Some(parts) = version_parts(version)
                && Some(parts) > newest
                && install_valid(
                    &path,
                    LUNA_ARCHIVE.verify_files,
                    LUNA_ARCHIVE.marker,
                    Some(version),
                )
                .unwrap_or(false)
            {
                newest = Some(parts);
            }
        }
    }
    let state = match (newest, target_version) {
        (Some(installed), Some(target)) if installed < target => ComponentState::UpdateAvailable,
        (Some(installed), Some(target)) if installed > target => ComponentState::Missing,
        _ if found_components => ComponentState::Reinstall,
        _ => ComponentState::Missing,
    };
    let installed_version =
        newest.map(|[major, minor, patch, build]| format!("{major}.{minor}.{patch}.{build}"));
    ComponentStatus::new(state, installed_version)
}

pub const HOST_DLL: &str = "LunaHost64.dll";

pub fn hook_dll(is_64bit: bool) -> &'static str {
    if is_64bit {
        "LunaHook64.dll"
    } else {
        "LunaHook32.dll"
    }
}

pub fn injector_exe(is_64bit: bool) -> &'static str {
    if is_64bit {
        "LunaSubprocess64.exe"
    } else {
        "LunaSubprocess32.exe"
    }
}

pub const MAGPIE_EXE: &str = "Magpie/Magpie.Core.exe";
pub const MAGPIE_DEFAULT_CONFIG: &str = "magpie-default.json";
