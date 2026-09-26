use crate::assets::{AssetStore, PackageAssets};
use crate::db::{Database, ImportResult, VndbCacheRecord};
use crate::error::{AppError, AppResult};
use crate::migration::{legacy_cover_name, map_legacy_value_bytes};
use crate::models::{
    ConflictPolicy, GameDetail, PackagePreview, TransferProgress, TransferReport, TransferWarning,
};
use crate::validation::{normalized_rating, valid_game_detail};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};
use uuid::Uuid;
use zip::{CompressionMethod, ZipArchive, ZipWriter, write::SimpleFileOptions};

const MAX_GAMES: usize = 10_000;
const MAX_MANIFEST: u64 = 1024 * 1024;
const MAX_GAMES_JSON: u64 = 256 * 1024 * 1024;
const MAX_COVER: u64 = 32 * 1024 * 1024;
const MAX_TOTAL: u64 = 20 * 1024 * 1024 * 1024;

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Manifest {
    version: u32,
    format: String,
    exported_at: String,
    game_count: usize,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct PackageData {
    games: Vec<GameDetail>,
    vndb_cache: Vec<VndbCacheRecord>,
}

struct LoadedPackage {
    version: u32,
    games: Value,
    cover_entries: HashMap<String, String>,
    seed: String,
    uncompressed_bytes: u64,
}

struct PartialOutput {
    path: PathBuf,
    committed: bool,
}

impl Drop for PartialOutput {
    fn drop(&mut self) {
        if !self.committed {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

pub fn inspect_package(path: &Path, db: &Database) -> AppResult<PackagePreview> {
    let mut archive = open_archive(path)?;
    let package = load_package(&mut archive)?;
    let ids = package_ids(&package)?;
    let existing = db.game_inventory()?;
    let conflicts = ids.iter().filter(|id| existing.contains_key(*id)).count();
    let mut warnings = Vec::new();
    if package.cover_entries.len() < ids.len() {
        warnings.push(warning(
            "cover",
            "Some records do not include a cover asset",
        ));
    }
    Ok(PackagePreview {
        version: package.version,
        game_count: ids.len() as u64,
        conflict_count: conflicts as u64,
        warnings,
    })
}

pub fn import_package_with_progress(
    path: &Path,
    db: &Database,
    assets: &AssetStore,
    policy: ConflictPolicy,
    busy_game_ids: &HashSet<String>,
    mut progress: impl FnMut(TransferProgress) -> AppResult<()>,
) -> AppResult<TransferReport> {
    let mut archive = open_archive(path)?;
    let package = load_package(&mut archive)?;
    if matches!(policy, ConflictPolicy::Replace)
        && package_ids(&package)?
            .iter()
            .any(|id| busy_game_ids.contains(id))
    {
        return Err(AppError::new(
            "already_running",
            "Stop affected running games before replacing package records",
        ));
    }
    let existing = db.game_inventory()?;
    let stage_root = assets.root().join(format!(".package-{}", Uuid::new_v4()));
    let staging = AssetStore::new(stage_root.join("new"), reqwest::Client::new())?;
    let mut asset_transaction = PackageAssets::new(stage_root, assets.root().to_owned());
    let mut report = TransferReport::default();
    let mut uncompressed_bytes = package.uncompressed_bytes;
    let mut cache = Vec::new();
    let mut games = Vec::new();

    if package.version == 1 {
        let values = package
            .games
            .as_array()
            .ok_or_else(|| package_error("Legacy games.json is not an array"))?;
        for (index, source) in values.iter().enumerate() {
            progress(TransferProgress {
                phase: "read".into(),
                completed: index as u64,
                total: values.len() as u64,
            })?;
            let mut value = source.clone();
            let original_id = value
                .as_object()
                .and_then(|object| object.get("identifier_id"))
                .and_then(Value::as_str)
                .and_then(|id| Uuid::parse_str(id).ok())
                .map(|id| id.to_string());
            let original_conflict = original_id
                .as_ref()
                .is_some_and(|id| existing.contains_key(id));
            if original_conflict
                && matches!(policy, ConflictPolicy::ImportAsCopy)
                && let Some(object) = value.as_object_mut()
            {
                object.insert(
                    "identifier_id".into(),
                    Value::String(Uuid::new_v4().to_string()),
                );
            }
            let cover_name = legacy_cover_name(&value);
            let cover_bytes = cover_name
                .as_ref()
                .and_then(|name| package.cover_entries.get(name))
                .map(|entry| read_entry(&mut archive, entry, MAX_COVER))
                .transpose()?;
            if let Some(bytes) = &cover_bytes {
                account_export(&mut uncompressed_bytes, bytes.len() as u64)?;
            }
            let mapped = map_legacy_value_bytes(
                &value,
                index,
                &package.seed,
                cover_name.as_deref().zip(cover_bytes.as_deref()),
                &staging,
            )?;
            let mut mapped = mapped;
            validate_legacy_cover(cover_bytes.is_some(), &mapped.game)?;
            if original_conflict && matches!(policy, ConflictPolicy::KeepExisting) {
                report.skipped += 1;
                continue;
            }
            if existing.contains_key(&mapped.game.id) {
                match policy {
                    ConflictPolicy::KeepExisting => {
                        report.skipped += 1;
                        continue;
                    }
                    ConflictPolicy::ImportAsCopy => remap_staged_game(
                        &mut mapped.game,
                        staging.root(),
                        &Uuid::new_v4().to_string(),
                    )?,
                    ConflictPolicy::Replace => {}
                }
            }
            if let Some(value) = mapped.overview {
                cache.push(VndbCacheRecord {
                    game_id: mapped.game.id.clone(),
                    section: "overview".into(),
                    value: serde_json::to_value(value).map_err(json_error)?,
                    fetched_at: mapped.game.updated_at,
                });
            }
            if let Some(value) = mapped.screenshots {
                cache.push(VndbCacheRecord {
                    game_id: mapped.game.id.clone(),
                    section: "screenshots".into(),
                    value: serde_json::to_value(value).map_err(json_error)?,
                    fetched_at: mapped.game.updated_at,
                });
            }
            if let Some(value) = mapped.characters {
                cache.push(VndbCacheRecord {
                    game_id: mapped.game.id.clone(),
                    section: "characters".into(),
                    value: serde_json::to_value(value).map_err(json_error)?,
                    fetched_at: mapped.game.updated_at,
                });
            }
            report.warnings.extend(mapped.warnings);
            games.push(mapped.game);
        }
    } else {
        let data: PackageData = serde_json::from_value(package.games)
            .map_err(|_| package_error("Version 2 games.json is invalid"))?;
        let mut remaps = HashMap::new();
        let total = data.games.len() as u64;
        let mut selected = Vec::new();
        for (index, mut game) in data.games.into_iter().enumerate() {
            progress(TransferProgress {
                phase: "read".into(),
                completed: index as u64,
                total,
            })?;
            game.rating = game
                .rating
                .and_then(|rating| normalized_rating(rating.into()));
            validate_game(&game)?;
            if existing.contains_key(&game.id) && matches!(policy, ConflictPolicy::KeepExisting) {
                report.skipped += 1;
                continue;
            }
            if existing.contains_key(&game.id) && matches!(policy, ConflictPolicy::ImportAsCopy) {
                let old = game.id.clone();
                game.id = Uuid::new_v4().to_string();
                remaps.insert(old, game.id.clone());
            }
            game.running = false;
            let original_id = remaps
                .iter()
                .find_map(|(old, new)| (new == &game.id).then_some(old.as_str()))
                .unwrap_or(&game.id);
            if let Some(entry) = package.cover_entries.get(original_id) {
                let bytes = read_entry(&mut archive, entry, MAX_COVER)?;
                account_export(&mut uncompressed_bytes, bytes.len() as u64)?;
                let source = game
                    .cover_source
                    .as_deref()
                    .filter(|value| value.starts_with("https://"))
                    .unwrap_or(entry);
                let cover = staging.store_bytes(&game.id, source, &bytes)?;
                game.cover_source = Some(cover.source);
                game.cover_original = Some(cover.original);
                game.cover_320 = Some(cover.cover_320);
                game.cover_640 = Some(cover.cover_640);
            } else {
                game.cover_original = None;
                game.cover_320 = None;
                game.cover_640 = None;
            }
            selected.push(game);
        }
        for mut item in data.vndb_cache {
            if let Some(id) = remaps.get(&item.game_id) {
                item.game_id = id.clone();
            }
            cache.push(item);
        }
        games = selected;
    }

    for game in &mut games {
        asset_transaction.promote(&game.id, game.cover_original.is_some())?;
        rewrite_package_assets(game, staging.root(), assets.root())?;
    }
    progress(TransferProgress {
        phase: "import".into(),
        completed: games.len() as u64,
        total: games.len() as u64,
    })?;
    let results = db.import_bundle(&games, &cache, policy)?;
    for result in results {
        match result {
            ImportResult::Imported => report.imported += 1,
            ImportResult::Replaced => report.replaced += 1,
            ImportResult::Skipped => report.skipped += 1,
        }
    }
    asset_transaction.commit();
    Ok(report)
}

pub fn export_package_with_progress(
    path: &Path,
    db: &Database,
    assets: &AssetStore,
    mut progress: impl FnMut(TransferProgress) -> AppResult<()>,
) -> AppResult<TransferReport> {
    let games = db.all_games()?;
    if games.len() > MAX_GAMES {
        return Err(package_error("The library contains more than 10,000 games"));
    }
    let data = PackageData {
        games: sanitized_games(&games),
        vndb_cache: db.all_vndb_cache()?,
    };
    let manifest = Manifest {
        version: 2,
        format: "vnxpkg".into(),
        exported_at: OffsetDateTime::now_utc()
            .format(&Rfc3339)
            .map_err(|_| package_error("Could not format export time"))?,
        game_count: games.len(),
    };
    let manifest_bytes = serde_json::to_vec_pretty(&manifest).map_err(json_error)?;
    let games_bytes = serde_json::to_vec(&data).map_err(json_error)?;
    if games_bytes.len() as u64 > MAX_GAMES_JSON {
        return Err(package_error("The library metadata exceeds 256 MiB"));
    }
    let mut total_size = 0;
    account_export(&mut total_size, manifest_bytes.len() as u64)?;
    account_export(&mut total_size, games_bytes.len() as u64)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let temporary = path.with_extension(format!("partial-{}", Uuid::new_v4()));
    let mut partial = PartialOutput {
        path: temporary,
        committed: false,
    };
    let file = File::create(&partial.path)?;
    let mut writer = ZipWriter::new(file);
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .compression_level(Some(9));
    writer
        .start_file("manifest.json", options)
        .map_err(zip_error)?;
    writer.write_all(&manifest_bytes)?;
    writer
        .start_file("data/games.json", options)
        .map_err(zip_error)?;
    writer.write_all(&games_bytes)?;
    let mut report = TransferReport::default();
    for (index, game) in games.iter().enumerate() {
        progress(TransferProgress {
            phase: "write".into(),
            completed: index as u64,
            total: games.len() as u64,
        })?;
        match assets.original_for_game(&game.id, game.cover_original.as_deref()) {
            Ok(Some(cover)) => {
                let metadata = std::fs::metadata(&cover)?;
                if metadata.len() > MAX_COVER {
                    report.warnings.push(warning(
                        "cover",
                        format!("{}: cover exceeds 32 MiB", game.title),
                    ));
                    continue;
                }
                account_export(&mut total_size, metadata.len())?;
                let name = cover
                    .file_name()
                    .and_then(|name| name.to_str())
                    .ok_or_else(|| package_error("A cover filename is invalid"))?;
                writer
                    .start_file(format!("assets/covers/{}/{name}", game.id), options)
                    .map_err(zip_error)?;
                let file = File::open(cover)?;
                let copied = std::io::copy(&mut file.take(MAX_COVER + 1), &mut writer)?;
                if copied > MAX_COVER {
                    return Err(package_error("A cover grew beyond 32 MiB during export"));
                }
                if copied > metadata.len() {
                    account_export(&mut total_size, copied - metadata.len())?;
                }
            }
            Ok(None) => {}
            Err(_) => report.warnings.push(warning(
                "cover",
                format!("{}: stored cover is unavailable", game.title),
            )),
        }
    }
    progress(TransferProgress {
        phase: "complete".into(),
        completed: games.len() as u64,
        total: games.len() as u64,
    })?;
    writer.finish().map_err(zip_error)?.sync_all()?;
    replace_output(path, &partial.path)?;
    partial.committed = true;
    report.imported = games.len() as u64;
    Ok(report)
}

fn open_archive(path: &Path) -> AppResult<ZipArchive<File>> {
    ZipArchive::new(File::open(path)?).map_err(zip_error)
}

fn load_package(archive: &mut ZipArchive<File>) -> AppResult<LoadedPackage> {
    let cover_entries = validate_archive(archive)?;
    let manifest_bytes = read_entry(archive, "manifest.json", MAX_MANIFEST)?;
    let manifest: Value = serde_json::from_slice(&manifest_bytes)
        .map_err(|_| package_error("manifest.json is invalid"))?;
    if manifest.get("format").and_then(Value::as_str) != Some("vnxpkg") {
        return Err(package_error("The archive is not a VNexus package"));
    }
    let version = match manifest.get("version") {
        Some(Value::Number(number)) => number.as_u64().and_then(|value| u32::try_from(value).ok()),
        Some(Value::String(value)) if value.starts_with('1') => Some(1),
        _ => None,
    }
    .ok_or_else(|| package_error("The package version is invalid"))?;
    if !(1..=2).contains(&version) {
        return Err(package_error("This package version is not supported"));
    }
    let declared_count = manifest
        .get("gameCount")
        .and_then(Value::as_u64)
        .and_then(|value| usize::try_from(value).ok())
        .ok_or_else(|| package_error("The manifest game count is invalid"))?;
    let games_bytes = read_entry(archive, "data/games.json", MAX_GAMES_JSON)?;
    let games: Value =
        serde_json::from_slice(&games_bytes).map_err(|_| package_error("games.json is invalid"))?;
    let actual_count = if version == 1 {
        games.as_array().map(Vec::len)
    } else {
        games.get("games").and_then(Value::as_array).map(Vec::len)
    }
    .ok_or_else(|| package_error("games.json has the wrong shape"))?;
    if actual_count != declared_count || actual_count > MAX_GAMES {
        return Err(package_error(
            "The manifest game count does not match games.json",
        ));
    }
    validate_package_ids(version, &games)?;
    let mut seed = Sha256::new();
    seed.update(&manifest_bytes);
    seed.update(&games_bytes);
    Ok(LoadedPackage {
        version,
        games,
        cover_entries,
        seed: hex::encode(seed.finalize()),
        uncompressed_bytes: manifest_bytes.len() as u64 + games_bytes.len() as u64,
    })
}

fn validate_archive(archive: &mut ZipArchive<File>) -> AppResult<HashMap<String, String>> {
    let mut names = HashSet::new();
    let mut covers = HashMap::new();
    let mut total = 0_u64;
    for index in 0..archive.len() {
        let file = archive.by_index(index).map_err(zip_error)?;
        let name = file.name().to_owned();
        if file.encrypted()
            || file.is_symlink()
            || name.contains('\\')
            || name.contains(':')
            || file.enclosed_name().is_none()
        {
            return Err(package_error("The package contains an unsafe entry"));
        }
        let enclosed = file.enclosed_name().unwrap();
        if enclosed
            .components()
            .any(|component| !matches!(component, Component::Normal(_)))
            && !file.is_dir()
        {
            return Err(package_error("The package contains a traversal path"));
        }
        if !matches!(
            file.compression(),
            CompressionMethod::Stored | CompressionMethod::Deflated
        ) {
            return Err(package_error("The package uses unsupported compression"));
        }
        total = total
            .checked_add(file.size())
            .ok_or_else(|| package_error("The package size overflowed"))?;
        if total > MAX_TOTAL {
            return Err(package_error("The package expands beyond 20 GiB"));
        }
        if !names.insert(name.to_ascii_lowercase()) {
            return Err(package_error("The package contains duplicate filenames"));
        }
        if file.is_dir() {
            continue;
        }
        let allowed = name == "manifest.json"
            || name == "data/games.json"
            || name.starts_with("assets/covers/");
        if !allowed {
            return Err(package_error("The package contains an unknown file"));
        }
        if name.starts_with("assets/covers/") {
            if file.size() > MAX_COVER {
                return Err(package_error("A package cover exceeds 32 MiB"));
            }
            let parts = name.split('/').collect::<Vec<_>>();
            let key = match parts.len() {
                3 | 4 => parts[2],
                _ => return Err(package_error("A cover entry has an invalid path")),
            };
            if covers.insert(key.to_owned(), name.clone()).is_some() {
                return Err(package_error("A game has duplicate cover entries"));
            }
        }
    }
    if !names.contains("manifest.json") || !names.contains("data/games.json") {
        return Err(package_error("Required package files are missing"));
    }
    Ok(covers)
}

fn read_entry(archive: &mut ZipArchive<File>, name: &str, limit: u64) -> AppResult<Vec<u8>> {
    let file = archive.by_name(name).map_err(zip_error)?;
    if file.size() > limit {
        return Err(package_error("A package entry exceeds its size limit"));
    }
    let mut bytes = Vec::with_capacity(file.size() as usize);
    file.take(limit + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > limit {
        return Err(package_error("A package entry exceeded its declared size"));
    }
    Ok(bytes)
}

fn package_ids(package: &LoadedPackage) -> AppResult<Vec<String>> {
    let values = if package.version == 1 {
        package.games.as_array()
    } else {
        package.games.get("games").and_then(Value::as_array)
    }
    .ok_or_else(|| package_error("games.json has the wrong shape"))?;
    Ok(values
        .iter()
        .filter_map(|value| {
            let key = if package.version == 1 {
                "identifier_id"
            } else {
                "id"
            };
            value
                .get(key)
                .and_then(Value::as_str)
                .and_then(|id| Uuid::parse_str(id).ok())
                .map(|id| id.to_string())
        })
        .collect())
}

fn validate_package_ids(version: u32, games: &Value) -> AppResult<()> {
    let values = if version == 1 {
        games.as_array()
    } else {
        games.get("games").and_then(Value::as_array)
    }
    .ok_or_else(|| package_error("games.json has the wrong shape"))?;
    let key = if version == 1 { "identifier_id" } else { "id" };
    let mut seen = HashSet::new();
    for value in values {
        let parsed = value
            .get(key)
            .and_then(Value::as_str)
            .and_then(|id| Uuid::parse_str(id).ok());
        match parsed {
            Some(id) if !seen.insert(id) => {
                return Err(package_error("The package contains duplicate game UUIDs"));
            }
            Some(_) => {}
            None if version == 2 => return Err(package_error("A version 2 game UUID is invalid")),
            None => {}
        }
    }
    Ok(())
}

fn sanitized_games(games: &[GameDetail]) -> Vec<GameDetail> {
    games
        .iter()
        .cloned()
        .map(|mut game| {
            game.cover_original = None;
            game.cover_320 = None;
            game.cover_640 = None;
            if game
                .cover_source
                .as_deref()
                .is_some_and(|value| !value.starts_with("https://"))
            {
                game.cover_source = None;
            }
            game
        })
        .collect()
}

fn account_export(total: &mut u64, bytes: u64) -> AppResult<()> {
    *total = total
        .checked_add(bytes)
        .ok_or_else(|| package_error("The export size overflowed"))?;
    if *total > MAX_TOTAL {
        return Err(package_error("The package expands beyond 20 GiB"));
    }
    Ok(())
}

fn validate_game(game: &GameDetail) -> AppResult<()> {
    if !valid_game_detail(game) {
        return Err(package_error(
            "A version 2 game contains invalid or oversized fields",
        ));
    }
    Ok(())
}

fn validate_legacy_cover(included: bool, game: &GameDetail) -> AppResult<()> {
    if included && game.cover_original.is_none() {
        return Err(package_error("A legacy package cover is not a valid image"));
    }
    Ok(())
}

fn remap_staged_game(game: &mut GameDetail, staging: &Path, new_id: &str) -> AppResult<()> {
    let old_root = staging.join(&game.id);
    let new_root = staging.join(new_id);
    if old_root.exists() {
        std::fs::rename(&old_root, &new_root)?;
    }
    rewrite_package_assets(game, &old_root, &new_root)?;
    game.id = new_id.into();
    Ok(())
}

fn rewrite_package_assets(game: &mut GameDetail, from: &Path, to: &Path) -> AppResult<()> {
    for value in [
        &mut game.cover_original,
        &mut game.cover_320,
        &mut game.cover_640,
    ] {
        if let Some(path) = value.as_ref() {
            let relative = Path::new(path)
                .strip_prefix(from)
                .map_err(|_| package_error("A staged cover escaped its directory"))?;
            *value = Some(to.join(relative).to_string_lossy().into_owned());
        }
    }
    Ok(())
}

#[cfg(windows)]
fn replace_output(target: &Path, temporary: &Path) -> AppResult<()> {
    if !target.exists() {
        std::fs::rename(temporary, target)?;
        return Ok(());
    }
    use std::os::windows::ffi::OsStrExt;
    use windows::Win32::Storage::FileSystem::{REPLACE_FILE_FLAGS, ReplaceFileW};
    use windows::core::PCWSTR;
    let wide = |path: &Path| {
        path.as_os_str()
            .encode_wide()
            .chain(Some(0))
            .collect::<Vec<_>>()
    };
    let target = wide(target);
    let temporary = wide(temporary);
    unsafe {
        ReplaceFileW(
            PCWSTR::from_raw(target.as_ptr()),
            PCWSTR::from_raw(temporary.as_ptr()),
            PCWSTR::null(),
            REPLACE_FILE_FLAGS(0),
            None,
            None,
        )
    }
    .map_err(|_| package_error("The export file could not be atomically replaced"))
}

#[cfg(not(windows))]
fn replace_output(target: &Path, temporary: &Path) -> AppResult<()> {
    std::fs::rename(temporary, target).map_err(Into::into)
}

fn warning(category: &str, message: impl Into<String>) -> TransferWarning {
    TransferWarning {
        category: category.into(),
        message: message.into(),
    }
}
fn package_error(message: &str) -> AppError {
    AppError::new("package_invalid", message)
}
fn zip_error(error: zip::result::ZipError) -> AppError {
    log::warn!("ZIP error: {error}");
    package_error("The VNexus package could not be read or written")
}
fn json_error(error: serde_json::Error) -> AppError {
    log::warn!("package JSON error: {error}");
    package_error("The VNexus package data is invalid")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::GameInput;

    fn game() -> GameDetail {
        let db = Database::open(
            std::env::temp_dir().join(format!("vnexus-package-{}.sqlite3", Uuid::new_v4())),
        )
        .unwrap();
        db.create_game(&GameInput {
            title: "Game".into(),
            alternate_title: None,
            developer: String::new(),
            description: String::new(),
            release_date: None,
            executable_path: None,
            launch_arguments: vec![],
            launch_in_japanese: false,
            custom_tags: vec![],
            cover_source: None,
            vndb_id: None,
            discord_disabled: false,
            discord_hide_cover: false,
            walkthrough_url: None,
        })
        .unwrap()
    }

    #[test]
    fn traversal_names_are_rejected() {
        let path = std::env::temp_dir().join(format!("vnexus-unsafe-{}.zip", Uuid::new_v4()));
        let mut writer = ZipWriter::new(File::create(&path).unwrap());
        writer
            .start_file("../escape", SimpleFileOptions::default())
            .unwrap();
        writer.write_all(b"x").unwrap();
        writer.finish().unwrap();
        let mut archive = open_archive(&path).unwrap();
        assert!(validate_archive(&mut archive).is_err());
    }

    #[test]
    fn duplicate_package_ids_are_rejected() {
        let id = Uuid::new_v4().to_string();
        let value = serde_json::json!({"games": [{"id": id}, {"id": id}]});
        assert!(validate_package_ids(2, &value).is_err());
    }

    #[test]
    fn export_metadata_does_not_expose_asset_paths() {
        let mut game = game();
        game.cover_source = Some(r"C:\private\cover.png".into());
        game.cover_original = Some(r"C:\appdata\original.png".into());
        game.cover_320 = Some(r"C:\appdata\320.webp".into());
        game.cover_640 = Some(r"C:\appdata\640.webp".into());
        let clean = sanitized_games(&[game]).pop().unwrap();
        assert!(clean.cover_source.is_none() && clean.cover_original.is_none());
        assert!(clean.cover_320.is_none() && clean.cover_640.is_none());
    }

    #[test]
    fn export_limit_and_malformed_legacy_cover_are_rejected() {
        let mut total = MAX_TOTAL;
        assert!(account_export(&mut total, 1).is_err());
        assert!(validate_legacy_cover(true, &game()).is_err());
    }

    #[test]
    fn canceled_export_removes_its_partial_file() {
        let root = std::env::temp_dir().join(format!("vnexus-export-{}", Uuid::new_v4()));
        let db = Database::open(root.join("library.sqlite3")).unwrap();
        let assets = AssetStore::new(root.join("covers"), reqwest::Client::new()).unwrap();
        let output = root.join("library.vnxpkg");
        let result = export_package_with_progress(&output, &db, &assets, |_| {
            Err(AppError::new("io", "channel closed"))
        });
        assert!(result.is_err() && !output.exists());
        assert!(!std::fs::read_dir(root).unwrap().flatten().any(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .starts_with("library.partial-")
        }));
    }

    #[test]
    fn export_overwrites_an_existing_package() {
        let root = std::env::temp_dir().join(format!("vnexus-export-{}", Uuid::new_v4()));
        let db = Database::open(root.join("library.sqlite3")).unwrap();
        let assets = AssetStore::new(root.join("covers"), reqwest::Client::new()).unwrap();
        let output = root.join("library.vnxpkg");
        export_package_with_progress(&output, &db, &assets, |_| Ok(())).unwrap();
        export_package_with_progress(&output, &db, &assets, |_| Ok(())).unwrap();
        assert!(open_archive(&output).is_ok());
    }
}
