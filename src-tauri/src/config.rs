use crate::error::{AppError, AppResult};
use crate::models::{
    AppConfig, ExplicitLevel, FilteredContent, GameSort, LibraryFilter, SortDirection,
    SpoilerLevel, ViewMode, ViolenceLevel,
};
use flate2::{Compression, read::GzDecoder, write::GzEncoder};
use serde_json::Value;
use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

const CONFIG_VERSION: u32 = 1;
const MAX_CONFIG_BYTES: u64 = 1024 * 1024;

#[derive(Clone, Debug)]
pub struct ConfigStore {
    path: PathBuf,
    writes: Arc<Mutex<()>>,
}

#[derive(Debug)]
pub struct ConfigLoad {
    pub config: AppConfig,
    pub warning: Option<String>,
}

impl ConfigStore {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            writes: Arc::new(Mutex::new(())),
        }
    }

    pub fn load(&self) -> AppResult<ConfigLoad> {
        if !self.path.exists() {
            return Ok(ConfigLoad {
                config: AppConfig::default(),
                warning: None,
            });
        }
        match read_config(&self.path) {
            Ok(config) => Ok(ConfigLoad {
                config,
                warning: None,
            }),
            Err(primary_error) => {
                let backup = self.backup_path();
                match read_config(&backup) {
                    Ok(config) => Ok(ConfigLoad {
                        config,
                        warning: Some(
                            "The configuration was corrupt, so VNexus recovered its backup.".into(),
                        ),
                    }),
                    Err(_) => {
                        log::error!("configuration and backup are invalid: {primary_error}");
                        Ok(ConfigLoad {
                            config: AppConfig::default(),
                            warning: Some("The configuration could not be read. Defaults are in use and the damaged files were preserved.".into()),
                        })
                    }
                }
            }
        }
    }

    pub fn save(&self, mut config: AppConfig) -> AppResult<AppConfig> {
        let _guard = self
            .writes
            .lock()
            .map_err(|_| AppError::new("io", "The configuration write lock is unavailable"))?;
        if config.schema_version > CONFIG_VERSION {
            return Err(AppError::new(
                "config_newer_version",
                "This configuration belongs to a newer VNexus version",
            ));
        }
        if on_disk_schema(&self.path).is_some_and(|version| version > CONFIG_VERSION as u64) {
            return Err(AppError::new(
                "config_newer_version",
                "The on-disk configuration belongs to a newer VNexus version",
            ));
        }
        config.schema_version = CONFIG_VERSION;
        normalize(&mut config);
        let json = serde_json::to_vec(&config)
            .map_err(|_| AppError::new("io", "The configuration could not be serialized"))?;
        let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(&json)?;
        let bytes = encoder.finish()?;
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let temporary = self.path.with_extension("vnxcfg.tmp");
        {
            let mut file = File::create(&temporary)?;
            file.write_all(&bytes)?;
            file.sync_all()?;
        }
        if let Err(error) = replace(&self.path, &temporary, &self.backup_path()) {
            let _ = std::fs::remove_file(temporary);
            return Err(error);
        }
        Ok(config)
    }

    pub(crate) fn import_legacy(&self, values: HashMap<String, Value>) -> AppResult<()> {
        let mut config = self.load()?.config;
        if let Some(value) = values.get("discordRpc").and_then(Value::as_bool) {
            config.discord_rpc = value;
        }
        config.vndb_content.explicit = match values.get("explicitContent").and_then(Value::as_i64) {
            Some(0) => ExplicitLevel::Safe,
            Some(1) => ExplicitLevel::Suggestive,
            _ => ExplicitLevel::Explicit,
        };
        config.vndb_content.violence = match values.get("violenceContent").and_then(Value::as_i64) {
            Some(0) => ViolenceLevel::Safe,
            Some(2) => ViolenceLevel::Graphic,
            _ => ViolenceLevel::Mild,
        };
        config.vndb_content.filtered = match values.get("contentFilter").and_then(Value::as_i64) {
            Some(0) => FilteredContent::Hide,
            _ => FilteredContent::Show,
        };
        config.vndb_content.spoiler = match values.get("spoilerLevel").and_then(Value::as_i64) {
            Some(1) => SpoilerLevel::Minor,
            Some(2) => SpoilerLevel::Major,
            _ => SpoilerLevel::None,
        };
        config.library_view.mode = match values.get("viewMode").and_then(Value::as_str) {
            Some("list") => ViewMode::List,
            _ => ViewMode::Grid,
        };
        if let Some(value) = values
            .get("gridSize")
            .and_then(Value::as_u64)
            .and_then(|value| u16::try_from(value).ok())
        {
            config.library_view.grid_size = value;
        }
        config.library_view.sort = match values.get("sortBy").and_then(Value::as_str) {
            Some("title") => GameSort::Title,
            Some("playtime") => GameSort::Playtime,
            Some("dateAdded") => GameSort::DateAdded,
            Some("releaseDate") => GameSort::ReleaseDate,
            _ => GameSort::LastPlayed,
        };
        config.library_view.direction = match values.get("sortDirection").and_then(Value::as_str) {
            Some("asc") => SortDirection::Asc,
            _ => SortDirection::Desc,
        };
        config.library_view.filter = match values.get("filterBy").and_then(Value::as_str) {
            Some("recent") => LibraryFilter::Recent,
            Some("favorites" | "favorite") => LibraryFilter::Favorite,
            Some("highPlaytime") => LibraryFilter::HighPlaytime,
            _ => LibraryFilter::All,
        };
        if let Some(position) = values.get("windowPosition").and_then(Value::as_object) {
            config.window.x = legacy_i32(position.get("x"));
            config.window.y = legacy_i32(position.get("y"));
        }
        if let Some(size) = values.get("windowSize").and_then(Value::as_object) {
            if let Some(width) = legacy_u32(size.get("width")) {
                config.window.width = width;
            }
            if let Some(height) = legacy_u32(size.get("height")) {
                config.window.height = height;
            }
        }
        if let Some(maximized) = values.get("windowMaximized").and_then(Value::as_bool) {
            config.window.maximized = maximized;
        }
        self.save(config)?;
        Ok(())
    }

    fn backup_path(&self) -> PathBuf {
        self.path.with_extension("vnxcfg.bak")
    }
}

fn legacy_i32(value: Option<&Value>) -> Option<i32> {
    value
        .and_then(Value::as_i64)
        .and_then(|value| i32::try_from(value).ok())
}

fn legacy_u32(value: Option<&Value>) -> Option<u32> {
    value
        .and_then(Value::as_u64)
        .and_then(|value| u32::try_from(value).ok())
}

fn read_config(path: &Path) -> Result<AppConfig, String> {
    let bytes = read_bytes(path)?;
    let mut config: AppConfig =
        serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
    if config.schema_version > CONFIG_VERSION {
        return Err("configuration schema is newer than this application".into());
    }
    if config.schema_version == 0 {
        return Err("configuration schema is invalid".into());
    }
    normalize(&mut config);
    Ok(config)
}

fn read_bytes(path: &Path) -> Result<Vec<u8>, String> {
    let file = File::open(path).map_err(|error| error.to_string())?;
    let mut bytes = Vec::new();
    GzDecoder::new(file)
        .take(MAX_CONFIG_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    if bytes.len() as u64 > MAX_CONFIG_BYTES {
        return Err("decompressed configuration exceeds 1 MiB".into());
    }
    Ok(bytes)
}

fn on_disk_schema(path: &Path) -> Option<u64> {
    let bytes = read_bytes(path).ok()?;
    serde_json::from_slice::<Value>(&bytes)
        .ok()?
        .get("schemaVersion")?
        .as_u64()
}

fn normalize(config: &mut AppConfig) {
    config.library_view.grid_size = config.library_view.grid_size.clamp(100, 300);
    config.window.width = config.window.width.clamp(800, 7680);
    config.window.height = config.window.height.clamp(450, 4320);
    config.translator.normalize();
}

#[cfg(windows)]
fn replace(target: &Path, temporary: &Path, backup: &Path) -> AppResult<()> {
    if !target.exists() {
        std::fs::rename(temporary, target)?;
        return Ok(());
    }
    let _ = std::fs::remove_file(backup);
    use std::os::windows::ffi::OsStrExt;
    use windows::Win32::Storage::FileSystem::{REPLACE_FILE_FLAGS, ReplaceFileW};
    use windows::core::PCWSTR;
    let wide = |path: &Path| {
        path.as_os_str()
            .encode_wide()
            .chain(Some(0))
            .collect::<Vec<_>>()
    };
    let target_wide = wide(target);
    let temporary_wide = wide(temporary);
    let backup_wide = wide(backup);
    unsafe {
        ReplaceFileW(
            PCWSTR::from_raw(target_wide.as_ptr()),
            PCWSTR::from_raw(temporary_wide.as_ptr()),
            PCWSTR::from_raw(backup_wide.as_ptr()),
            REPLACE_FILE_FLAGS(0),
            None,
            None,
        )
    }
    .map_err(|error| {
        let _ = std::fs::remove_file(temporary);
        log::error!("atomic config replacement failed: {error}");
        AppError::new("io", "The configuration could not be replaced")
    })
}

#[cfg(not(windows))]
fn replace(target: &Path, temporary: &Path, backup: &Path) -> AppResult<()> {
    if target.exists() {
        std::fs::copy(target, backup)?;
    }
    std::fs::rename(temporary, target)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    fn write_value(path: &Path, value: &Value) {
        let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
        encoder
            .write_all(&serde_json::to_vec(value).unwrap())
            .unwrap();
        std::fs::write(path, encoder.finish().unwrap()).unwrap();
    }

    #[test]
    fn config_is_compressed_and_round_trips() {
        let path = std::env::temp_dir().join(format!("vnexus-config-{}.vnxcfg", Uuid::new_v4()));
        let store = ConfigStore::new(&path);
        let saved = store.save(AppConfig::default()).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        assert!(
            !bytes
                .windows(b"discordRpc".len())
                .any(|window| window == b"discordRpc")
        );
        assert_eq!(store.load().unwrap().config.discord_rpc, saved.discord_rpc);
    }

    #[test]
    fn cloned_stores_serialize_writes() {
        let path = std::env::temp_dir().join(format!("vnexus-config-{}.vnxcfg", Uuid::new_v4()));
        let store = ConfigStore::new(path);
        let threads = (0..6)
            .map(|index| {
                let store = store.clone();
                std::thread::spawn(move || {
                    for offset in 0..8 {
                        let mut config = AppConfig::default();
                        config.library_view.grid_size = 100 + index * 8 + offset;
                        store.save(config).unwrap();
                    }
                })
            })
            .collect::<Vec<_>>();
        for thread in threads {
            thread.join().unwrap();
        }
        assert!(store.load().unwrap().warning.is_none());
    }

    #[test]
    fn configs_saved_before_the_fps_setting_still_load() {
        let mut saved = serde_json::to_value(AppConfig::default()).unwrap();
        saved.as_object_mut().unwrap().remove("showFpsCounter");
        let config: AppConfig = serde_json::from_value(saved).unwrap();
        assert!(!config.show_fps_counter);
    }

    #[test]
    fn configs_saved_before_the_translator_still_load() {
        let mut saved = serde_json::to_value(AppConfig::default()).unwrap();
        saved.as_object_mut().unwrap().remove("translator");
        let config: AppConfig = serde_json::from_value(saved).unwrap();
        assert_eq!(config.translator.target_lang, "en");
        assert_eq!(config.translator.processors.len(), 17);
    }

    #[test]
    fn translator_processors_are_completed_and_deduplicated() {
        let mut config = AppConfig::default();
        let first = config.translator.processors[0].clone();
        config.translator.processors = vec![first.clone(), first];
        normalize(&mut config);
        assert_eq!(config.translator.processors.len(), 17);
        assert!(config.translator.processors[0].enabled);
    }

    #[test]
    fn recovered_backup_cannot_overwrite_newer_primary() {
        let path = std::env::temp_dir().join(format!("vnexus-config-{}.vnxcfg", Uuid::new_v4()));
        let store = ConfigStore::new(&path);
        store.save(AppConfig::default()).unwrap();
        let second = AppConfig {
            discord_rpc: false,
            ..AppConfig::default()
        };
        store.save(second).unwrap();
        let mut newer = serde_json::to_value(AppConfig::default()).unwrap();
        newer["schemaVersion"] = Value::from(CONFIG_VERSION + 1);
        write_value(&path, &newer);
        let newer_bytes = std::fs::read(&path).unwrap();
        let recovered = store.load().unwrap();
        assert!(recovered.warning.is_some());
        let error = store.save(recovered.config).unwrap_err();
        assert_eq!(error.code, "config_newer_version");
        assert_eq!(std::fs::read(path).unwrap(), newer_bytes);
    }
}
