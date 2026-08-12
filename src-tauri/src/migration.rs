use crate::assets::{AssetPromotion, AssetStore};
use crate::config::ConfigStore;
use crate::db::{Database, ImportResult, VndbCacheRecord};
use crate::error::{AppError, AppResult};
use crate::library::{parse_size, stable_uuid};
use crate::models::{
    GameDetail, LegacyMigrationPreview, TransferProgress, TransferReport, TransferWarning,
    VndbCharacter, VndbExternalLink, VndbImage, VndbOverview, VndbScreenshot, VndbTrait,
    VndbVoiceActor,
};
use aes::Aes256;
use cbc::cipher::{BlockDecryptMut, KeyIvInit, block_padding::Pkcs7};
use rusqlite::{Connection, MAIN_DB, OptionalExtension};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::io::Cursor;
use std::path::{Path, PathBuf};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};
use uuid::Uuid;

type Aes256Cbc = cbc::Decryptor<Aes256>;

#[derive(Clone, Debug)]
pub struct LegacyPaths {
    pub library: PathBuf,
    pub library_key: PathBuf,
    pub covers: PathBuf,
    pub settings: PathBuf,
    pub settings_key: PathBuf,
}

pub(crate) struct LegacyMapped {
    pub game: GameDetail,
    pub overview: Option<VndbOverview>,
    pub screenshots: Option<Vec<VndbScreenshot>>,
    pub characters: Option<Vec<VndbCharacter>>,
    pub warnings: Vec<TransferWarning>,
}

impl LegacyPaths {
    pub fn from_root(root: impl Into<PathBuf>) -> Self {
        let root = root.into();
        Self {
            library: root.join("library").join("data.vnxlib"),
            library_key: root.join("library").join(".keys").join("data.key"),
            covers: root.join("library").join("asset").join("cover"),
            settings: root.join("vnexus.vnxs"),
            settings_key: root.join(".keys").join("vnexus.key"),
        }
    }

    pub fn detected(&self) -> bool {
        self.library.is_file() && self.library_key.is_file()
    }
}

pub fn legacy_fingerprint(paths: &LegacyPaths) -> AppResult<Option<String>> {
    if !paths.detected() {
        return Ok(None);
    }
    Ok(Some(read_sources(paths)?.fingerprint))
}

pub fn detect_legacy(
    paths: &LegacyPaths,
    db: &Database,
    dismissed: bool,
) -> AppResult<LegacyMigrationPreview> {
    if !paths.detected() {
        return Ok(LegacyMigrationPreview {
            dismissed,
            ..Default::default()
        });
    }
    let source = read_sources(paths)?;
    let completed = db.migration_completed(&source.fingerprint)?;
    let result = decode_store(&source.library, &source.library_key, "library")
        .and_then(|values| {
            values
                .get("games")
                .cloned()
                .ok_or_else(|| migration_error("The legacy library has no games row"))
        })
        .and_then(|games| {
            games
                .as_array()
                .cloned()
                .ok_or_else(|| migration_error("The legacy games row is not an array"))
        });
    Ok(match result {
        Ok(games) => LegacyMigrationPreview {
            detected: true,
            source: Some(paths.library.to_string_lossy().into_owned()),
            game_count: Some(games.len() as u64),
            completed,
            dismissed,
            error: None,
        },
        Err(error) => LegacyMigrationPreview {
            detected: true,
            source: Some(paths.library.to_string_lossy().into_owned()),
            completed,
            dismissed,
            error: Some(error.message),
            ..Default::default()
        },
    })
}

pub fn migrate_legacy_with_progress(
    paths: &LegacyPaths,
    db: &Database,
    assets: &AssetStore,
    config: &ConfigStore,
    mut progress: impl FnMut(TransferProgress) -> AppResult<()>,
) -> AppResult<TransferReport> {
    if !paths.detected() {
        return Err(AppError::not_found("Legacy library"));
    }
    if another_vnexus_running()? {
        return Err(AppError::new(
            "migration_in_use",
            "Close the Electron VNexus application before migrating",
        ));
    }
    let source = read_sources(paths)?;
    let completed = db.migration_completed(&source.fingerprint)?;
    let mut report = TransferReport::default();
    if completed || !db.migration_library_completed(&source.fingerprint)? {
        let stores = decode_store(&source.library, &source.library_key, "library")?;
        let games = stores
            .get("games")
            .and_then(Value::as_array)
            .ok_or_else(|| migration_error("The legacy games row is missing or invalid"))?;
        if games.len() > 10_000 {
            return Err(migration_error(
                "The legacy library contains more than 10,000 games",
            ));
        }
        let staging_root = assets.root().join(format!(".migration-{}", Uuid::new_v4()));
        let staging = AssetStore::new(&staging_root, reqwest::Client::new())?;
        let mut promotion = AssetPromotion::new(staging_root, assets.root().to_owned());
        let mut mapped = Vec::new();
        let mut seen = HashSet::new();
        for (index, value) in games.iter().enumerate() {
            progress(TransferProgress {
                phase: "read".into(),
                completed: index as u64,
                total: games.len() as u64,
            })?;
            let mut adjusted = value.clone();
            let duplicate = adjusted
                .as_object()
                .and_then(|object| text(object, "identifier_id"))
                .filter(|id| Uuid::parse_str(id).is_ok() && seen.contains(id));
            if let Some(old) = duplicate {
                if let Some(object) = adjusted.as_object_mut() {
                    object.insert(
                        "identifier_id".into(),
                        Value::String(stable_uuid(&source.fingerprint, index, "duplicate")),
                    );
                }
                report.warnings.push(warning(
                    "record",
                    format!("Duplicate ID {old} was replaced"),
                ));
            }
            match map_legacy_value(
                &adjusted,
                index,
                &source.fingerprint,
                &paths.covers,
                &staging,
            ) {
                Ok(mut item) => {
                    seen.insert(item.game.id.clone());
                    report.warnings.append(&mut item.warnings);
                    mapped.push(item);
                }
                Err(error) => report.warnings.push(warning(
                    "record",
                    format!("Game {} was skipped: {}", index + 1, error.message),
                )),
            }
        }
        if source.fingerprint != read_sources(paths)?.fingerprint {
            return Err(migration_error(
                "The Electron library changed during migration; close Electron and retry",
            ));
        }
        let existing = db
            .all_games()?
            .into_iter()
            .map(|game| (game.id, game.cover_original.is_some()))
            .collect::<HashMap<_, _>>();
        mapped.retain(|item| match existing.get(&item.game.id) {
            None => true,
            Some(false) if item.game.cover_original.is_some() => true,
            Some(_) => {
                report.skipped += 1;
                false
            }
        });
        if completed && mapped.is_empty() {
            return Ok(report);
        }
        for item in &mut mapped {
            promotion.promote(&item.game.id)?;
            promotion.rewrite_paths(&mut item.game)?;
        }
        let details = mapped
            .iter()
            .map(|item| item.game.clone())
            .collect::<Vec<_>>();
        let cache = mapped
            .iter()
            .flat_map(cache_records)
            .collect::<AppResult<Vec<_>>>()?;
        progress(TransferProgress {
            phase: "library".into(),
            completed: details.len() as u64,
            total: details.len() as u64,
        })?;
        let results = db.commit_migration(&details, &cache, &source.fingerprint, &paths.library)?;
        for result in results {
            match result {
                ImportResult::Imported => report.imported += 1,
                ImportResult::Replaced => report.replaced += 1,
                ImportResult::Skipped => report.skipped += 1,
            }
        }
        promotion.commit();
        if completed {
            db.finish_migration(&source.fingerprint)?;
            return Ok(report);
        }
    }
    match (source.settings.as_ref(), source.settings_key.as_ref()) {
        (Some(settings), Some(key)) => {
            match decode_store(settings, key, "settings")
                .and_then(|values| config.import_legacy(values))
            {
                Ok(()) => db.finish_migration(&source.fingerprint)?,
                Err(error) => report.warnings.push(warning("config", error.message)),
            }
        }
        (None, None) => db.finish_migration(&source.fingerprint)?,
        _ => report.warnings.push(warning(
            "config",
            "The legacy settings file or key is missing; library migration succeeded".into(),
        )),
    }
    Ok(report)
}

struct LegacySource {
    library: Vec<u8>,
    library_key: Vec<u8>,
    settings: Option<Vec<u8>>,
    settings_key: Option<Vec<u8>>,
    fingerprint: String,
}

fn cache_records(item: &LegacyMapped) -> Vec<AppResult<VndbCacheRecord>> {
    let mut records = Vec::new();
    if let Some(value) = item.overview.as_ref() {
        records.push(cache_record(item, "overview", value));
    }
    if let Some(value) = item.screenshots.as_ref() {
        records.push(cache_record(item, "screenshots", value));
    }
    if let Some(value) = item.characters.as_ref() {
        records.push(cache_record(item, "characters", value));
    }
    records
}

fn cache_record<T: serde::Serialize>(
    item: &LegacyMapped,
    section: &str,
    value: &T,
) -> AppResult<VndbCacheRecord> {
    Ok(VndbCacheRecord {
        game_id: item.game.id.clone(),
        section: section.into(),
        value: serde_json::to_value(value)
            .map_err(|_| migration_error("Legacy VNDB cache could not be normalized"))?,
        fetched_at: item.game.updated_at,
    })
}

#[cfg(windows)]
fn another_vnexus_running() -> AppResult<bool> {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
        TH32CS_SNAPPROCESS,
    };
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }
        .map_err(|_| AppError::new("io", "Could not inspect running applications"))?;
    let mut entry = PROCESSENTRY32W {
        dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    let current = std::process::id();
    let mut found = false;
    if unsafe { Process32FirstW(snapshot, &mut entry) }.is_ok() {
        loop {
            let end = entry
                .szExeFile
                .iter()
                .position(|value| *value == 0)
                .unwrap_or(entry.szExeFile.len());
            let name = String::from_utf16_lossy(&entry.szExeFile[..end]);
            if entry.th32ProcessID != current && name.eq_ignore_ascii_case("VNexus.exe") {
                found = true;
                break;
            }
            if unsafe { Process32NextW(snapshot, &mut entry) }.is_err() {
                break;
            }
        }
    }
    let _ = unsafe { CloseHandle(snapshot) };
    Ok(found)
}

#[cfg(not(windows))]
fn another_vnexus_running() -> AppResult<bool> {
    Ok(false)
}

fn read_sources(paths: &LegacyPaths) -> AppResult<LegacySource> {
    let library = std::fs::read(&paths.library)?;
    let library_key = std::fs::read(&paths.library_key)?;
    let settings = paths
        .settings
        .is_file()
        .then(|| std::fs::read(&paths.settings))
        .transpose()?;
    let settings_key = paths
        .settings_key
        .is_file()
        .then(|| std::fs::read(&paths.settings_key))
        .transpose()?;
    let mut hash = Sha256::new();
    for bytes in [&library[..], &library_key[..]] {
        hash.update((bytes.len() as u64).to_le_bytes());
        hash.update(bytes);
    }
    if let Some(bytes) = settings.as_ref() {
        hash.update((bytes.len() as u64).to_le_bytes());
        hash.update(bytes);
    }
    if let Some(bytes) = settings_key.as_ref() {
        hash.update((bytes.len() as u64).to_le_bytes());
        hash.update(bytes);
    }
    Ok(LegacySource {
        library,
        library_key,
        settings,
        settings_key,
        fingerprint: hex::encode(hash.finalize()),
    })
}

fn decode_store(
    encrypted: &[u8],
    key_bytes: &[u8],
    table: &str,
) -> AppResult<HashMap<String, Value>> {
    if encrypted.len() < 32 || !(encrypted.len() - 16).is_multiple_of(16) {
        return Err(migration_error(
            "The encrypted legacy database has an invalid length",
        ));
    }
    let key_text = std::str::from_utf8(key_bytes)
        .map_err(|_| migration_error("The legacy key is not UTF-8"))?
        .trim();
    let key =
        hex::decode(key_text).map_err(|_| migration_error("The legacy key is not hexadecimal"))?;
    if key.len() != 32 {
        return Err(migration_error("The legacy key must contain 32 bytes"));
    }
    let mut decrypted = encrypted[16..].to_vec();
    let length = Aes256Cbc::new_from_slices(&key, &encrypted[..16])
        .map_err(|_| migration_error("The legacy key or IV is invalid"))?
        .decrypt_padded_mut::<Pkcs7>(&mut decrypted)
        .map_err(|_| migration_error("The legacy database could not be decrypted"))?
        .len();
    decrypted.truncate(length);
    if !decrypted.starts_with(b"SQLite format 3\0") {
        return Err(migration_error("The decrypted legacy file is not SQLite"));
    }
    let mut connection = Connection::open_in_memory()?;
    let size = decrypted.len();
    connection.deserialize_read_exact(MAIN_DB, Cursor::new(decrypted), size, true)?;
    let check: String = connection.query_row("PRAGMA quick_check", [], |row| row.get(0))?;
    if check != "ok" {
        return Err(migration_error(
            "The legacy database failed its integrity check",
        ));
    }
    let exists = connection
        .query_row(
            "SELECT 1 FROM sqlite_master WHERE type='table' AND name=?1",
            [table],
            |_| Ok(()),
        )
        .optional()?
        .is_some();
    if !exists {
        return Err(migration_error("The expected legacy table is missing"));
    }
    let mut statement = connection.prepare(&format!("SELECT key,value FROM \"{table}\""))?;
    let rows = statement.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;
    let mut result = HashMap::new();
    for row in rows {
        let (key, text) = row?;
        let value = serde_json::from_str(&text)
            .map_err(|_| migration_error("A legacy store value contains invalid JSON"))?;
        result.insert(key, value);
    }
    Ok(result)
}

pub(crate) fn map_legacy_value(
    value: &Value,
    index: usize,
    seed: &str,
    cover_root: &Path,
    assets: &AssetStore,
) -> AppResult<LegacyMapped> {
    let cover = legacy_cover_name(value).and_then(|name| {
        std::fs::read(cover_root.join(&name))
            .ok()
            .filter(|bytes| bytes.len() <= 32 * 1024 * 1024)
            .map(|bytes| (name, bytes))
    });
    map_legacy_value_bytes(
        value,
        index,
        seed,
        cover
            .as_ref()
            .map(|(name, bytes)| (name.as_str(), bytes.as_slice())),
        assets,
    )
}

pub(crate) fn map_legacy_value_bytes(
    value: &Value,
    index: usize,
    seed: &str,
    cover: Option<(&str, &[u8])>,
    assets: &AssetStore,
) -> AppResult<LegacyMapped> {
    let object = value
        .as_object()
        .ok_or_else(|| migration_error("The game record is not an object"))?;
    let title = text(object, "title")
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| migration_error("Title is missing"))?;
    let legacy_id = text(object, "identifier_id").unwrap_or_default();
    let (id, replaced_id) = match Uuid::parse_str(&legacy_id) {
        Ok(id) => (id.to_string(), false),
        Err(_) => (stable_uuid(seed, index, "invalid"), true),
    };
    let now = OffsetDateTime::now_utc().unix_timestamp();
    let mut warnings = Vec::new();
    if replaced_id {
        warnings.push(warning(
            "record",
            format!("{title}: invalid UUID was replaced"),
        ));
    }
    let vndb_id = text(object, "id").filter(|id| crate::library::valid_vndb_id(id));
    let date_added_at = timestamp(object.get("dateAdded")).unwrap_or(now);
    let updated_at = timestamp(object.get("dateModified")).unwrap_or(date_added_at);
    let cover_source = text(object, "originalCoverPath").filter(|value| !value.is_empty());
    let vndb_cover = image(object.get("image")).map(|image| image.url);
    let cover_provenance = match cover_source.as_deref() {
        None => "none",
        Some(source)
            if vndb_cover.as_deref() == Some(source)
                || source.starts_with("https://t.vndb.org/") =>
        {
            "vndb"
        }
        Some(_) => "custom",
    };
    let mut game = GameDetail {
        id: id.clone(),
        vndb_id: vndb_id.clone(),
        title: title.clone(),
        alternate_title: text(object, "alttitle"),
        developer: text(object, "developer")
            .unwrap_or_else(|| first_name(object.get("developers")).unwrap_or_default()),
        description: text(object, "description").unwrap_or_default(),
        release_date: text(object, "releaseDate").or_else(|| text(object, "released")),
        executable_path: text(object, "executablePath").filter(|path| !path.is_empty()),
        launch_arguments: strings(object.get("launchArguments")),
        launch_in_japanese: boolean(object.get("launchInJapanese")),
        custom_tags: strings(object.get("platform_tags")),
        remote_tags: names(object.get("tags")),
        platforms: strings(object.get("platforms")),
        rating: number(object.get("rating"))
            .or_else(|| number(object.get("average")))
            .map(|v| v as f32),
        cover_source,
        cover_provenance: cover_provenance.into(),
        cover_original: None,
        cover_320: None,
        cover_640: None,
        favorite: boolean(object.get("isFavorite")),
        discord_disabled: boolean(object.get("disableDiscordRpc")),
        discord_hide_cover: boolean(object.get("hideCoverInDiscord")),
        playtime_seconds: number(object.get("playtime")).unwrap_or(0.0).max(0.0) as u64,
        last_played_at: timestamp(object.get("lastPlayed")),
        date_added_at,
        updated_at,
        install_size_bytes: text(object, "size").and_then(|value| parse_size(&value)),
        running: false,
    };
    if let Some(name) = legacy_cover_name(value) {
        match cover.filter(|(cover_name, _)| *cover_name == name) {
            Some((_, bytes)) => {
                match assets.store_bytes(&id, game.cover_source.as_deref().unwrap_or(&name), bytes)
                {
                    Ok(cover) => {
                        game.cover_original = Some(cover.original);
                        game.cover_320 = Some(cover.cover_320);
                        game.cover_640 = Some(cover.cover_640);
                    }
                    Err(error) => {
                        warnings.push(warning("cover", format!("{title}: {}", error.message)))
                    }
                }
            }
            None => warnings.push(warning(
                "cover",
                format!("{title}: legacy cover was unavailable"),
            )),
        }
    }
    let overview = vndb_id
        .as_ref()
        .map(|vndb_id| overview(object, vndb_id, &game));
    let screenshots = screenshots(object.get("screenshots"));
    let characters = characters(object.get("characters"));
    Ok(LegacyMapped {
        game,
        overview,
        screenshots: (!screenshots.is_empty()).then_some(screenshots),
        characters: (!characters.is_empty()).then_some(characters),
        warnings,
    })
}

pub(crate) fn legacy_cover_name(value: &Value) -> Option<String> {
    value
        .as_object()
        .and_then(|object| text(object, "cover"))
        .and_then(|path| {
            Path::new(&path)
                .file_name()
                .and_then(|name| name.to_str())
                .map(str::to_owned)
        })
}

fn overview(object: &Map<String, Value>, vndb_id: &str, game: &GameDetail) -> VndbOverview {
    VndbOverview {
        vndb_id: vndb_id.into(),
        title: game.title.clone(),
        alternate_title: game.alternate_title.clone(),
        description: game.description.clone(),
        released: game.release_date.clone(),
        rating: game.rating,
        developers: names(object.get("developers")),
        platforms: game.platforms.clone(),
        tags: game.remote_tags.clone(),
        image: image(object.get("image")),
        external_links: object
            .get("extlinks")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|value| {
                let object = value.as_object()?;
                Some(VndbExternalLink {
                    label: text(object, "label").unwrap_or_else(|| "External link".into()),
                    url: text(object, "url")?,
                })
            })
            .collect(),
    }
}

fn screenshots(value: Option<&Value>) -> Vec<VndbScreenshot> {
    value
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|value| image(Some(value)).map(|image| VndbScreenshot { image }))
        .collect()
}

fn characters(value: Option<&Value>) -> Vec<VndbCharacter> {
    value
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|value| {
            let object = value.as_object()?;
            let vndb_id = text(object, "id")?;
            let traits = object
                .get("traits")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|value| {
                    let object = value.as_object()?;
                    Some(VndbTrait {
                        id: text(object, "id")?,
                        name: text(object, "name")?,
                        group_name: text(object, "group_name"),
                        spoiler: integer(object.get("spoiler")).unwrap_or(0).clamp(0, 2) as u8,
                    })
                })
                .collect();
            let voice_actors = object
                .get("vas")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|value| {
                    let object = value.as_object()?;
                    Some(VndbVoiceActor {
                        staff_id: text(object, "id").unwrap_or_default(),
                        name: text(object, "name")?,
                        note: text(object, "note"),
                    })
                })
                .collect();
            let measurements = ["bust", "waist", "hips"]
                .iter()
                .map(|key| integer(object.get(*key)).map(|v| v as u16))
                .collect::<Option<Vec<_>>>();
            Some(VndbCharacter {
                vndb_id,
                name: text(object, "name")?,
                original_name: text(object, "original"),
                description: text(object, "description").unwrap_or_default(),
                image: image(object.get("image")),
                role: object
                    .get("vns")
                    .and_then(Value::as_array)
                    .and_then(|vns| vns.first())
                    .and_then(Value::as_object)
                    .and_then(|vn| text(vn, "role"))
                    .unwrap_or_else(|| "unknown".into()),
                spoiler: integer(object.get("spoiler")).unwrap_or(0).clamp(0, 2) as u8,
                sex: text(object, "sex"),
                gender: text(object, "gender"),
                age: integer(object.get("age")).and_then(|v| u16::try_from(v).ok()),
                birthday: object
                    .get("birthday")
                    .and_then(Value::as_array)
                    .map(|values| {
                        values
                            .iter()
                            .filter_map(|value| value.as_u64().and_then(|v| u8::try_from(v).ok()))
                            .collect()
                    }),
                height: integer(object.get("height")).and_then(|v| u16::try_from(v).ok()),
                weight: integer(object.get("weight")).and_then(|v| u16::try_from(v).ok()),
                blood_type: text(object, "blood_type"),
                measurements,
                traits,
                voice_actors,
            })
        })
        .collect()
}

fn image(value: Option<&Value>) -> Option<VndbImage> {
    let object = value?.as_object()?;
    let dimensions = object.get("dims").and_then(Value::as_array);
    Some(VndbImage {
        url: text(object, "url")?,
        thumbnail_url: text(object, "thumbnail"),
        width: dimensions
            .and_then(|values| values.first())
            .and_then(Value::as_u64)
            .and_then(|v| u32::try_from(v).ok()),
        height: dimensions
            .and_then(|values| values.get(1))
            .and_then(Value::as_u64)
            .and_then(|v| u32::try_from(v).ok()),
        sexual: number(object.get("sexual")).unwrap_or(0.0) as f32,
        violence: number(object.get("violence")).unwrap_or(0.0) as f32,
    })
}

fn text(object: &Map<String, Value>, key: &str) -> Option<String> {
    object
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(str::to_owned)
}
fn boolean(value: Option<&Value>) -> bool {
    value.and_then(Value::as_bool).unwrap_or(false)
}
fn number(value: Option<&Value>) -> Option<f64> {
    value.and_then(|value| value.as_f64().or_else(|| value.as_str()?.parse().ok()))
}
fn integer(value: Option<&Value>) -> Option<i64> {
    value.and_then(|value| value.as_i64().or_else(|| value.as_str()?.parse().ok()))
}
fn strings(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}
fn names(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|value| {
            value
                .as_str()
                .map(str::to_owned)
                .or_else(|| value.as_object().and_then(|object| text(object, "name")))
        })
        .collect()
}
fn first_name(value: Option<&Value>) -> Option<String> {
    names(value).into_iter().next()
}
fn timestamp(value: Option<&Value>) -> Option<i64> {
    value.and_then(|value| {
        value.as_i64().or_else(|| {
            value.as_str().and_then(|text| {
                OffsetDateTime::parse(text, &Rfc3339)
                    .ok()
                    .map(|date| date.unix_timestamp())
            })
        })
    })
}

fn warning(category: &str, message: String) -> TransferWarning {
    TransferWarning {
        category: category.into(),
        message,
    }
}
fn migration_error(message: &str) -> AppError {
    AppError::new("migration_invalid", message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use aes::cipher::BlockEncryptMut;
    use cbc::cipher::block_padding::Pkcs7;

    #[test]
    fn decrypts_the_current_electron_format() {
        let key = [7_u8; 32];
        let iv = [9_u8; 16];
        let connection = Connection::open_in_memory().unwrap();
        connection.execute_batch("CREATE TABLE library(key TEXT PRIMARY KEY,value TEXT NOT NULL); INSERT INTO library VALUES('games','[]');").unwrap();
        let data = connection.serialize(MAIN_DB).unwrap().to_vec();
        let mut buffer = vec![0; data.len() + 16];
        buffer[..data.len()].copy_from_slice(&data);
        let encrypted = cbc::Encryptor::<Aes256>::new_from_slices(&key, &iv)
            .unwrap()
            .encrypt_padded_mut::<Pkcs7>(&mut buffer, data.len())
            .unwrap();
        let mut file = iv.to_vec();
        file.extend_from_slice(encrypted);
        let store = decode_store(&file, hex::encode(key).as_bytes(), "library").unwrap();
        assert_eq!(store.get("games"), Some(&Value::Array(vec![])));
    }
}
