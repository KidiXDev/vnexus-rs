use crate::assets::{AssetStore, PackageAssets};
use crate::db::{Database, ImportResult, VndbCacheRecord};
use crate::error::{AppError, AppResult};
use crate::models::{
    ConflictPolicy, GameDetail, PackagePreview, TransferProgress, TransferReport, TransferWarning,
};
use crate::translator_models::GameTranslatorSettings;
use crate::validation::{normalized_rating, valid_game_detail};
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize, ser::SerializeSeq};
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Read, Write};
use std::path::{Component, Path, PathBuf};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};
use uuid::Uuid;
use zip::{CompressionMethod, ZipArchive, ZipWriter, write::SimpleFileOptions};

const MAX_GAMES: usize = 10_000;
const MAX_MANIFEST: u64 = 1024 * 1024;
const MAX_GAMES_JSON: u64 = 256 * 1024 * 1024;
const MAX_HISTORY: u64 = 256 * 1024 * 1024;
const MAX_HISTORY_RECORD: u64 = 4 * 1024 * 1024;
const HISTORY_ENTRY: &str = "data/history.jsonl";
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

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PackageData {
    games: Vec<GameDetail>,
    vndb_cache: Vec<VndbCacheRecord>,
}

const PACKAGE_FORMAT: &str = "vnxpkg";
const PACKAGE_VERSION: u32 = 3;
const LEGACY_PACKAGE_VERSION: u32 = 2;

#[derive(Deserialize, Serialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
enum HistoryRecord {
    Session {
        game_id: String,
        started_at: i64,
        ended_at: i64,
        seconds: i64,
    },
    Translator {
        game_id: String,
        settings: Box<GameTranslatorSettings>,
    },
}

struct LoadedPackage {
    version: u32,
    data: PackageData,
    cover_entries: HashMap<String, String>,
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
    let existing = db.game_inventory()?;
    let games = &package.data.games;
    let conflicts = games
        .iter()
        .filter(|game| existing.contains_key(&game.id))
        .count();
    let mut warnings = Vec::new();
    if package.cover_entries.len() < games.len() {
        warnings.push(warning(
            "cover",
            "Some records do not include a cover asset",
        ));
    }
    Ok(PackagePreview {
        version: package.version,
        game_count: games.len() as u64,
        conflict_count: conflicts as u64,
        warnings,
    })
}

pub fn import_package_with_progress<R>(
    path: &Path,
    db: &Database,
    assets: &AssetStore,
    policy: ConflictPolicy,
    reserve_replacements: impl FnOnce(&[GameDetail]) -> AppResult<R>,
    mut progress: impl FnMut(TransferProgress) -> AppResult<()>,
) -> AppResult<TransferReport> {
    let mut archive = open_archive(path)?;
    let package = load_package(&mut archive)?;
    let existing = db.game_inventory()?;
    let stage_root = assets.root().join(format!(".package-{}", Uuid::new_v4()));
    let staging = AssetStore::new(stage_root.join("new"), reqwest::Client::new())?;
    let mut asset_transaction = PackageAssets::new(stage_root, assets.root().to_owned());
    let mut report = TransferReport::default();
    let mut uncompressed_bytes = package.uncompressed_bytes;
    let mut cache = package.data.vndb_cache;
    let mut games = Vec::with_capacity(package.data.games.len());

    let mut remaps = HashMap::new();
    let total = package.data.games.len() as u64;
    for (index, mut game) in package.data.games.into_iter().enumerate() {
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
        let source_cover = package.cover_entries.get(&game.id);
        if existing.contains_key(&game.id) && matches!(policy, ConflictPolicy::ImportAsCopy) {
            let copy_id = Uuid::new_v4().to_string();
            remaps.insert(std::mem::replace(&mut game.id, copy_id.clone()), copy_id);
        }
        game.running = false;
        if let Some(entry) = source_cover {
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
        games.push(game);
    }
    for item in &mut cache {
        if let Some(id) = remaps.get(&item.game_id) {
            item.game_id = id.clone();
        }
    }

    let reservation = if matches!(policy, ConflictPolicy::Replace) {
        Some(reserve_replacements(&games)?)
    } else {
        None
    };
    for game in &mut games {
        if game.cover_original.is_some() {
            asset_transaction.promote(&game.id)?;
        }
        rewrite_package_assets(game, staging.root(), assets.root())?;
    }
    progress(TransferProgress {
        phase: "import".into(),
        completed: games.len() as u64,
        total: games.len() as u64,
    })?;
    let has_history = package.version == PACKAGE_VERSION;
    let results = db.import_bundle(
        &games,
        &cache,
        policy,
        has_history,
        |connection, accepted| {
            if has_history {
                restore_history(&mut archive, connection, &remaps, accepted)?;
            }
            Ok(())
        },
    )?;
    asset_transaction.commit();
    drop(reservation);
    for (game, result) in games.iter().zip(results) {
        match result {
            ImportResult::Imported => report.imported += 1,
            ImportResult::Replaced => {
                report.replaced += 1;
                let keep = [&game.cover_original, &game.cover_320, &game.cover_640];
                let keep: Vec<_> = keep
                    .into_iter()
                    .filter_map(|path| path.as_deref())
                    .collect();
                if let Err(error) = assets.prune_game(&game.id, &keep) {
                    log::warn!("old package cover cleanup failed: {error}");
                }
            }
            ImportResult::Skipped => report.skipped += 1,
        }
    }
    Ok(report)
}

pub fn export_package_with_progress(
    path: &Path,
    db: &Database,
    assets: &AssetStore,
    mut progress: impl FnMut(TransferProgress) -> AppResult<()>,
) -> AppResult<TransferReport> {
    let mut connection = db.connect()?;
    let snapshot = connection.transaction()?;
    let games = Database::all_games(&snapshot)?;
    if games.len() > MAX_GAMES {
        return Err(package_error("The library contains more than 10,000 games"));
    }
    let manifest = Manifest {
        version: PACKAGE_VERSION,
        format: PACKAGE_FORMAT.into(),
        exported_at: OffsetDateTime::now_utc()
            .format(&Rfc3339)
            .map_err(|_| package_error("Could not format export time"))?,
        game_count: games.len(),
    };
    let manifest_bytes = serde_json::to_vec_pretty(&manifest).map_err(json_error)?;
    let mut total_size = 0;
    account_export(&mut total_size, manifest_bytes.len() as u64)?;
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
        .compression_level(Some(6));
    writer
        .start_file("manifest.json", options)
        .map_err(zip_error)?;
    writer.write_all(&manifest_bytes)?;
    writer
        .start_file("data/games.json", options)
        .map_err(zip_error)?;
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct Metadata<'a> {
        games: ExportGames<'a>,
        vndb_cache: Vec<VndbCacheRecord>,
    }
    {
        let mut metadata = LimitedWriter::new(BufWriter::new(&mut writer), MAX_GAMES_JSON);
        serde_json::to_writer(
            &mut metadata,
            &Metadata {
                games: ExportGames(&games),
                vndb_cache: Database::all_vndb_cache(&snapshot)?,
            },
        )
        .map_err(json_error)?;
        metadata.flush()?;
        account_export(&mut total_size, metadata.written())?;
    }
    writer
        .start_file(HISTORY_ENTRY, options)
        .map_err(zip_error)?;
    {
        let mut history = LimitedWriter::new(BufWriter::new(&mut writer), MAX_HISTORY);
        export_history(&snapshot, &mut history)?;
        history.flush()?;
        account_export(&mut total_size, history.written())?;
    }
    snapshot.commit()?;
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
    let manifest: Manifest = serde_json::from_slice(&manifest_bytes)
        .map_err(|_| package_error("manifest.json is invalid"))?;
    if manifest.format != PACKAGE_FORMAT {
        return Err(package_error("The archive is not a VNexus package"));
    }
    if !matches!(manifest.version, LEGACY_PACKAGE_VERSION | PACKAGE_VERSION) {
        return Err(package_error("This package version is not supported"));
    }
    let history_size = match archive.by_name(HISTORY_ENTRY) {
        Ok(file) if manifest.version == PACKAGE_VERSION && file.size() <= MAX_HISTORY => {
            file.size()
        }
        Err(zip::result::ZipError::FileNotFound) if manifest.version == LEGACY_PACKAGE_VERSION => 0,
        _ => return Err(package_error("The package history is missing or invalid")),
    };
    let entry = archive.by_name("data/games.json").map_err(zip_error)?;
    let metadata_size = entry.size();
    if metadata_size > MAX_GAMES_JSON {
        return Err(package_error("The library metadata exceeds 256 MiB"));
    }
    let data: PackageData = serde_json::from_reader(BufReader::new(entry.take(metadata_size + 1)))
        .map_err(|_| package_error("games.json is invalid"))?;
    if data.games.len() != manifest.game_count || data.games.len() > MAX_GAMES {
        return Err(package_error(
            "The manifest game count does not match games.json",
        ));
    }
    validate_package_ids(&data.games)?;
    Ok(LoadedPackage {
        version: manifest.version,
        data,
        cover_entries,
        uncompressed_bytes: manifest_bytes.len() as u64 + metadata_size + history_size,
    })
}

fn validate_archive(archive: &mut ZipArchive<File>) -> AppResult<HashMap<String, String>> {
    let mut names = HashSet::new();
    let mut covers = HashMap::new();
    let mut total = 0_u64;
    for index in 0..archive.len() {
        let file = archive.by_index(index).map_err(zip_error)?;
        let name = file.name().map_err(zip_error)?;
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
            || name == HISTORY_ENTRY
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
            if covers.insert(key.to_owned(), name.into_owned()).is_some() {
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

fn validate_package_ids(games: &[GameDetail]) -> AppResult<()> {
    let mut seen = HashSet::new();
    for game in games {
        let id = Uuid::parse_str(&game.id)
            .map_err(|_| package_error("A package game UUID is invalid"))?;
        if !seen.insert(id) {
            return Err(package_error("The package contains duplicate game UUIDs"));
        }
    }
    Ok(())
}

struct ExportGames<'a>(&'a [GameDetail]);

impl Serialize for ExportGames<'_> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut sequence = serializer.serialize_seq(Some(self.0.len()))?;
        for game in self.0 {
            let mut game = game.clone();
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
            sequence.serialize_element(&game)?;
        }
        sequence.end()
    }
}

struct LimitedWriter<W> {
    writer: W,
    limit: u64,
    written: u64,
}

impl<W: Write> LimitedWriter<W> {
    fn new(writer: W, limit: u64) -> Self {
        Self {
            writer,
            limit,
            written: 0,
        }
    }

    fn written(&self) -> u64 {
        self.written
    }
}

impl<W: Write> Write for LimitedWriter<W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if bytes.len() as u64 > self.limit - self.written {
            return Err(io::Error::other("Package entry exceeds its size limit"));
        }
        let count = self.writer.write(bytes)?;
        self.written += count as u64;
        Ok(count)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.writer.flush()
    }
}

fn export_history(connection: &Connection, mut writer: impl Write) -> AppResult<()> {
    let mut sessions = connection.prepare(
        "SELECT game_id,started_at,ended_at,seconds FROM play_sessions ORDER BY game_id,started_at",
    )?;
    let mut rows = sessions.query([])?;
    while let Some(row) = rows.next()? {
        write_history_record(
            &mut writer,
            &HistoryRecord::Session {
                game_id: row.get(0)?,
                started_at: row.get(1)?,
                ended_at: row.get(2)?,
                seconds: row.get(3)?,
            },
        )?;
    }
    let mut settings =
        connection.prepare("SELECT game_id,settings FROM game_translator ORDER BY game_id")?;
    let mut rows = settings.query([])?;
    while let Some(row) = rows.next()? {
        let json: String = row.get(1)?;
        write_history_record(
            &mut writer,
            &HistoryRecord::Translator {
                game_id: row.get(0)?,
                settings: serde_json::from_str(&json).map_err(json_error)?,
            },
        )?;
    }
    Ok(())
}

fn write_history_record(writer: &mut impl Write, record: &HistoryRecord) -> AppResult<()> {
    let mut limited = LimitedWriter::new(writer, MAX_HISTORY_RECORD);
    serde_json::to_writer(&mut limited, record).map_err(json_error)?;
    limited.write_all(b"\n")?;
    Ok(())
}

fn restore_history(
    archive: &mut ZipArchive<File>,
    connection: &Connection,
    remaps: &HashMap<String, String>,
    accepted: &HashSet<&str>,
) -> AppResult<()> {
    let entry = archive.by_name(HISTORY_ENTRY).map_err(zip_error)?;
    let size = entry.size();
    let mut history = BufReader::new(entry.take(size + 1));
    let mut line = Vec::new();
    let mut sessions = connection.prepare(
        "INSERT INTO play_sessions(game_id,started_at,ended_at,seconds) VALUES (?1,?2,?3,?4)",
    )?;
    let mut settings =
        connection.prepare("INSERT INTO game_translator(game_id,settings) VALUES (?1,?2)")?;
    let mut read = 0;
    loop {
        line.clear();
        let count = (&mut history)
            .take(MAX_HISTORY_RECORD + 1)
            .read_until(b'\n', &mut line)? as u64;
        if count == 0 {
            break;
        }
        read += count;
        if count > MAX_HISTORY_RECORD || read > size || !line.ends_with(b"\n") {
            return Err(package_error(
                "A package history record exceeds its size limit or is incomplete",
            ));
        }
        let record = serde_json::from_slice(&line).map_err(json_error)?;
        let original = match &record {
            HistoryRecord::Session { game_id, .. } | HistoryRecord::Translator { game_id, .. } => {
                game_id
            }
        };
        let game_id = remaps.get(original).unwrap_or(original);
        if !accepted.contains(game_id.as_str()) {
            continue;
        }
        match &record {
            HistoryRecord::Session {
                started_at,
                ended_at,
                seconds,
                ..
            } => {
                if *seconds < 0 || OffsetDateTime::from_unix_timestamp(*started_at).is_err() {
                    return Err(package_error("A package play session is invalid"));
                }
                sessions.execute(params![game_id, started_at, ended_at, seconds])?;
            }
            HistoryRecord::Translator {
                settings: value, ..
            } => {
                settings.execute(params![
                    game_id,
                    serde_json::to_string(&value).map_err(json_error)?
                ])?;
            }
        }
    }
    if read != size {
        return Err(package_error("The package history is incomplete"));
    }
    Ok(())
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
            "A package game contains invalid or oversized fields",
        ));
    }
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
#[path = "packages_tests.rs"]
mod tests;
