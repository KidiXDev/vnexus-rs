use crate::{
    config::ConfigStore,
    db::Database,
    discord::{DiscordGame, DiscordService},
    error::{AppError, AppResult},
    library::{Library, valid_vndb_id},
    migration::{LegacyPaths, detect_legacy, legacy_fingerprint, migrate_legacy_with_progress},
    models::{
        AppConfig, BootstrapData, ConflictPolicy, GameDetail, GameInput, GameListQuery, GamePage,
        LegacyMigrationPreview, PackagePreview, RunningGame, TransferProgress, TransferReport,
        VndbCharacter, VndbOverview, VndbScreenshot, VndbSearchItem,
    },
    packages::{
        export_package_with_progress, import_package_with_progress, inspect_package,
        package_game_ids,
    },
    session::SessionManager,
    vndb::VndbClient,
};
use serde::{Serialize, de::DeserializeOwned};
use std::{path::PathBuf, sync::RwLock};
use tauri::{AppHandle, Manager, State, ipc::Channel};

pub struct AppState {
    pub(crate) library: Library,
    pub(crate) config_store: ConfigStore,
    pub(crate) config: RwLock<AppConfig>,
    pub(crate) config_warning: RwLock<Option<String>>,
    pub(crate) legacy: LegacyPaths,
    pub(crate) vndb: VndbClient,
    pub(crate) sessions: SessionManager,
    pub(crate) discord: DiscordService,
}

pub async fn background<T, F>(task: F) -> AppResult<T>
where
    T: Send + 'static,
    F: FnOnce() -> AppResult<T> + Send + 'static,
{
    tokio::task::spawn_blocking(task).await.map_err(|error| {
        log::error!("background task failed: {error}");
        AppError::new("io", "A background operation stopped unexpectedly")
    })?
}

#[tauri::command]
pub async fn bootstrap(state: State<'_, AppState>) -> AppResult<BootstrapData> {
    let config = state.config.read().expect("config lock poisoned").clone();
    let library = state.library.clone();
    let stats = background(move || library.stats()).await?;
    let legacy = if stats.game_count == 0 {
        let paths = state.legacy.clone();
        let database = state.library.database().clone();
        let dismissed_fingerprint = config.legacy_prompt_dismissed.clone();
        background(move || {
            let dismissed = legacy_fingerprint(&paths)?
                .is_some_and(|fingerprint| Some(fingerprint) == dismissed_fingerprint);
            detect_legacy(&paths, &database, dismissed)
        })
        .await?
    } else {
        LegacyMigrationPreview {
            dismissed: config.legacy_prompt_dismissed.is_some(),
            ..Default::default()
        }
    };
    Ok(BootstrapData {
        app_version: env!("CARGO_PKG_VERSION").into(),
        config,
        stats,
        running_games: state.sessions.list(),
        legacy_migration: legacy,
        config_warning: state
            .config_warning
            .read()
            .expect("config warning lock poisoned")
            .clone(),
    })
}

#[tauri::command]
pub fn get_config(state: State<'_, AppState>) -> AppConfig {
    state.config.read().expect("config lock poisoned").clone()
}

#[tauri::command]
pub async fn update_config(
    app: AppHandle,
    state: State<'_, AppState>,
    config: AppConfig,
) -> AppResult<AppConfig> {
    save_config(&state, config).await.inspect(|_| {
        tauri::async_runtime::spawn(sync_discord(app));
    })
}

#[tauri::command]
pub async fn reset_config(app: AppHandle, state: State<'_, AppState>) -> AppResult<AppConfig> {
    save_config(&state, AppConfig::default())
        .await
        .inspect(|_| {
            tauri::async_runtime::spawn(sync_discord(app));
        })
}

async fn save_config(state: &AppState, config: AppConfig) -> AppResult<AppConfig> {
    let store = state.config_store.clone();
    let saved = background(move || store.save(config)).await?;
    *state.config.write().expect("config lock poisoned") = saved.clone();
    *state
        .config_warning
        .write()
        .expect("config warning lock poisoned") = None;
    Ok(saved)
}

#[tauri::command]
pub async fn list_games(state: State<'_, AppState>, query: GameListQuery) -> AppResult<GamePage> {
    let library = state.library.clone();
    let mut page = background(move || library.list(&query)).await?;
    for game in &mut page.items {
        game.running = state.sessions.is_running(&game.id);
    }
    Ok(page)
}

#[tauri::command]
pub async fn get_game(state: State<'_, AppState>, game_id: String) -> AppResult<GameDetail> {
    let library = state.library.clone();
    let lookup_id = game_id.clone();
    let mut game = background(move || library.get(&lookup_id)).await?;
    game.running = state.sessions.is_running(&game_id);
    Ok(game)
}

#[tauri::command]
pub async fn create_game(
    app: AppHandle,
    state: State<'_, AppState>,
    mut input: GameInput,
) -> AppResult<GameDetail> {
    let mut linked_cover_is_vndb = false;
    let overview = match input.vndb_id.clone() {
        Some(id) => {
            let overview = state.vndb.overview(&id).await?;
            fill_linked_input(&mut input, &overview);
            linked_cover_is_vndb = input.cover_source.as_deref()
                == overview.image.as_ref().map(|image| image.url.as_str());
            Some(overview)
        }
        None => None,
    };
    let library = state.library.clone();
    let mut game = library.create(input).await?;
    if let Some(overview) = overview.as_ref() {
        let linked = if linked_cover_is_vndb {
            library
                .link_existing_cover_to_vndb(game.id.clone(), overview.clone())
                .await
        } else {
            library.apply_vndb_overview(&game.id, overview).await
        };
        game = match linked {
            Ok(game) => game,
            Err(error) => {
                let cleanup = library.clone();
                let cleanup_id = game.id.clone();
                let _ = background(move || cleanup.delete(&cleanup_id)).await;
                return Err(error);
            }
        };
        if let Err(error) = cache_for_vndb(
            state.library.database().clone(),
            overview.vndb_id.clone(),
            "overview",
            overview.clone(),
        )
        .await
        {
            log::debug!("linked overview cache fan-out failed: {error}");
        }
    }
    schedule_size_refresh(library, &game);
    tauri::async_runtime::spawn(sync_discord(app));
    Ok(game)
}

#[tauri::command]
pub async fn update_game(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
    mut input: GameInput,
) -> AppResult<GameDetail> {
    let previous = {
        let library = state.library.clone();
        let id = game_id.clone();
        background(move || library.get(&id)).await?
    };
    let mut newly_linked = None;
    match previous.vndb_id.as_deref() {
        Some(vndb_id) => {
            if input.vndb_id.as_deref() != Some(vndb_id) {
                return Err(AppError::invalid(
                    "vndbId",
                    "A linked VNDB identity cannot be changed or removed",
                ));
            }
            input.title.clone_from(&previous.title);
            input.alternate_title.clone_from(&previous.alternate_title);
            input.developer.clone_from(&previous.developer);
            input.description.clone_from(&previous.description);
            input.release_date.clone_from(&previous.release_date);
        }
        None => {
            if let Some(vndb_id) = input.vndb_id.clone() {
                let overview = state.vndb.overview(&vndb_id).await?;
                fill_linked_input(&mut input, &overview);
                let cover_is_vndb = input.cover_source.as_deref()
                    == overview.image.as_ref().map(|image| image.url.as_str());
                newly_linked = Some((overview, cover_is_vndb));
            }
        }
    }
    let library = state.library.clone();
    let mut game = library.update(&game_id, input).await?;
    if let Some((overview, cover_is_vndb)) = newly_linked {
        game = if cover_is_vndb {
            library
                .link_existing_cover_to_vndb(game_id.clone(), overview.clone())
                .await?
        } else {
            library.apply_vndb_overview(&game_id, &overview).await?
        };
        cache_for_vndb(
            state.library.database().clone(),
            overview.vndb_id.clone(),
            "overview",
            overview,
        )
        .await?;
    }
    if game.executable_path != previous.executable_path {
        schedule_size_refresh(library, &game);
    }
    tauri::async_runtime::spawn(sync_discord(app));
    Ok(game)
}

fn schedule_size_refresh(library: Library, game: &GameDetail) {
    if game.executable_path.is_some() {
        let game_id = game.id.clone();
        tauri::async_runtime::spawn(async move {
            if let Err(error) = library.refresh_install_size(game_id).await {
                log::debug!("install-size refresh failed: {error}");
            }
        });
    }
}

#[tauri::command]
pub async fn delete_game(state: State<'_, AppState>, game_id: String) -> AppResult<()> {
    if state.sessions.is_busy(&game_id) {
        return Err(AppError::new(
            "already_running",
            "Stop the game before removing it",
        ));
    }
    let library = state.library.clone();
    background(move || library.delete(&game_id)).await
}

#[tauri::command]
pub async fn set_game_favorite(
    state: State<'_, AppState>,
    game_id: String,
    favorite: bool,
) -> AppResult<()> {
    let library = state.library.clone();
    background(move || library.favorite(&game_id, favorite)).await
}

#[tauri::command]
pub async fn refresh_install_size(
    state: State<'_, AppState>,
    game_id: String,
) -> AppResult<Option<u64>> {
    state.library.refresh_install_size(game_id).await
}

#[tauri::command]
pub async fn open_game_folder(state: State<'_, AppState>, game_id: String) -> AppResult<()> {
    let library = state.library.clone();
    let game = background(move || library.get(&game_id)).await?;
    let folder = game
        .executable_path
        .as_deref()
        .map(PathBuf::from)
        .and_then(|path| path.parent().map(PathBuf::from))
        .filter(|path| path.is_dir())
        .ok_or_else(|| AppError::not_found("Game folder"))?;
    tauri_plugin_opener::open_path(folder, None::<&str>).map_err(|error| {
        log::error!("failed to open game folder: {error}");
        AppError::new("io", "Windows could not open the game folder")
    })
}

#[tauri::command]
pub async fn clear_library(state: State<'_, AppState>) -> AppResult<()> {
    if state.sessions.has_busy_sessions() {
        return Err(AppError::new(
            "already_running",
            "Stop all running games before clearing the library",
        ));
    }
    let library = state.library.clone();
    background(move || library.clear()).await
}

#[tauri::command]
pub async fn launch_game(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
) -> AppResult<RunningGame> {
    let running = state.sessions.launch(&game_id).await?;
    sync_discord(app).await;
    Ok(running)
}

#[tauri::command]
pub async fn stop_game(state: State<'_, AppState>, game_id: String) -> AppResult<()> {
    state.sessions.stop(&game_id).await
}

#[tauri::command]
pub fn list_running_games(state: State<'_, AppState>) -> Vec<RunningGame> {
    state.sessions.list()
}

#[tauri::command]
pub async fn vndb_search(
    state: State<'_, AppState>,
    query: String,
) -> AppResult<Vec<VndbSearchItem>> {
    state.vndb.search(&query).await
}

#[tauri::command]
pub async fn vndb_get_overview(
    state: State<'_, AppState>,
    vndb_id: String,
    refresh: bool,
) -> AppResult<VndbOverview> {
    validate_vndb_id(&vndb_id)?;
    if !refresh
        && let Some(value) = cached_for_vndb(
            state.library.database().clone(),
            vndb_id.clone(),
            "overview",
            None,
        )
        .await?
    {
        return Ok(value);
    }
    let value = state.vndb.overview(&vndb_id).await?;
    cache_for_vndb(
        state.library.database().clone(),
        vndb_id,
        "overview",
        value.clone(),
    )
    .await?;
    Ok(value)
}

#[tauri::command]
pub async fn vndb_get_screenshots(
    state: State<'_, AppState>,
    vndb_id: String,
    refresh: bool,
) -> AppResult<Vec<VndbScreenshot>> {
    validate_vndb_id(&vndb_id)?;
    if !refresh
        && let Some(value) = cached_for_vndb(
            state.library.database().clone(),
            vndb_id.clone(),
            "screenshots",
            None,
        )
        .await?
    {
        return Ok(value);
    }
    let value = state.vndb.screenshots(&vndb_id).await?;
    cache_for_vndb(
        state.library.database().clone(),
        vndb_id,
        "screenshots",
        value.clone(),
    )
    .await?;
    Ok(value)
}

#[tauri::command]
pub async fn vndb_get_characters(
    state: State<'_, AppState>,
    vndb_id: String,
    refresh: bool,
) -> AppResult<Vec<VndbCharacter>> {
    validate_vndb_id(&vndb_id)?;
    if !refresh
        && let Some(value) = cached_for_vndb(
            state.library.database().clone(),
            vndb_id.clone(),
            "characters",
            Some(24 * 60 * 60),
        )
        .await?
    {
        return Ok(value);
    }
    let value = state.vndb.characters(&vndb_id).await?;
    cache_for_vndb(
        state.library.database().clone(),
        vndb_id,
        "characters",
        value.clone(),
    )
    .await?;
    Ok(value)
}

#[tauri::command]
pub async fn refresh_game_from_vndb(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
) -> AppResult<GameDetail> {
    let game = {
        let library = state.library.clone();
        let id = game_id.clone();
        background(move || library.get(&id)).await?
    };
    let vndb_id = game
        .vndb_id
        .ok_or_else(|| AppError::invalid("vndbId", "This game is not linked to VNDB"))?;
    let overview = state.vndb.overview(&vndb_id).await?;
    let database = state.library.database().clone();
    let cache_vndb_id = vndb_id.clone();
    let cache_overview = overview.clone();
    background(move || {
        database.refresh_linked_vndb_cache(
            &cache_vndb_id,
            &cache_overview,
            time::OffsetDateTime::now_utc().unix_timestamp(),
        )
    })
    .await?;
    let updated = state
        .library
        .apply_vndb_overview(&game_id, &overview)
        .await?;
    tauri::async_runtime::spawn(sync_discord(app));
    Ok(updated)
}

async fn cached_for_vndb<T>(
    database: Database,
    vndb_id: String,
    section: &'static str,
    max_age_seconds: Option<i64>,
) -> AppResult<Option<T>>
where
    T: DeserializeOwned + Send + 'static,
{
    background(move || {
        let now = time::OffsetDateTime::now_utc().unix_timestamp();
        let minimum = max_age_seconds.map(|age| now.saturating_sub(age));
        database.latest_vndb_cache(&vndb_id, section, minimum)
    })
    .await
}

async fn cache_for_vndb<T>(
    database: Database,
    vndb_id: String,
    section: &'static str,
    value: T,
) -> AppResult<()>
where
    T: Serialize + Send + 'static,
{
    background(move || {
        let now = time::OffsetDateTime::now_utc().unix_timestamp();
        database.set_vndb_cache_for_linked(&vndb_id, section, &value, now)
    })
    .await
}

fn validate_vndb_id(id: &str) -> AppResult<()> {
    valid_vndb_id(id)
        .then_some(())
        .ok_or_else(|| AppError::invalid("vndbId", "VNDB IDs must look like v123"))
}

fn is_full_date(value: &str) -> bool {
    value.len() == 10
        && value.as_bytes()[4] == b'-'
        && value.as_bytes()[7] == b'-'
        && value
            .bytes()
            .enumerate()
            .all(|(index, byte)| matches!(index, 4 | 7) || byte.is_ascii_digit())
}

fn fill_linked_input(input: &mut GameInput, overview: &VndbOverview) {
    input.title.clone_from(&overview.title);
    input.alternate_title.clone_from(&overview.alternate_title);
    input.developer = overview.developers.join(", ");
    input.description.clone_from(&overview.description);
    input.release_date = overview
        .released
        .as_ref()
        .filter(|date| is_full_date(date))
        .cloned();
    if input.cover_source.is_none() {
        input.cover_source = overview.image.as_ref().map(|image| image.url.clone());
    }
}

#[tauri::command]
pub async fn detect_legacy_library(
    state: State<'_, AppState>,
) -> AppResult<LegacyMigrationPreview> {
    let paths = state.legacy.clone();
    let database = state.library.database().clone();
    let dismissed_fingerprint = state
        .config
        .read()
        .expect("config lock poisoned")
        .legacy_prompt_dismissed
        .clone();
    background(move || {
        let dismissed = legacy_fingerprint(&paths)?
            .is_some_and(|fingerprint| Some(fingerprint) == dismissed_fingerprint);
        detect_legacy(&paths, &database, dismissed)
    })
    .await
}

#[tauri::command]
pub async fn migrate_legacy_library(
    state: State<'_, AppState>,
    source_dir: Option<String>,
    progress: Channel<TransferProgress>,
) -> AppResult<TransferReport> {
    let paths = source_dir.map_or_else(|| state.legacy.clone(), LegacyPaths::from_root);
    let database = state.library.database().clone();
    let assets = state.library.assets().clone();
    let config_store = state.config_store.clone();
    let report = background(move || {
        migrate_legacy_with_progress(&paths, &database, &assets, &config_store, |value| {
            progress
                .send(value)
                .map_err(|_| AppError::new("io", "The migration was cancelled"))
        })
    })
    .await?;
    let store = state.config_store.clone();
    let loaded = background(move || store.load()).await?;
    *state.config.write().expect("config lock poisoned") = loaded.config;
    *state
        .config_warning
        .write()
        .expect("config warning lock poisoned") = loaded.warning;
    Ok(report)
}

#[tauri::command]
pub async fn dismiss_legacy_prompt(state: State<'_, AppState>, permanent: bool) -> AppResult<()> {
    if permanent {
        let paths = state.legacy.clone();
        let fingerprint = background(move || legacy_fingerprint(&paths)).await?;
        let mut config = state.config.read().expect("config lock poisoned").clone();
        config.legacy_prompt_dismissed = fingerprint;
        save_config(&state, config).await?;
    }
    Ok(())
}

#[tauri::command]
pub async fn inspect_library_package(
    state: State<'_, AppState>,
    path: String,
) -> AppResult<PackagePreview> {
    let database = state.library.database().clone();
    background(move || inspect_package(PathBuf::from(path).as_path(), &database)).await
}

#[tauri::command]
pub async fn import_library_package(
    state: State<'_, AppState>,
    path: String,
    policy: ConflictPolicy,
    progress: Channel<TransferProgress>,
) -> AppResult<TransferReport> {
    let path = PathBuf::from(path);
    if matches!(policy, ConflictPolicy::Replace) {
        let inspect_path = path.clone();
        let affected = background(move || package_game_ids(&inspect_path)).await?;
        if affected.iter().any(|id| state.sessions.is_busy(id)) {
            return Err(AppError::new(
                "already_running",
                "Stop affected running games before replacing package records",
            ));
        }
    }
    let database = state.library.database().clone();
    let assets = state.library.assets().clone();
    background(move || {
        import_package_with_progress(&path, &database, &assets, policy, |value| {
            progress
                .send(value)
                .map_err(|_| AppError::new("io", "The package import was cancelled"))
        })
    })
    .await
}

#[tauri::command]
pub async fn export_library_package(
    state: State<'_, AppState>,
    path: String,
    progress: Channel<TransferProgress>,
) -> AppResult<()> {
    let database = state.library.database().clone();
    let assets = state.library.assets().clone();
    background(move || {
        export_package_with_progress(PathBuf::from(path).as_path(), &database, &assets, |value| {
            progress
                .send(value)
                .map_err(|_| AppError::new("io", "The package export was cancelled"))
        })
        .map(|_| ())
    })
    .await
}

pub async fn sync_discord(app: AppHandle) {
    let state = app.state::<AppState>();
    let enabled = state
        .config
        .read()
        .expect("config lock poisoned")
        .discord_rpc;
    let running = state.sessions.list();
    let database = state.library.database().clone();
    let details = background(move || {
        running
            .into_iter()
            .map(|running| {
                database
                    .get_game(&running.game_id)
                    .map(|game| (running, game))
            })
            .collect::<AppResult<Vec<_>>>()
    })
    .await;
    match details {
        Ok(details) => state.discord.sync(
            enabled,
            details
                .into_iter()
                .map(|(running, game)| DiscordGame {
                    game_id: game.id,
                    title: game.title,
                    started_at: running.started_at,
                    cover_url: (game.cover_provenance == "vndb")
                        .then_some(game.cover_source)
                        .flatten(),
                    disabled: game.discord_disabled,
                    hide_cover: game.discord_hide_cover,
                })
                .collect(),
        ),
        Err(error) => log::debug!("Discord state refresh failed: {error}"),
    }
}
