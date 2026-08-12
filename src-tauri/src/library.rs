use crate::assets::AssetStore;
use crate::db::{CoverRecord, Database};
use crate::error::{AppError, AppResult};
use crate::models::{
    GameDetail, GameInput, GameListQuery, GamePage, GameSort, LibraryFilter, LibraryStats,
    SortDirection, VndbOverview,
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use rusqlite::types::Value;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use time::{Date, OffsetDateTime, macros::format_description};
use uuid::Uuid;

#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct PageCursor {
    pub(crate) sort: String,
    pub(crate) direction: String,
    pub(crate) value: CursorValue,
    pub(crate) id: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "type", content = "value", rename_all = "camelCase")]
pub(crate) enum CursorValue {
    Integer(i64),
    Text(String),
}

pub(crate) fn add_filter(
    filter: LibraryFilter,
    conditions: &mut Vec<String>,
    values: &mut Vec<Value>,
) {
    match filter {
        LibraryFilter::All => {}
        LibraryFilter::Recent => {
            conditions.push("g.last_played_at >= ?".into());
            values.push(Value::Integer(
                OffsetDateTime::now_utc().unix_timestamp() - 7 * 86_400,
            ));
        }
        LibraryFilter::Favorite => conditions.push("g.favorite=1".into()),
        LibraryFilter::HighPlaytime => conditions.push("g.playtime_seconds>60000".into()),
    }
}

pub(crate) fn add_search(search: &str, conditions: &mut Vec<String>, values: &mut Vec<Value>) {
    let search = search.trim();
    if search.is_empty() {
        return;
    }
    if search.chars().count() >= 3 {
        conditions.push("g.id IN (SELECT game_id FROM games_fts WHERE games_fts MATCH ?)".into());
        values.push(Value::Text(format!("\"{}\"", search.replace('"', "\"\""))));
    } else {
        let escaped = search
            .replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_");
        conditions.push("(g.title LIKE ? ESCAPE '\\' OR g.alternate_title LIKE ? ESCAPE '\\' OR g.developer LIKE ? ESCAPE '\\' OR g.custom_tags LIKE ? ESCAPE '\\' OR g.remote_tags LIKE ? ESCAPE '\\')".into());
        let value = Value::Text(format!("%{escaped}%"));
        values.extend([
            value.clone(),
            value.clone(),
            value.clone(),
            value.clone(),
            value,
        ]);
    }
}

pub(crate) fn where_clause(conditions: &[String]) -> String {
    if conditions.is_empty() {
        String::new()
    } else {
        format!(" WHERE {}", conditions.join(" AND "))
    }
}

pub(crate) fn sort_expression(sort: GameSort) -> (&'static str, &'static str, bool) {
    match sort {
        GameSort::LastPlayed => ("coalesce(g.last_played_at,-1)", "lastPlayed", true),
        GameSort::Title => ("g.title COLLATE NOCASE", "title", false),
        GameSort::Playtime => ("g.playtime_seconds", "playtime", true),
        GameSort::DateAdded => ("g.date_added_at", "dateAdded", true),
        GameSort::ReleaseDate => ("coalesce(g.release_date,'')", "releaseDate", false),
    }
}

pub(crate) fn direction_name(direction: SortDirection) -> &'static str {
    match direction {
        SortDirection::Asc => "ASC",
        SortDirection::Desc => "DESC",
    }
}

pub(crate) fn encode_cursor(cursor: PageCursor) -> AppResult<String> {
    serde_json::to_vec(&cursor)
        .map(|bytes| URL_SAFE_NO_PAD.encode(bytes))
        .map_err(|_| AppError::new("database", "Could not create a paging cursor"))
}

pub(crate) fn decode_cursor(cursor: &str) -> AppResult<PageCursor> {
    let bytes = URL_SAFE_NO_PAD
        .decode(cursor)
        .map_err(|_| AppError::invalid("cursor", "The paging cursor is invalid"))?;
    serde_json::from_slice(&bytes)
        .map_err(|_| AppError::invalid("cursor", "The paging cursor is invalid"))
}

pub(crate) trait SqlValueExt {
    fn as_i64(&self) -> Option<i64>;
    fn as_str(&self) -> Option<&str>;
}

impl SqlValueExt for Value {
    fn as_i64(&self) -> Option<i64> {
        match self {
            Value::Integer(value) => Some(*value),
            _ => None,
        }
    }

    fn as_str(&self) -> Option<&str> {
        match self {
            Value::Text(value) => Some(value),
            _ => None,
        }
    }
}

pub(crate) fn clean_optional(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

pub(crate) fn clean_vec(values: &[String]) -> Vec<String> {
    let mut result = Vec::new();
    for value in values.iter().map(|value| value.trim()) {
        if !value.is_empty() && !result.iter().any(|existing| existing == value) {
            result.push(value.to_owned());
        }
    }
    result
}

pub(crate) fn checked_i64(value: u64) -> AppResult<i64> {
    i64::try_from(value).map_err(|_| AppError::invalid("value", "The numeric value is too large"))
}

pub(crate) fn validate_cache_section(section: &str) -> AppResult<()> {
    match section {
        "overview" | "screenshots" | "characters" => Ok(()),
        _ => Err(AppError::invalid("section", "Unknown VNDB cache section")),
    }
}

pub(crate) fn parse_size(value: &str) -> Option<u64> {
    let mut parts = value.split_whitespace();
    let number: f64 = parts.next()?.parse().ok()?;
    let factor = match parts.next().unwrap_or("B").to_ascii_lowercase().as_str() {
        "kb" => 1024.0,
        "mb" => 1024.0 * 1024.0,
        "gb" => 1024.0 * 1024.0 * 1024.0,
        "tb" => 1024.0_f64.powi(4),
        _ => 1.0,
    };
    (number.is_finite() && number >= 0.0).then_some((number * factor) as u64)
}

pub(crate) fn stable_uuid(seed: &str, index: usize, kind: &str) -> String {
    let digest = Sha256::digest(format!("{seed}:{kind}:{index}"));
    let mut bytes = [0_u8; 16];
    bytes.copy_from_slice(&digest[..16]);
    bytes[6] = (bytes[6] & 0x0f) | 0x50;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    Uuid::from_bytes(bytes).to_string()
}

#[derive(Clone, Debug)]
pub struct Library {
    db: Database,
    assets: AssetStore,
}

impl Library {
    pub fn new(db: Database, assets: AssetStore) -> Self {
        Self { db, assets }
    }

    pub fn database(&self) -> &Database {
        &self.db
    }

    pub fn assets(&self) -> &AssetStore {
        &self.assets
    }

    pub async fn create(&self, input: GameInput) -> AppResult<GameDetail> {
        validate_input(&input)?;
        let db = self.db.clone();
        let create_input = input.clone();
        let game = blocking(move || db.create_game(&create_input)).await?;
        let cover = match input
            .cover_source
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            Some(source) => match self.assets.ingest_source(&game.id, source).await {
                Ok(cover) => Some(cover),
                Err(error) => {
                    self.rollback_created(game.id.clone()).await;
                    return Err(error);
                }
            },
            None => None,
        };
        let db = self.db.clone();
        let id = game.id.clone();
        let saved = blocking(move || {
            if let Some(cover) = cover.as_ref() {
                db.set_cover(
                    &id,
                    Some(&cover.source),
                    "custom",
                    Some(&cover.original),
                    Some(&cover.cover_320),
                    Some(&cover.cover_640),
                )?;
            }
            db.get_game(&id)
        })
        .await;
        if saved.is_err() {
            self.rollback_created(game.id).await;
        }
        saved
    }

    pub async fn update(&self, id: &str, input: GameInput) -> AppResult<GameDetail> {
        validate_uuid(id)?;
        validate_input(&input)?;
        let db = self.db.clone();
        let lookup_id = id.to_owned();
        let existing = blocking(move || db.get_game(&lookup_id)).await?;
        let requested = input
            .cover_source
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty());
        let cover_changed = requested != existing.cover_source.as_deref();
        let processed = if cover_changed {
            match requested {
                Some(source) => Some(self.assets.ingest_source(id, source).await?),
                None => None,
            }
        } else {
            None
        };
        let cover_record = cover_changed.then(|| match processed.as_ref() {
            Some(cover) => CoverRecord {
                source: Some(cover.source.clone()),
                provenance: "custom".into(),
                original: Some(cover.original.clone()),
                cover_320: Some(cover.cover_320.clone()),
                cover_640: Some(cover.cover_640.clone()),
            },
            None => CoverRecord {
                source: None,
                provenance: "none".into(),
                original: None,
                cover_320: None,
                cover_640: None,
            },
        });
        let db = self.db.clone();
        let update_id = id.to_owned();
        let update_input = input.clone();
        let updated = blocking(move || {
            db.update_game_with_cover(&update_id, &update_input, cover_record.as_ref())
        })
        .await;
        if let Err(error) = updated {
            if processed.is_some() {
                self.keep_existing_cover(id.to_owned(), &existing).await;
            }
            return Err(error);
        }
        if cover_changed {
            let assets = self.assets.clone();
            let cleanup_id = id.to_owned();
            let keep = processed.as_ref().map(|cover| {
                vec![
                    cover.original.clone(),
                    cover.cover_320.clone(),
                    cover.cover_640.clone(),
                ]
            });
            let _ = blocking(move || match keep {
                Some(keep) => assets.prune_game(
                    &cleanup_id,
                    &keep.iter().map(String::as_str).collect::<Vec<_>>(),
                ),
                None => assets.remove_game(&cleanup_id),
            })
            .await
            .map_err(|error| log::warn!("old cover cleanup failed: {error}"));
        }
        updated
    }

    pub async fn apply_vndb_overview(
        &self,
        id: &str,
        overview: &VndbOverview,
    ) -> AppResult<GameDetail> {
        validate_uuid(id)?;
        let db = self.db.clone();
        let lookup_id = id.to_owned();
        let existing = blocking(move || db.get_game(&lookup_id)).await?;
        let should_replace_cover = matches!(existing.cover_provenance.as_str(), "none" | "vndb");
        let processed = if should_replace_cover {
            match overview.image.as_ref().map(|image| image.url.as_str()) {
                Some(url) => Some(self.assets.ingest_source(id, url).await?),
                None => None,
            }
        } else {
            None
        };
        let db = self.db.clone();
        let update_id = id.to_owned();
        let update_overview = overview.clone();
        let processed_for_db = processed.clone();
        let result = blocking(move || {
            let cover = processed_for_db.as_ref().map(|cover| CoverRecord {
                source: Some(cover.source.clone()),
                provenance: "vndb".into(),
                original: Some(cover.original.clone()),
                cover_320: Some(cover.cover_320.clone()),
                cover_640: Some(cover.cover_640.clone()),
            });
            db.apply_vndb_overview_with_cover(&update_id, &update_overview, cover.as_ref())
        })
        .await;
        if result.is_err() {
            if processed.is_some() {
                self.keep_existing_cover(id.to_owned(), &existing).await;
            }
            return result;
        }
        if let Some(cover) = processed.as_ref() {
            let assets = self.assets.clone();
            let cleanup_id = id.to_owned();
            let keep = [
                cover.original.clone(),
                cover.cover_320.clone(),
                cover.cover_640.clone(),
            ];
            let _ = blocking(move || {
                assets.prune_game(
                    &cleanup_id,
                    &keep.iter().map(String::as_str).collect::<Vec<_>>(),
                )
            })
            .await;
        }
        result
    }

    pub async fn link_existing_cover_to_vndb(
        &self,
        id: String,
        overview: VndbOverview,
    ) -> AppResult<GameDetail> {
        validate_uuid(&id)?;
        let db = self.db.clone();
        blocking(move || {
            let game = db.get_game(&id)?;
            let cover = game.cover_original.as_ref().map(|_| CoverRecord {
                source: game.cover_source.clone(),
                provenance: "vndb".into(),
                original: game.cover_original.clone(),
                cover_320: game.cover_320.clone(),
                cover_640: game.cover_640.clone(),
            });
            db.apply_vndb_overview_with_cover(&id, &overview, cover.as_ref())
        })
        .await
    }

    pub fn get(&self, id: &str) -> AppResult<GameDetail> {
        validate_uuid(id)?;
        self.db.get_game(id)
    }

    pub fn list(&self, query: &GameListQuery) -> AppResult<GamePage> {
        self.db.list_games(query)
    }

    pub fn stats(&self) -> AppResult<LibraryStats> {
        self.db.stats()
    }

    pub fn favorite(&self, id: &str, favorite: bool) -> AppResult<()> {
        validate_uuid(id)?;
        self.db.set_favorite(id, favorite)
    }

    pub fn delete(&self, id: &str) -> AppResult<()> {
        validate_uuid(id)?;
        self.db.delete_game(id)?;
        if let Err(error) = self.assets.remove_game(id) {
            log::warn!("orphaned cover cleanup failed for {id}: {error}");
        }
        Ok(())
    }

    pub fn clear(&self) -> AppResult<()> {
        self.db.clear()?;
        for entry in std::fs::read_dir(self.assets.root())? {
            let path = entry?.path();
            if path.is_dir() {
                std::fs::remove_dir_all(path)?;
            }
        }
        Ok(())
    }

    pub async fn refresh_install_size(&self, id: String) -> AppResult<Option<u64>> {
        validate_uuid(&id)?;
        let db = self.db.clone();
        let lookup_id = id.clone();
        let executable = blocking(move || db.get_game(&lookup_id))
            .await?
            .executable_path
            .map(PathBuf::from);
        let size = match executable.and_then(|path| path.parent().map(Path::to_owned)) {
            Some(directory) => Some(
                tokio::task::spawn_blocking(move || directory_size(&directory))
                    .await
                    .map_err(|_| {
                        AppError::new("io", "The folder-size task stopped unexpectedly")
                    })??,
            ),
            None => None,
        };
        let db = self.db.clone();
        let update_id = id.clone();
        blocking(move || db.set_install_size(&update_id, size)).await?;
        Ok(size)
    }

    async fn rollback_created(&self, id: String) {
        let db = self.db.clone();
        let assets = self.assets.clone();
        let _ = blocking(move || {
            let _ = db.delete_game(&id);
            let _ = assets.remove_game(&id);
            Ok(())
        })
        .await;
    }

    async fn keep_existing_cover(&self, id: String, existing: &GameDetail) {
        let keep = [
            existing.cover_original.as_deref(),
            existing.cover_320.as_deref(),
            existing.cover_640.as_deref(),
        ]
        .into_iter()
        .flatten()
        .map(str::to_owned)
        .collect::<Vec<_>>();
        let assets = self.assets.clone();
        let _ = blocking(move || {
            assets.prune_game(&id, &keep.iter().map(String::as_str).collect::<Vec<_>>())
        })
        .await;
    }
}

async fn blocking<T: Send + 'static>(
    task: impl FnOnce() -> AppResult<T> + Send + 'static,
) -> AppResult<T> {
    tokio::task::spawn_blocking(task)
        .await
        .map_err(|_| AppError::new("io", "A background task stopped unexpectedly"))?
}

pub fn validate_input(input: &GameInput) -> AppResult<()> {
    let title = input.title.trim();
    if title.is_empty() || title.chars().count() > 500 {
        return Err(AppError::invalid(
            "title",
            "Title must contain between 1 and 500 characters",
        ));
    }
    if input.description.len() > 2_000_000 {
        return Err(AppError::invalid("description", "Description is too large"));
    }
    if input
        .vndb_id
        .as_deref()
        .is_some_and(|id| !valid_vndb_id(id))
    {
        return Err(AppError::invalid("vndbId", "VNDB IDs must look like v123"));
    }
    if let Some(date) = input
        .release_date
        .as_deref()
        .map(str::trim)
        .filter(|date| !date.is_empty())
    {
        Date::parse(date, format_description!("[year]-[month]-[day]"))
            .map_err(|_| AppError::invalid("releaseDate", "Release date must use YYYY-MM-DD"))?;
    }
    if input.launch_arguments.len() > 100
        || input
            .launch_arguments
            .iter()
            .any(|argument| argument.len() > 32_768 || argument.contains('\0'))
    {
        return Err(AppError::invalid(
            "launchArguments",
            "Launch arguments are too large or contain a null byte",
        ));
    }
    if input.custom_tags.len() > 100
        || input
            .custom_tags
            .iter()
            .any(|tag| tag.chars().count() > 100)
    {
        return Err(AppError::invalid(
            "customTags",
            "At most 100 short tags are allowed",
        ));
    }
    if input
        .executable_path
        .as_deref()
        .is_some_and(|path| path.contains('\0'))
    {
        return Err(AppError::invalid(
            "executablePath",
            "Executable path contains a null byte",
        ));
    }
    Ok(())
}

pub fn valid_vndb_id(id: &str) -> bool {
    let Some(number) = id.strip_prefix('v') else {
        return false;
    };
    !number.is_empty()
        && !number.starts_with('0')
        && number.bytes().all(|byte| byte.is_ascii_digit())
}

fn validate_uuid(id: &str) -> AppResult<()> {
    Uuid::parse_str(id)
        .map(|_| ())
        .map_err(|_| AppError::invalid("gameId", "The game ID is invalid"))
}

fn directory_size(root: &Path) -> AppResult<u64> {
    if !root.is_dir() {
        return Ok(0);
    }
    let mut total = 0_u64;
    let mut pending = vec![root.to_owned()];
    while let Some(directory) = pending.pop() {
        for entry in std::fs::read_dir(directory)? {
            let entry = entry?;
            let file_type = entry.file_type()?;
            if file_type.is_symlink() || is_reparse_point(&entry)? {
                continue;
            }
            if file_type.is_dir() {
                pending.push(entry.path());
            } else if file_type.is_file() {
                total = total.saturating_add(entry.metadata()?.len());
            }
        }
    }
    Ok(total)
}

#[cfg(windows)]
fn is_reparse_point(entry: &std::fs::DirEntry) -> AppResult<bool> {
    use std::os::windows::fs::MetadataExt;
    Ok(entry.metadata()?.file_attributes() & 0x400 != 0)
}

#[cfg(not(windows))]
fn is_reparse_point(_entry: &std::fs::DirEntry) -> AppResult<bool> {
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn database() -> Database {
        let path = std::env::temp_dir().join(format!("vnexus-db-{}.sqlite3", Uuid::new_v4()));
        Database::open(path).unwrap()
    }

    fn input(title: &str) -> GameInput {
        GameInput {
            title: title.into(),
            alternate_title: None,
            developer: "Dev".into(),
            description: String::new(),
            release_date: None,
            executable_path: None,
            launch_arguments: vec![],
            launch_in_japanese: false,
            custom_tags: vec!["Romance".into()],
            cover_source: None,
            vndb_id: None,
            discord_disabled: false,
            discord_hide_cover: false,
        }
    }

    #[test]
    fn vndb_ids_are_strict() {
        assert!(valid_vndb_id("v1"));
        assert!(valid_vndb_id("v123456"));
        assert!(!valid_vndb_id("v0"));
        assert!(!valid_vndb_id("V12"));
        assert!(!valid_vndb_id("v12x"));
    }

    #[test]
    fn keyset_pages_do_not_duplicate_games() {
        let db = database();
        for title in ["Gamma", "Alpha", "Beta"] {
            db.create_game(&input(title)).unwrap();
        }
        let mut query = GameListQuery {
            cursor: None,
            limit: 2,
            search: String::new(),
            filter: LibraryFilter::All,
            sort: GameSort::Title,
            direction: SortDirection::Asc,
        };
        let first = db.list_games(&query).unwrap();
        query.cursor = first.next_cursor;
        let second = db.list_games(&query).unwrap();
        assert_eq!(first.filtered_count, 3);
        assert_eq!(
            first
                .items
                .iter()
                .chain(&second.items)
                .map(|game| game.title.as_str())
                .collect::<Vec<_>>(),
            ["Alpha", "Beta", "Gamma"]
        );
    }

    #[test]
    fn playtime_update_is_additive() {
        let db = database();
        let game = db.create_game(&input("Game")).unwrap();
        assert_eq!(db.update_playtime(&game.id, 12, 123).unwrap(), 12);
        assert_eq!(db.update_playtime(&game.id, 8, 124).unwrap(), 20);
    }
}
