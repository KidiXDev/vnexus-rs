mod steam_covers;

use crate::assets::AssetStore;
use crate::db::{CoverRecord, Database};
use crate::error::{AppError, AppResult};
use crate::models::{
    GameDetail, GameInput, GameListQuery, GamePage, LibraryStats, LinkedGame, Statistics,
    VndbOverview,
};
use crate::validation::{
    MAX_ARGUMENTS, MAX_CUSTOM_TAGS, MAX_DESCRIPTION_BYTES, MAX_PATH_BYTES, MAX_SHORT_TEXT,
    valid_bounded_text, valid_path_text, valid_release_date, valid_string_list, valid_vndb_date,
    valid_vndb_id, valid_web_url, validate_game_id,
};
use serde::{Serialize, de::DeserializeOwned};
use std::path::{Path, PathBuf};
use time::OffsetDateTime;

#[derive(Clone, Debug)]
pub struct Library {
    db: Database,
    assets: AssetStore,
}

impl Library {
    pub fn new(db: Database, assets: AssetStore) -> Self {
        Self { db, assets }
    }

    pub async fn create(&self, input: GameInput) -> AppResult<GameDetail> {
        let _changes = self.assets.changes.lock().await;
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
        let _changes = self.assets.changes.lock().await;
        validate_game_id(id)?;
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
        cover_url: Option<&str>,
    ) -> AppResult<GameDetail> {
        let _changes = self.assets.changes.lock().await;
        validate_game_id(id)?;
        let db = self.db.clone();
        let lookup_id = id.to_owned();
        let existing = blocking(move || db.get_game(&lookup_id)).await?;
        let should_replace_cover = matches!(existing.cover_provenance.as_str(), "none" | "vndb");
        let processed = if should_replace_cover {
            match cover_url {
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
        let _changes = self.assets.changes.lock().await;
        validate_game_id(&id)?;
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
        validate_game_id(id)?;
        self.db.get_game(id)
    }

    pub fn list(&self, query: &GameListQuery) -> AppResult<GamePage> {
        self.db.list_games(query)
    }

    pub fn stats(&self) -> AppResult<LibraryStats> {
        self.db.stats()
    }

    pub fn statistics(&self, daily_since: i64) -> AppResult<Statistics> {
        self.db.statistics(daily_since)
    }

    pub async fn cached_vndb<T>(
        &self,
        vndb_id: String,
        section: &'static str,
        minimum_fetched_at: Option<i64>,
    ) -> AppResult<Option<T>>
    where
        T: DeserializeOwned + Send + 'static,
    {
        let db = self.db.clone();
        blocking(move || db.latest_vndb_cache(&vndb_id, section, minimum_fetched_at)).await
    }

    pub async fn cache_vndb<T>(
        &self,
        vndb_id: String,
        section: &'static str,
        value: T,
    ) -> AppResult<()>
    where
        T: Serialize + Send + 'static,
    {
        let db = self.db.clone();
        blocking(move || {
            db.set_vndb_cache_for_linked(
                &vndb_id,
                section,
                &value,
                OffsetDateTime::now_utc().unix_timestamp(),
            )
        })
        .await
    }

    pub async fn refresh_linked_vndb_cache<T>(&self, vndb_id: String, overview: T) -> AppResult<()>
    where
        T: Serialize + Send + 'static,
    {
        let db = self.db.clone();
        blocking(move || {
            db.refresh_linked_vndb_cache(
                &vndb_id,
                &overview,
                OffsetDateTime::now_utc().unix_timestamp(),
            )
        })
        .await
    }

    pub async fn games(&self, ids: Vec<String>) -> AppResult<Vec<GameDetail>> {
        let db = self.db.clone();
        blocking(move || ids.into_iter().map(|id| db.get_game(&id)).collect()).await
    }

    pub fn import_index(&self) -> AppResult<crate::db::ImportIndex> {
        self.db.import_index()
    }

    pub fn linked_game(&self, vndb_id: &str) -> AppResult<Option<LinkedGame>> {
        if !valid_vndb_id(vndb_id) {
            return Err(AppError::invalid("vndbId", "VNDB IDs must look like v123"));
        }
        self.db.game_linked_to(vndb_id)
    }

    pub fn ensure_vndb_unlinked(&self, vndb_id: &str) -> AppResult<()> {
        match self.linked_game(vndb_id)? {
            Some(game) if game.hidden => Err(AppError::new(
                "duplicate_game",
                "This game is already in your library. Use the Hidden Games filter to find it.",
            )
            .with_field("vndbId")),
            Some(game) => Err(AppError::new(
                "duplicate_game",
                format!("“{}” is already in your library", game.title),
            )
            .with_field("vndbId")),
            None => Ok(()),
        }
    }

    pub fn favorite(&self, id: &str, favorite: bool) -> AppResult<()> {
        validate_game_id(id)?;
        self.db.set_favorite(id, favorite)
    }

    pub fn set_hidden(&self, id: &str, hidden: bool) -> AppResult<()> {
        validate_game_id(id)?;
        self.db.set_hidden(id, hidden)
    }

    pub fn game_translator(
        &self,
        id: &str,
    ) -> AppResult<crate::translator::models::GameTranslatorSettings> {
        validate_game_id(id)?;
        self.db.game_translator(id)
    }

    pub fn game_executables(&self) -> AppResult<Vec<crate::db::GameExecutable>> {
        self.db.game_executables()
    }

    pub fn set_game_translator(
        &self,
        id: &str,
        settings: &crate::translator::models::GameTranslatorSettings,
    ) -> AppResult<()> {
        validate_game_id(id)?;
        self.db.set_game_translator(id, settings)
    }

    pub async fn screenshot_thumbnail(&self, url: &str) -> AppResult<String> {
        self.assets.screenshot_thumbnail(url).await
    }

    pub fn delete(&self, id: &str) -> AppResult<()> {
        let _changes = self.assets.changes.blocking_lock();
        validate_game_id(id)?;
        let screenshots = self
            .db
            .exclusive_screenshot_urls(id)
            .unwrap_or_else(|error| {
                log::warn!("screenshot cleanup lookup failed for {id}: {error}");
                Vec::new()
            });
        self.db.delete_game(id)?;
        if let Err(error) = self.assets.remove_game(id) {
            log::warn!("orphaned cover cleanup failed for {id}: {error}");
        }
        if let Err(error) = self.assets.remove_screenshot_thumbnails(&screenshots) {
            log::warn!("screenshot thumbnail cleanup failed for {id}: {error}");
        }
        Ok(())
    }

    pub fn clear(&self) -> AppResult<()> {
        let _changes = self.assets.changes.blocking_lock();
        self.db.clear()?;
        if let Err(error) = self.assets.clear() {
            log::warn!("cover cleanup after clearing the library failed: {error}");
        }
        Ok(())
    }

    pub fn remove_orphaned_assets(&self) -> AppResult<()> {
        let games = self.db.game_inventory()?;
        self.assets
            .remove_orphaned_games(|id| games.contains_key(id))
    }

    pub async fn refresh_install_size(&self, id: String) -> AppResult<Option<u64>> {
        validate_game_id(&id)?;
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

pub(crate) async fn blocking<T: Send + 'static>(
    task: impl FnOnce() -> AppResult<T> + Send + 'static,
) -> AppResult<T> {
    crate::run_blocking(task, |_| {
        AppError::new("io", "A background task stopped unexpectedly")
    })
    .await
}

pub fn validate_input(input: &GameInput) -> AppResult<()> {
    let title = input.title.trim();
    if !valid_bounded_text(title, MAX_SHORT_TEXT, false) {
        return Err(AppError::invalid(
            "title",
            "Title must contain between 1 and 500 characters",
        ));
    }
    if input.description.len() > MAX_DESCRIPTION_BYTES {
        return Err(AppError::invalid("description", "Description is too large"));
    }
    if input
        .vndb_id
        .as_deref()
        .is_some_and(|id| !valid_vndb_id(id))
    {
        return Err(AppError::invalid("vndbId", "VNDB IDs must look like v123"));
    }
    if input.steam_app_id == Some(0) {
        return Err(AppError::invalid("steamAppId", "Steam app ID is invalid"));
    }
    let valid_date = if input.vndb_id.is_some() {
        valid_vndb_date
    } else {
        valid_release_date
    };
    if let Some(date) = input
        .release_date
        .as_deref()
        .map(str::trim)
        .filter(|date| !date.is_empty())
        && !valid_date(date)
    {
        return Err(AppError::invalid(
            "releaseDate",
            "Release date must use YYYY-MM-DD",
        ));
    }
    for (field, value) in [
        ("alternateTitle", input.alternate_title.as_deref()),
        ("developer", Some(input.developer.as_str())),
    ] {
        if value.is_some_and(|value| !valid_bounded_text(value, MAX_SHORT_TEXT, true)) {
            return Err(AppError::invalid(
                field,
                "Text is longer than 500 characters",
            ));
        }
    }
    for (field, value) in [
        ("executablePath", input.executable_path.as_deref()),
        ("coverSource", input.cover_source.as_deref()),
    ] {
        if value.is_some_and(|value| !valid_path_text(value)) {
            return Err(AppError::invalid(
                field,
                "The path is too large or contains a null byte",
            ));
        }
    }
    if input.launch_arguments.len() > MAX_ARGUMENTS
        || input
            .launch_arguments
            .iter()
            .any(|argument| argument.len() > MAX_PATH_BYTES || argument.contains('\0'))
    {
        return Err(AppError::invalid(
            "launchArguments",
            "Launch arguments are too large or contain a null byte",
        ));
    }
    if input
        .walkthrough_url
        .as_deref()
        .map(str::trim)
        .is_some_and(|url| !url.is_empty() && !valid_web_url(url))
    {
        return Err(AppError::invalid(
            "walkthroughUrl",
            "Walkthrough link must be a valid HTTPS URL",
        ));
    }
    if !valid_string_list(&input.custom_tags, MAX_CUSTOM_TAGS) {
        return Err(AppError::invalid(
            "customTags",
            "At most 100 short tags are allowed",
        ));
    }
    Ok(())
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
    use crate::models::{GameSort, LibraryFilter, SortDirection};
    use uuid::Uuid;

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
            walkthrough_url: None,
            steam_app_id: None,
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
    fn only_linked_games_may_have_a_partial_release_date() {
        for date in ["TBA", "2004", "2004-07"] {
            let mut game = input("Undated");
            game.release_date = Some(date.into());
            assert!(validate_input(&game).is_err(), "{date}");
            game.vndb_id = Some("v17".into());
            validate_input(&game).unwrap();
        }
    }

    #[test]
    fn custom_walkthrough_links_are_stored_cleared_and_validated() {
        let db = database();
        let mut game = input("Guide");
        game.walkthrough_url = Some(" https://example.com/guide ".into());
        validate_input(&game).unwrap();
        let created = db.create_game(&game).unwrap();
        assert_eq!(
            db.get_game(&created.id).unwrap().walkthrough_url.as_deref(),
            Some("https://example.com/guide")
        );
        game.walkthrough_url = Some(String::new());
        validate_input(&game).unwrap();
        let cleared = db.update_game_with_cover(&created.id, &game, None).unwrap();
        assert_eq!(cleared.walkthrough_url, None);
        for rejected in ["http://example.com/guide", "javascript:alert(1)", "guide"] {
            game.walkthrough_url = Some(rejected.into());
            assert!(validate_input(&game).is_err(), "{rejected}");
        }
    }

    #[test]
    fn vndb_entries_can_only_be_added_once() {
        let db = database();
        let assets_root = std::env::temp_dir().join(format!("vnexus-assets-{}", Uuid::new_v4()));
        let library = Library::new(
            db.clone(),
            AssetStore::new(assets_root, reqwest::Client::new()).unwrap(),
        );
        library.ensure_vndb_unlinked("v17").unwrap();
        let game = db
            .create_game(&GameInput {
                vndb_id: Some("v17".into()),
                ..input("Ever17")
            })
            .unwrap();

        let error = library.ensure_vndb_unlinked("v17").unwrap_err();
        assert_eq!(error.code, "duplicate_game");
        assert!(error.message.contains("Ever17"));
        assert_eq!(
            library.linked_game("v17").unwrap().map(|linked| linked.id),
            Some(game.id)
        );
        assert!(library.linked_game("not-an-id").is_err());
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
        assert_eq!(first.filtered_count, Some(3));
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
        let game = db
            .create_game(&GameInput {
                custom_tags: vec!["Romance".into(), "Drama".into()],
                ..input("Game")
            })
            .unwrap();
        assert_eq!(db.update_playtime(&game.id, 100, 12, 123).unwrap(), 12);
        assert_eq!(db.update_playtime(&game.id, 100, 8, 124).unwrap(), 20);
        assert_eq!(db.update_playtime(&game.id, 5000, 30, 5030).unwrap(), 50);
        let stats = db.statistics(0).unwrap();
        assert_eq!(stats.session_count, 2);
        assert_eq!(stats.tracked_seconds, 50);
        assert_eq!(stats.longest_session_seconds, 30);
        assert_eq!(stats.played_count, 1);
        assert_eq!(stats.by_hour.iter().sum::<u64>(), 50);
        assert_eq!(stats.by_weekday.iter().sum::<u64>(), 50);
        assert_eq!(stats.daily.iter().map(|day| day.seconds).sum::<u64>(), 50);
        assert_eq!(stats.top_tags.len(), 2);
        assert!(stats.top_tags.iter().all(|tag| tag.playtime_seconds == 50));
        assert_eq!(stats.recent_sessions[0].started_at, 5000);
    }
}
