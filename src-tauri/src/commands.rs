use crate::{
    config::ConfigStore,
    discord::{DiscordGame, DiscordService},
    error::{AppError, AppResult},
    game_window,
    library::Library,
    models::{
        AppConfig, BootstrapData, GameDetail, GameInput, GameLaunchAction, GameListQuery, GamePage,
        LibraryViewConfig, LinkedGame, RunningGame, StartupMode, Statistics, VndbCharacter,
        VndbContentConfig, VndbOverview, VndbScreenshot, VndbSearchItem, Walkthrough,
        WalkthroughPage,
    },
    session::SessionManager,
    transfers::Transfers,
    translate,
    translator::TranslatorService,
    translator_models::language_name,
    validation::valid_vndb_id,
    vndb::VndbClient,
    walkthrough::WalkthroughFinder,
};
use serde::Deserialize;
use std::{
    path::{Path, PathBuf},
    sync::RwLock,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Manager, State};

mod transfer;
pub use transfer::*;
mod translator;
pub use translator::*;

pub struct AppState {
    pub(crate) library: Library,
    pub(crate) config_store: ConfigStore,
    pub(crate) config: RwLock<AppConfig>,
    pub(crate) config_warning: RwLock<Option<String>>,
    pub(crate) transfers: Transfers,
    pub(crate) vndb: VndbClient,
    pub(crate) sessions: SessionManager,
    pub(crate) discord: DiscordService,
    pub(crate) walkthroughs: WalkthroughFinder,
    pub(crate) translator: TranslatorService,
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
    Ok(BootstrapData {
        app_version: crate::APP_VERSION.into(),
        config,
        stats,
        running_games: state.sessions.list(),
        config_warning: state
            .config_warning
            .read()
            .expect("config warning lock poisoned")
            .clone(),
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigChanges {
    discord_rpc: Option<bool>,
    vndb_content: Option<VndbContentConfig>,
    library_view: Option<LibraryViewConfig>,
    show_fps_counter: Option<bool>,
    startup: Option<StartupMode>,
    close_to_tray: Option<bool>,
    on_game_launch: Option<GameLaunchAction>,
    check_updates: Option<bool>,
    idle_detection: Option<bool>,
}

#[tauri::command]
pub async fn update_config(app: AppHandle, changes: ConfigChanges) -> AppResult<AppConfig> {
    let update_discord = changes.discord_rpc.is_some();
    let saved = save_config(app.clone(), move |config| {
        config.discord_rpc = changes.discord_rpc.unwrap_or(config.discord_rpc);
        if let Some(content) = changes.vndb_content {
            config.vndb_content = content;
        }
        if let Some(view) = changes.library_view {
            config.library_view = view;
        }
        config.show_fps_counter = changes.show_fps_counter.unwrap_or(config.show_fps_counter);
        config.startup = changes.startup.unwrap_or(config.startup);
        config.close_to_tray = changes.close_to_tray.unwrap_or(config.close_to_tray);
        config.on_game_launch = changes.on_game_launch.unwrap_or(config.on_game_launch);
        config.check_updates = changes.check_updates.unwrap_or(config.check_updates);
        config.idle_detection = changes.idle_detection.unwrap_or(config.idle_detection);
    })
    .await?;
    if update_discord {
        tauri::async_runtime::spawn(sync_discord(app));
    }
    Ok(saved)
}

#[tauri::command]
pub async fn reset_config(app: AppHandle, state: State<'_, AppState>) -> AppResult<AppConfig> {
    save_config(app.clone(), |config| {
        let mut defaults = AppConfig {
            window: config.window.clone(),
            ..AppConfig::default()
        };
        defaults.translator.overlay.bounds = config.translator.overlay.bounds.clone();
        *config = defaults;
    })
    .await
    .inspect(|saved| {
        crate::hotkeys::apply(&app, &saved.translator.hotkeys);
        state.translator.config_changed();
        emit_translator_config(&app, None, &saved.translator);
        tauri::async_runtime::spawn(sync_discord(app));
    })
}

async fn save_config(
    app: AppHandle,
    edit: impl FnOnce(&mut AppConfig) + Send + 'static,
) -> AppResult<AppConfig> {
    background(move || {
        let state = app.state::<AppState>();
        let saved = state.config_store.update(&state.config, |config| {
            let previous_startup = config.startup;
            edit(config);
            if previous_startup != config.startup {
                crate::startup::register(config.startup)?;
            }
            Ok(())
        })?;
        *state
            .config_warning
            .write()
            .expect("config warning lock poisoned") = None;
        Ok(saved)
    })
    .await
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
    let mut game = background(move || library.get(&lookup_id).map(with_executable_check)).await?;
    game.running = state.sessions.is_running(&game_id);
    Ok(game)
}

#[tauri::command]
pub async fn get_statistics(state: State<'_, AppState>) -> AppResult<Statistics> {
    const DAILY_HISTORY_SECONDS: i64 = 366 * 24 * 60 * 60;
    let library = state.library.clone();
    let since = time::OffsetDateTime::now_utc().unix_timestamp() - DAILY_HISTORY_SECONDS;
    background(move || library.statistics(since)).await
}

fn with_executable_check(mut game: GameDetail) -> GameDetail {
    game.executable_missing = game
        .executable_path
        .as_deref()
        .is_some_and(|path| !Path::new(path).is_file());
    game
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
            ensure_vndb_unlinked(&state, &id).await?;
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
        if let Err(error) = state
            .library
            .cache_vndb(overview.vndb_id.clone(), "overview", overview.clone())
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
                ensure_vndb_unlinked(&state, &vndb_id).await?;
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
        state
            .library
            .cache_vndb(overview.vndb_id.clone(), "overview", overview)
            .await?;
    }
    if game.executable_path != previous.executable_path {
        schedule_size_refresh(library, &game);
    }
    tauri::async_runtime::spawn(sync_discord(app));
    Ok(with_executable_check(game))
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
pub async fn launch_game(state: State<'_, AppState>, game_id: String) -> AppResult<RunningGame> {
    state.sessions.launch(&game_id).await
}

#[tauri::command]
pub async fn wait_for_game_window(state: State<'_, AppState>, game_id: String) -> AppResult<bool> {
    let deadline = Instant::now() + GAME_WINDOW_TIMEOUT;
    while Instant::now() < deadline && state.sessions.is_running(&game_id) {
        if game_window::main_window_for(&state.sessions.process_ids(&game_id)).is_some() {
            return Ok(true);
        }
        tokio::time::sleep(GAME_WINDOW_POLL).await;
    }
    Ok(false)
}

const GAME_WINDOW_TIMEOUT: Duration = Duration::from_secs(30);
const GAME_WINDOW_POLL: Duration = Duration::from_millis(200);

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
        && let Some(value) = state
            .library
            .cached_vndb(vndb_id.clone(), "overview", None)
            .await?
    {
        return Ok(value);
    }
    let value = state.vndb.overview(&vndb_id).await?;
    state
        .library
        .cache_vndb(vndb_id, "overview", value.clone())
        .await?;
    Ok(value)
}

#[tauri::command]
pub async fn find_walkthrough(
    state: State<'_, AppState>,
    game_id: String,
) -> AppResult<Option<Walkthrough>> {
    let library = state.library.clone();
    let game = background(move || library.get(&game_id)).await?;
    let titles: Vec<&str> = [game.alternate_title.as_deref(), Some(game.title.as_str())]
        .into_iter()
        .flatten()
        .collect();
    state.walkthroughs.find(&titles).await
}

#[tauri::command]
pub async fn get_walkthrough_page(
    state: State<'_, AppState>,
    url: String,
) -> AppResult<WalkthroughPage> {
    state.walkthroughs.page(&url).await
}

#[tauri::command]
pub async fn translate_walkthrough(texts: Vec<String>, target: String) -> AppResult<Vec<String>> {
    if target == "ja" || language_name(&target).is_none() {
        return Err(AppError::invalid("target", "Choose a translation language"));
    }
    if texts.len() > 4096
        || texts.iter().map(String::len).sum::<usize>() > 256 * 1024
        || texts
            .iter()
            .any(|text| text.is_empty() || text.len() > 8 * 1024)
    {
        return Err(AppError::invalid(
            "texts",
            "This walkthrough is too large to translate",
        ));
    }
    let client = translate::client()?;
    let mut translated = Vec::with_capacity(texts.len());
    for batch in texts.chunks(32) {
        let escaped: Vec<String> = batch
            .iter()
            .map(|text| {
                text.replace('&', "&amp;")
                    .replace('<', "&lt;")
                    .replace('>', "&gt;")
            })
            .collect();
        translated.extend(translate::google_batch(&client, &escaped, "ja", &target).await?);
    }
    Ok(translated)
}

#[tauri::command]
pub async fn vndb_get_screenshots(
    state: State<'_, AppState>,
    vndb_id: String,
    refresh: bool,
) -> AppResult<Vec<VndbScreenshot>> {
    validate_vndb_id(&vndb_id)?;
    if !refresh
        && let Some(value) = state
            .library
            .cached_vndb(vndb_id.clone(), "screenshots", None)
            .await?
    {
        return Ok(value);
    }
    let value = state.vndb.screenshots(&vndb_id).await?;
    state
        .library
        .cache_vndb(vndb_id, "screenshots", value.clone())
        .await?;
    Ok(value)
}

#[tauri::command]
pub async fn vndb_screenshot_thumbnail(
    state: State<'_, AppState>,
    url: String,
) -> AppResult<String> {
    state.library.screenshot_thumbnail(&url).await
}

#[tauri::command]
pub async fn vndb_get_characters(
    state: State<'_, AppState>,
    vndb_id: String,
    refresh: bool,
) -> AppResult<Vec<VndbCharacter>> {
    validate_vndb_id(&vndb_id)?;
    if !refresh
        && let Some(value) = state
            .library
            .cached_vndb(
                vndb_id.clone(),
                "characters",
                Some(time::OffsetDateTime::now_utc().unix_timestamp() - 24 * 60 * 60),
            )
            .await?
    {
        return Ok(value);
    }
    let value = state.vndb.characters(&vndb_id).await?;
    state
        .library
        .cache_vndb(vndb_id, "characters", value.clone())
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
    state
        .library
        .refresh_linked_vndb_cache(vndb_id.clone(), overview.clone())
        .await?;
    let updated = state
        .library
        .apply_vndb_overview(&game_id, &overview)
        .await?;
    tauri::async_runtime::spawn(sync_discord(app));
    Ok(updated)
}

#[tauri::command]
pub async fn find_game_by_vndb_id(
    state: State<'_, AppState>,
    vndb_id: String,
) -> AppResult<Option<LinkedGame>> {
    let library = state.library.clone();
    background(move || library.linked_game(&vndb_id)).await
}

async fn ensure_vndb_unlinked(state: &AppState, vndb_id: &str) -> AppResult<()> {
    let library = state.library.clone();
    let vndb_id = vndb_id.to_owned();
    background(move || library.ensure_vndb_unlinked(&vndb_id)).await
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

pub async fn sync_discord(app: AppHandle) {
    let state = app.state::<AppState>();
    let enabled = state
        .config
        .read()
        .expect("config lock poisoned")
        .discord_rpc;
    let running = state.sessions.list();
    let details = state
        .library
        .games(running.iter().map(|game| game.game_id.clone()).collect())
        .await
        .map(|games| running.into_iter().zip(games).collect::<Vec<_>>());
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
