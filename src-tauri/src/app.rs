mod aspect;
mod cover_protocol;
pub(crate) mod startup;
mod webview_memory;
mod window;

pub(crate) use window::persist_config;

use crate::{
    assets::AssetStore,
    commands,
    config::ConfigStore,
    db::Database,
    discord::{DiscordGame, DiscordService},
    error::{AppError, AppResult},
    library::Library,
    models::{self, AppConfig, StartupMode},
    remote_play::RemotePlay,
    screenshot::Screenshots,
    session::SessionManager,
    transfers::Transfers,
    translator::{TranslatorService, components, hotkeys, secrets},
    vndb::VndbClient,
    walkthrough::WalkthroughFinder,
};
use std::{sync::RwLock, time::Duration};
use tauri::{AppHandle, Emitter, Listener, Manager, webview::PageLoadEvent};

const LOG_FILE_BYTES: u128 = 2 * 1024 * 1024;
const LOG_FILES_KEPT: usize = 3;

pub(crate) struct AppState {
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
    pub(crate) remote_play: RemotePlay,
    pub(crate) screenshots: Screenshots,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    log_panics();
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            window::show_main(app)
        }))
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(log::LevelFilter::Info)
                .max_file_size(LOG_FILE_BYTES)
                .rotation_strategy(tauri_plugin_log::RotationStrategy::KeepSome(LOG_FILES_KEPT))
                .build(),
        )
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(hotkeys::plugin())
        .invoke_handler(tauri::generate_handler![
            commands::settings::bootstrap,
            commands::settings::update_config,
            commands::settings::reset_config,
            commands::library::list_games,
            commands::library::get_game,
            commands::library::get_statistics,
            commands::library::create_game,
            commands::library::update_game,
            commands::library::delete_game,
            commands::library::set_game_favorite,
            commands::library::set_game_hidden,
            commands::library::refresh_install_size,
            commands::library::open_game_folder,
            commands::library::clear_library,
            commands::session::launch_game,
            commands::session::wait_for_game_window,
            commands::session::stop_game,
            commands::session::list_running_games,
            commands::steam::scan_steam_library,
            commands::vndb::vndb_search,
            commands::vndb::vndb_get_overview,
            commands::walkthrough::find_walkthrough,
            commands::walkthrough::get_walkthrough_page,
            commands::walkthrough::translate_walkthrough,
            commands::vndb::vndb_get_screenshots,
            commands::vndb::vndb_screenshot_thumbnail,
            commands::vndb::vndb_get_characters,
            commands::vndb::refresh_game_from_vndb,
            commands::vndb::find_game_by_vndb_id,
            commands::transfer::inspect_library_package,
            commands::transfer::import_library_package,
            commands::transfer::export_library_package,
            commands::translator::translator_status,
            commands::translator::translator_threads,
            commands::translator::translator_history,
            commands::translator::get_translator_config,
            commands::translator::update_translator_config,
            commands::translator::get_game_translator,
            commands::translator::translator_default_prompts,
            commands::translator::update_game_translator,
            commands::translator::install_translator_components,
            commands::translator::select_hook_threads,
            commands::translator::insert_hook_code,
            commands::translator::list_attach_candidates,
            commands::translator::attach_process,
            commands::translator::translator_action,
            commands::translator::clear_game_hooks,
            commands::translator::overlay_fit_height,
            commands::translator::open_translator_settings,
            commands::translator::pick_window_process,
            commands::translator::cancel_window_pick,
            commands::translator::open_translator_panel,
            commands::translator::set_provider_key,
            commands::translator::provider_key_status,
            commands::translator::test_provider,
            commands::translator::import_vndb_nouns,
            commands::shell::copy_text,
            commands::shell::open_external_url,
            commands::shell::open_logs_folder,
            commands::shell::open_screenshots_folder,
            commands::updates::check_for_update,
            commands::updates::install_update,
            commands::remote_play::remote_play_status,
            commands::remote_play::remote_play_devices,
            commands::remote_play::remote_play_forget_device,
            commands::remote_play::remote_play_forget_all_devices,
            commands::remote_play::remote_play_start_pairing,
            commands::remote_play::remote_play_stop_pairing,
            commands::remote_play::remote_play_diagnostics,
        ])
        .register_asynchronous_uri_scheme_protocol(
            cover_protocol::SCHEME,
            |context, request, responder| {
                let app = context.app_handle().clone();
                tauri::async_runtime::spawn_blocking(move || {
                    let response = app.path().app_local_data_dir().map_or_else(
                        |_| cover_protocol::not_found(),
                        |local_data| cover_protocol::respond(&local_data.join("covers"), &request),
                    );
                    responder.respond(response);
                });
            },
        )
        .on_page_load(|webview, payload| {
            if payload.event() == PageLoadEvent::Finished && webview.window().label() == "main" {
                window::main_page_loaded(webview.window());
            }
        })
        .setup(setup)
        .on_window_event(window::handle_event)
        .run(tauri::generate_context!())
        .expect("VNexus could not start");
}

fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(windows)]
    if app.config().plugins.0.contains_key("updater") {
        app.handle()
            .plugin(tauri_plugin_updater::Builder::new().build())?;
    }

    let local_data = app.path().app_local_data_dir()?;
    let config_dir = app.path().app_config_dir()?;
    let database = Database::open(local_data.join("library.sqlite3"))?;
    let cover_client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(30))
        .user_agent(crate::user_agent())
        .build()?;
    let assets = AssetStore::new(local_data.join("covers"), cover_client)?;
    let config_store = ConfigStore::new(config_dir.join("config.vnxcfg"));
    let loaded = config_store.load()?;
    let startup_mode = loaded.config.startup;
    if startup_mode != StartupMode::Off
        && let Err(error) = startup::register(startup_mode)
    {
        log::warn!("startup entry could not be refreshed: {}", error.message);
    }
    let start_hidden = startup_mode == StartupMode::Tray
        && std::env::args().any(|arg| arg == startup::AUTOSTART_ARG);
    let library = Library::new(database.clone(), assets.clone());
    if let Err(error) = library.remove_orphaned_assets() {
        log::warn!("orphaned cover cleanup failed: {error}");
    }
    let transfers = Transfers::new(database.clone(), assets);
    let translator_client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .read_timeout(Duration::from_secs(60))
        .user_agent(crate::user_agent())
        .build()?;
    let translator = TranslatorService::new(
        app.handle().clone(),
        components::component_dir(&local_data),
        translator_client,
        secrets::SecretStore::new(config_dir.join("translator-keys.bin")),
    );
    let state = AppState {
        library,
        config_store,
        config: RwLock::new(loaded.config),
        config_warning: RwLock::new(loaded.warning),
        transfers,
        vndb: VndbClient::new()?,
        sessions: SessionManager::new(
            database,
            app.handle().clone(),
            local_data.join("locale-emulator"),
        ),
        discord: DiscordService::new(),
        walkthroughs: WalkthroughFinder::new(local_data.join("walkthroughs.json"))?,
        translator,
        remote_play: RemotePlay::new(app.handle().clone(), local_data.join("remote-play")),
        screenshots: Screenshots::new(&local_data)?,
    };
    app.manage(state);
    RemotePlay::watch(app.handle().clone());
    window::manage_lifecycle(app, start_hidden);
    app.manage(hotkeys::Hotkeys::default());
    hotkeys::apply(app.handle());

    window::setup(app)?;
    tauri::async_runtime::spawn(adopt_steam_covers(app.handle().clone()));
    let handle = app.handle().clone();
    app.listen("game-session", move |event| {
        let Ok(session) = serde_json::from_str::<models::GameSessionEvent>(event.payload()) else {
            return;
        };
        match &session {
            models::GameSessionEvent::Started { running } => {
                handle
                    .state::<AppState>()
                    .translator
                    .on_session_started(running.game_id.clone(), running.title.clone());
                crate::magpie::auto_scale(&handle, running.game_id.clone());
                handle
                    .state::<AppState>()
                    .remote_play
                    .on_session_started(running.game_id.clone());
                window::conceal_for_game(&handle);
            }
            models::GameSessionEvent::Stopped { game_id, .. } => {
                let state = handle.state::<AppState>();
                state.translator.on_session_stopped(game_id.clone());
                state.remote_play.on_session_stopped(game_id.clone());
                window::reveal_after_games(&handle);
            }
            _ => {}
        }
        if matches!(
            session,
            models::GameSessionEvent::Started { .. } | models::GameSessionEvent::Stopped { .. }
        ) {
            tauri::async_runtime::spawn(sync_discord(handle.clone()));
            let app = handle.clone();
            tauri::async_runtime::spawn_blocking(move || hotkeys::apply(&app));
        }
    });
    Ok(())
}

fn log_panics() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        log::error!("panic: {info}");
        default_hook(info);
    }));
}

pub(crate) async fn background<T: Send + 'static>(
    task: impl FnOnce() -> AppResult<T> + Send + 'static,
) -> AppResult<T> {
    crate::run_blocking(task, |error| {
        log::error!("background task failed: {error}");
        AppError::new("io", "A background operation stopped unexpectedly")
    })
    .await
}

async fn adopt_steam_covers(app: AppHandle) {
    match app.state::<AppState>().library.adopt_steam_covers().await {
        Ok(0) => {}
        Ok(count) => {
            log::info!("{count} Steam games now use their Steam artwork");
            let _ = app.emit("covers-changed", ());
        }
        Err(error) => log::warn!("Steam covers could not be updated: {error}"),
    }
}

pub(crate) async fn sync_discord(app: AppHandle) {
    let state = app.state::<AppState>();
    let (enabled, buttons) = {
        let config = state.config.read().expect("config lock poisoned");
        (config.discord_rpc, config.discord_buttons)
    };
    let running = state.sessions.list();
    let details = state
        .library
        .games(running.iter().map(|game| game.game_id.clone()).collect())
        .await;
    match details {
        Ok(games) => state.discord.sync(
            enabled,
            buttons,
            running
                .into_iter()
                .zip(games)
                .map(|(running, game)| DiscordGame {
                    game_id: game.id,
                    title: game.title,
                    started_at: running.started_at,
                    cover_url: (game.cover_provenance == "vndb")
                        .then_some(game.cover_source)
                        .flatten(),
                    disabled: game.discord_disabled,
                    hide_cover: game.discord_hide_cover,
                    steam: game.steam_app_id.is_some(),
                })
                .collect(),
        ),
        Err(error) => log::debug!("Discord state refresh failed: {error}"),
    }
}
