use crate::{
    app::{AppState, background, sync_discord},
    error::{AppError, AppResult},
    library::Library,
    models::{GameDetail, GameInput, GameListQuery, GamePage, Statistics, VndbOverview},
};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, State};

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
    let link = if let Some(id) = input.vndb_id.clone() {
        Some(prepare_vndb_link(&state, &id, &mut input).await?)
    } else {
        None
    };
    let library = state.library.clone();
    let mut game = library.create(input).await?;
    if let Some((overview, cover_is_vndb)) = link {
        game = match apply_vndb_link(&library, &game.id, &overview, cover_is_vndb).await {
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
            .cache_vndb(overview.vndb_id.clone(), "overview", overview)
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
                newly_linked = Some(prepare_vndb_link(&state, &vndb_id, &mut input).await?);
            }
        }
    }
    let library = state.library.clone();
    let mut game = library.update(&game_id, input).await?;
    if let Some((overview, cover_is_vndb)) = newly_linked {
        game = apply_vndb_link(&library, &game_id, &overview, cover_is_vndb).await?;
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
pub async fn set_game_hidden(
    state: State<'_, AppState>,
    game_id: String,
    hidden: bool,
) -> AppResult<()> {
    let library = state.library.clone();
    background(move || library.set_hidden(&game_id, hidden)).await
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

async fn prepare_vndb_link(
    state: &AppState,
    vndb_id: &str,
    input: &mut GameInput,
) -> AppResult<(VndbOverview, bool)> {
    let library = state.library.clone();
    let lookup_id = vndb_id.to_owned();
    background(move || library.ensure_vndb_unlinked(&lookup_id)).await?;
    let overview = state.vndb.overview(vndb_id).await?;
    fill_linked_input(input, &overview);
    let cover_is_vndb =
        input.cover_source.as_deref() == overview.image.as_ref().map(|image| image.url.as_str());
    Ok((overview, cover_is_vndb))
}

async fn apply_vndb_link(
    library: &Library,
    game_id: &str,
    overview: &VndbOverview,
    cover_is_vndb: bool,
) -> AppResult<GameDetail> {
    if cover_is_vndb {
        library
            .link_existing_cover_to_vndb(game_id.to_owned(), overview.clone())
            .await
    } else {
        library.apply_vndb_overview(game_id, overview).await
    }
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
