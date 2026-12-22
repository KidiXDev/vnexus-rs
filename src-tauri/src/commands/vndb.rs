use crate::{
    app::{AppState, background, sync_discord},
    error::{AppError, AppResult},
    models::{GameDetail, LinkedGame, VndbCharacter, VndbOverview, VndbScreenshot, VndbSearchItem},
    validation::valid_vndb_id,
};
use tauri::{AppHandle, State};

#[tauri::command]
pub async fn vndb_search(
    state: State<'_, AppState>,
    query: String,
) -> AppResult<Vec<VndbSearchItem>> {
    state.vndb.search(&query).await
}

pub(crate) async fn load_overview(
    state: &AppState,
    vndb_id: &str,
    refresh: bool,
) -> AppResult<VndbOverview> {
    validate_vndb_id(vndb_id)?;
    if !refresh
        && let Some(value) = state
            .library
            .cached_vndb(vndb_id.to_owned(), "overview", None)
            .await?
    {
        return Ok(value);
    }
    let value = state.vndb.overview(vndb_id).await?;
    state
        .library
        .cache_vndb(vndb_id.to_owned(), "overview", value.clone())
        .await?;
    Ok(value)
}

pub(crate) async fn load_screenshots(
    state: &AppState,
    vndb_id: &str,
    refresh: bool,
) -> AppResult<Vec<VndbScreenshot>> {
    validate_vndb_id(vndb_id)?;
    if !refresh
        && let Some(value) = state
            .library
            .cached_vndb(vndb_id.to_owned(), "screenshots", None)
            .await?
    {
        return Ok(value);
    }
    let value = state.vndb.screenshots(vndb_id).await?;
    state
        .library
        .cache_vndb(vndb_id.to_owned(), "screenshots", value.clone())
        .await?;
    Ok(value)
}

pub(crate) async fn load_characters(
    state: &AppState,
    vndb_id: &str,
    refresh: bool,
) -> AppResult<Vec<VndbCharacter>> {
    validate_vndb_id(vndb_id)?;
    if !refresh
        && let Some(value) = state
            .library
            .cached_vndb(
                vndb_id.to_owned(),
                "characters",
                Some(time::OffsetDateTime::now_utc().unix_timestamp() - 24 * 60 * 60),
            )
            .await?
    {
        return Ok(value);
    }
    let value = state.vndb.characters(vndb_id).await?;
    state
        .library
        .cache_vndb(vndb_id.to_owned(), "characters", value.clone())
        .await?;
    Ok(value)
}

#[tauri::command]
pub async fn vndb_get_overview(
    state: State<'_, AppState>,
    vndb_id: String,
    refresh: bool,
) -> AppResult<VndbOverview> {
    load_overview(&state, &vndb_id, refresh).await
}

#[tauri::command]
pub async fn vndb_get_screenshots(
    state: State<'_, AppState>,
    vndb_id: String,
    refresh: bool,
) -> AppResult<Vec<VndbScreenshot>> {
    load_screenshots(&state, &vndb_id, refresh).await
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
    load_characters(&state, &vndb_id, refresh).await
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
    let cover = match state.library.steam_cover(game.steam_app_id).await {
        Ok(steam_cover) => steam_cover.or_else(|| overview.cover_url()),
        Err(_) if game.cover_original.is_some() => None,
        Err(_) => overview.cover_url(),
    };
    let updated = state
        .library
        .apply_vndb_overview(&game_id, &overview, cover.as_deref())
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
    background(move || Ok(library.linked_game(&vndb_id)?.filter(|game| !game.hidden))).await
}

fn validate_vndb_id(id: &str) -> AppResult<()> {
    valid_vndb_id(id)
        .then_some(())
        .ok_or_else(|| AppError::invalid("vndbId", "VNDB IDs must look like v123"))
}
