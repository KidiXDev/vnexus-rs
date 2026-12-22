use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

mod artwork;
mod client;
mod executable;
mod screenshot;
mod vdf;

pub use artwork::library_capsules;
pub use client::{ensure_running, is_app_running, launch, launch_environment};
pub use executable::detect_executable;
#[cfg(windows)]
pub use screenshot::take_screenshot;

const FULLY_INSTALLED: u32 = 4;

#[derive(Debug, Clone, PartialEq)]
pub struct SteamApp {
    pub app_id: u32,
    pub name: String,
    pub install_dir: PathBuf,
    pub size_on_disk: Option<u64>,
}

pub fn installed_apps(steam: &Path) -> Vec<SteamApp> {
    let mut seen = HashSet::new();
    library_folders(steam)
        .iter()
        .flat_map(|library| apps_in_library(library))
        .filter(|app| seen.insert(app.app_id))
        .collect()
}

pub fn install_dir(app_id: u32) -> Option<PathBuf> {
    installed_apps(&steam_path()?)
        .into_iter()
        .find(|app| app.app_id == app_id)
        .map(|app| app.install_dir)
}

pub fn library_folders(steam: &Path) -> Vec<PathBuf> {
    let listed = fs::read_to_string(steam.join("steamapps").join("libraryfolders.vdf"))
        .ok()
        .and_then(|text| vdf::parse(&text))
        .map(|root| {
            root.get("libraryfolders")
                .map(|folders| {
                    folders
                        .entries()
                        .iter()
                        .filter_map(|(_, folder)| folder.as_text().or_else(|| folder.text("path")))
                        .map(PathBuf::from)
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
        })
        .unwrap_or_default();
    let mut seen = HashSet::new();
    std::iter::once(steam.to_path_buf())
        .chain(listed)
        .filter(|path| seen.insert(path_key(path)))
        .collect()
}

fn apps_in_library(library: &Path) -> Vec<SteamApp> {
    let steamapps = library.join("steamapps");
    let Ok(entries) = fs::read_dir(&steamapps) else {
        log::debug!("skipping unreadable Steam library {}", library.display());
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|entry| {
            let name = entry.file_name().to_string_lossy().to_lowercase();
            name.starts_with("appmanifest_") && name.ends_with(".acf")
        })
        .filter_map(|entry| fs::read_to_string(entry.path()).ok())
        .filter_map(|text| parse_manifest(&text, &steamapps))
        .collect()
}

fn parse_manifest(text: &str, steamapps: &Path) -> Option<SteamApp> {
    let root = vdf::parse(text)?;
    let state = root.get("AppState")?;
    let flags: u32 = state.text("StateFlags")?.parse().ok()?;
    let install_dir = state
        .text("installdir")
        .filter(|dir| !dir.trim().is_empty())?;
    let install_dir = steamapps.join("common").join(install_dir);
    if flags & FULLY_INSTALLED == 0 || !install_dir.is_dir() {
        return None;
    }
    Some(SteamApp {
        app_id: state.text("appid")?.parse().ok().filter(|id| *id > 0)?,
        name: state.text("name").unwrap_or_default().trim().to_owned(),
        install_dir,
        size_on_disk: state.text("SizeOnDisk").and_then(|size| size.parse().ok()),
    })
}

fn path_key(path: &Path) -> String {
    path.to_string_lossy()
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_lowercase()
}

pub fn steam_path() -> Option<PathBuf> {
    client::steam_path_value()
        .map(PathBuf::from)
        .filter(|path| path.is_dir())
}

#[cfg(test)]
mod tests;
