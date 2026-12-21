use crate::{
    app::{AppState, background},
    commands::translator::run_action,
    error::{AppError, AppResult},
    models::{
        GameDetail, GameListItem, GameListQuery, GameSort, LibraryFilter, SortDirection,
        Walkthrough,
    },
    translator::models::TranslatorAction,
};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

const PAGE_SIZE: u16 = 48;

/// Everything a paired phone may ask. Anything else fails to parse and changes nothing.
#[derive(Debug, Deserialize)]
#[serde(tag = "method", rename_all_fields = "camelCase", deny_unknown_fields)]
enum Request {
    #[serde(rename = "library.list")]
    LibraryList {
        #[serde(default)]
        search: String,
        #[serde(default)]
        sort: GameSort,
        #[serde(default)]
        direction: SortDirection,
        #[serde(default)]
        cursor: Option<String>,
    },
    #[serde(rename = "game.get")]
    GameGet { id: String },
    #[serde(rename = "game.cover")]
    GameCover { id: String },
    #[serde(rename = "session.current")]
    SessionCurrent,
    #[serde(rename = "session.launch")]
    SessionLaunch { id: String },
    #[serde(rename = "session.stop")]
    SessionStop { id: String },
    #[serde(rename = "walkthrough.find")]
    WalkthroughFind { game_id: String },
    #[serde(rename = "walkthrough.page")]
    WalkthroughPage { url: String },
    #[serde(rename = "translator.history")]
    TranslatorHistory,
    #[serde(rename = "translator.action")]
    TranslatorAction { action: PhoneAction },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
enum PhoneAction {
    ToggleTranslator,
    TogglePause,
    Retranslate,
    ToggleOverlay,
}

impl From<PhoneAction> for TranslatorAction {
    fn from(action: PhoneAction) -> Self {
        match action {
            PhoneAction::ToggleTranslator => Self::ToggleTranslator,
            PhoneAction::TogglePause => Self::TogglePause,
            PhoneAction::Retranslate => Self::Retranslate,
            PhoneAction::ToggleOverlay => Self::ToggleOverlay,
        }
    }
}

fn parse(body: Value) -> AppResult<Request> {
    serde_json::from_value(body).map_err(|error| {
        log::warn!("refused a phone request: {error}");
        AppError::new("unsupported", "VNexus on this PC doesn't support that")
    })
}

pub async fn answer(app: &AppHandle, body: Value) -> Value {
    let result = match parse(body) {
        Ok(request) => handle(app, request).await,
        Err(error) => Err(error),
    };
    match result {
        Ok(result) => json!({ "result": result }),
        Err(error) => json!({ "error": { "code": error.code, "message": error.message } }),
    }
}

async fn handle(app: &AppHandle, request: Request) -> AppResult<Value> {
    let state = app.state::<AppState>();
    match request {
        Request::LibraryList {
            search,
            sort,
            direction,
            cursor,
        } => {
            let library = state.library.clone();
            let query = GameListQuery {
                cursor,
                limit: PAGE_SIZE,
                search,
                filter: LibraryFilter::All,
                sort,
                direction,
            };
            let page = background(move || library.list(&query)).await?;
            let items: Vec<Value> = page
                .items
                .iter()
                .map(|game| slim_item(game, state.sessions.is_running(&game.id)))
                .collect();
            Ok(json!({ "items": items, "nextCursor": page.next_cursor }))
        }
        Request::GameGet { id } => {
            let game = game(app, id).await?;
            Ok(slim_detail(&game, state.sessions.is_running(&game.id)))
        }
        Request::GameCover { id } => {
            let game = game(app, id).await?;
            let root = covers_root(app)?;
            background(move || Ok(read_cover(&root, game.cover_320.as_deref()))).await
        }
        Request::SessionCurrent => {
            let running: Vec<String> = state
                .sessions
                .list()
                .into_iter()
                .map(|running| running.game_id)
                .collect();
            Ok(json!({ "running": running }))
        }
        Request::SessionLaunch { id } => {
            state.sessions.launch(&id).await?;
            Ok(Value::Null)
        }
        Request::SessionStop { id } => {
            state.sessions.stop(&id).await?;
            Ok(Value::Null)
        }
        Request::WalkthroughFind { game_id } => {
            let game = game(app, game_id).await?;
            let found = match walkthrough_override(&game) {
                Some(walkthrough) => Some(walkthrough),
                None => {
                    let titles: Vec<&str> = [game.alternate_title.as_deref(), Some(&game.title)]
                        .into_iter()
                        .flatten()
                        .collect();
                    state.walkthroughs.find(&titles).await?
                }
            };
            Ok(json!(found))
        }
        Request::WalkthroughPage { url } => Ok(json!(state.walkthroughs.page(&url).await?)),
        Request::TranslatorHistory => Ok(json!({
            "attached": state.translator.status().game_id.is_some(),
            "lines": state.translator.history(),
        })),
        Request::TranslatorAction { action } => {
            let app = app.clone();
            background(move || run_action(&app, &app.state::<AppState>(), action.into())).await?;
            Ok(Value::Null)
        }
    }
}

async fn game(app: &AppHandle, id: String) -> AppResult<GameDetail> {
    let library = app.state::<AppState>().library.clone();
    background(move || library.get(&id)).await
}

fn covers_root(app: &AppHandle) -> AppResult<PathBuf> {
    app.path()
        .app_local_data_dir()
        .map(|local_data| local_data.join("covers"))
        .map_err(|_| AppError::new("io", "Covers are unavailable"))
}

/// Content key of a stored cover: its file name, which carries the image digest.
fn cover_key(path: &str) -> Option<String> {
    Path::new(path)
        .file_name()
        .and_then(|name| name.to_str())
        .map(str::to_string)
}

fn read_cover(root: &Path, path: Option<&str>) -> Value {
    let inside = path
        .and_then(|path| Path::new(path).canonicalize().ok())
        .filter(|path| {
            root.canonicalize()
                .is_ok_and(|root| path.starts_with(root) && path.is_file())
        });
    let Some(file) = inside else {
        return Value::Null;
    };
    match std::fs::read(&file) {
        Ok(bytes) => json!({
            "key": cover_key(&file.to_string_lossy()),
            "webpBase64": STANDARD.encode(bytes),
        }),
        Err(_) => Value::Null,
    }
}

fn slim_item(game: &GameListItem, running: bool) -> Value {
    json!({
        "id": game.id,
        "title": game.title,
        "coverKey": game.cover_320.as_deref().and_then(cover_key),
        "running": running,
        "playtimeSecs": game.playtime_seconds,
        "lastPlayedAt": game.last_played_at,
    })
}

fn slim_detail(game: &GameDetail, running: bool) -> Value {
    json!({
        "id": game.id,
        "title": game.title,
        "developer": game.developer,
        "description": game.description,
        "coverKey": game.cover_320.as_deref().and_then(cover_key),
        "playtimeSecs": game.playtime_seconds,
        "lastPlayedAt": game.last_played_at,
        "running": running,
        "missing": game
            .executable_path
            .as_deref()
            .is_some_and(|path| !Path::new(path).is_file()),
        "steam": game.steam_app_id.is_some(),
        "walkthroughUrl": game.walkthrough_url,
    })
}

fn walkthrough_override(game: &GameDetail) -> Option<Walkthrough> {
    game.walkthrough_url.as_ref().map(|url| Walkthrough {
        title: game.title.clone(),
        url: url.clone(),
    })
}

#[cfg(test)]
mod tests;
