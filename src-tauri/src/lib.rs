mod aspect;
mod assets;
mod commands;
mod config;
mod cover_protocol;
mod db;
mod db_cache;
mod db_query;
mod db_schema;
mod db_stats;
mod db_translator;
mod discord;
mod error;
mod game_window;
mod hotkeys;
mod installer;
mod library;
mod luna_components;
mod magpie;
mod models;
mod overlay;
mod packages;
mod secrets;
mod session;
mod shell;
mod startup;
mod texthook;
mod textproc;
mod tool_windows;
mod transfers;
mod translate;
mod translator;
mod translator_models;
mod updates;
mod validation;
mod vndb;
mod walkthrough;
mod walkthrough_page;
mod webview_memory;

use assets::AssetStore;
use commands::AppState;
use config::ConfigStore;
use db::Database;
use discord::DiscordService;
use library::Library;
use models::{GameLaunchAction, StartupMode};
use session::SessionManager;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tauri::{
    AppHandle, Listener, LogicalPosition, LogicalSize, Manager, PhysicalPosition, PhysicalSize,
    WebviewWindow, WindowEvent,
    menu::MenuBuilder,
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    webview::PageLoadEvent,
};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};
use transfers::Transfers;
use vndb::VndbClient;
use walkthrough::WalkthroughFinder;

pub(crate) const APP_VERSION: &str = match option_env!("VNEXUS_VERSION") {
    Some(version) => version,
    None => "dev",
};

const LOG_FILE_BYTES: u128 = 2 * 1024 * 1024;
const LOG_FILES_KEPT: usize = 3;

pub(crate) fn user_agent() -> String {
    format!("VNexus/{APP_VERSION}")
}

fn log_panics() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        log::error!("panic: {info}");
        default_hook(info);
    }));
}

#[derive(Default)]
struct LifecycleState {
    exiting: AtomicBool,
    start_hidden: AtomicBool,
    maximize_on_show: AtomicBool,
    concealed_for_game: AtomicBool,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    log_panics();
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            show_main(app)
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
            commands::bootstrap,
            commands::update_config,
            commands::reset_config,
            commands::list_games,
            commands::get_game,
            commands::get_statistics,
            commands::create_game,
            commands::update_game,
            commands::delete_game,
            commands::set_game_favorite,
            commands::refresh_install_size,
            commands::open_game_folder,
            commands::clear_library,
            commands::launch_game,
            commands::wait_for_game_window,
            commands::stop_game,
            commands::list_running_games,
            commands::vndb_search,
            commands::vndb_get_overview,
            commands::find_walkthrough,
            commands::get_walkthrough_page,
            commands::vndb_get_screenshots,
            commands::vndb_screenshot_thumbnail,
            commands::vndb_get_characters,
            commands::refresh_game_from_vndb,
            commands::find_game_by_vndb_id,
            commands::inspect_library_package,
            commands::import_library_package,
            commands::export_library_package,
            commands::translator_status,
            commands::translator_threads,
            commands::translator_history,
            commands::get_translator_config,
            commands::update_translator_config,
            commands::get_game_translator,
            commands::translator_default_prompts,
            commands::update_game_translator,
            commands::install_translator_components,
            commands::select_hook_threads,
            commands::insert_hook_code,
            commands::list_attach_candidates,
            commands::attach_process,
            commands::translator_action,
            commands::clear_game_hooks,
            commands::overlay_fit_height,
            commands::open_translator_settings,
            commands::pick_window_process,
            commands::cancel_window_pick,
            commands::open_translator_panel,
            commands::set_provider_key,
            commands::provider_key_status,
            commands::test_provider,
            commands::import_vndb_nouns,
            shell::open_external_url,
            shell::open_logs_folder,
            updates::check_for_update,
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
                let start_hidden = webview
                    .app_handle()
                    .try_state::<LifecycleState>()
                    .is_some_and(|lifecycle| lifecycle.start_hidden.swap(false, Ordering::AcqRel));
                if start_hidden {
                    webview_memory::set_background(webview.app_handle(), true);
                    return;
                }
                let window = webview.window();
                let _ = window.show();
                let _ = window.set_focus();
            }
        })
        .setup(setup)
        .on_window_event(handle_window_event)
        .run(tauri::generate_context!())
        .expect("VNexus could not start");
}

fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let local_data = app.path().app_local_data_dir()?;
    let config_dir = app.path().app_config_dir()?;
    let database = Database::open(local_data.join("library.sqlite3"))?;
    let cover_client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(30))
        .user_agent(crate::user_agent())
        .build()?;
    let walkthrough_client = reqwest::Client::builder()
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
    let translator = translator::TranslatorService::new(
        app.handle().clone(),
        local_data.join("luna"),
        translator_client,
        secrets::SecretStore::new(config_dir.join("translator-keys.bin")),
    );
    let state = AppState {
        library,
        config_store,
        config: std::sync::RwLock::new(loaded.config),
        config_warning: std::sync::RwLock::new(loaded.warning),
        transfers,
        vndb: VndbClient::new()?,
        sessions: SessionManager::new(
            database,
            app.handle().clone(),
            local_data.join("locale-emulator"),
        ),
        discord: DiscordService::new(),
        walkthroughs: WalkthroughFinder::new(
            walkthrough_client,
            local_data.join("walkthroughs.json"),
        ),
        translator,
    };
    let translator_hotkeys = state
        .config
        .read()
        .expect("config lock poisoned")
        .translator
        .hotkeys
        .clone();
    app.manage(state);
    app.manage(LifecycleState {
        start_hidden: AtomicBool::new(start_hidden),
        ..LifecycleState::default()
    });
    app.manage(hotkeys::Hotkeys::default());
    hotkeys::apply(app.handle(), &translator_hotkeys);

    aspect::install(app.get_webview_window("main").as_ref())?;
    restore_window(app.handle());
    create_tray(app)?;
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
                conceal_for_game(&handle);
            }
            models::GameSessionEvent::Stopped { .. } => {
                handle.state::<AppState>().translator.on_session_stopped();
                reveal_after_games(&handle);
            }
            _ => {}
        }
        if matches!(
            session,
            models::GameSessionEvent::Started { .. } | models::GameSessionEvent::Stopped { .. }
        ) {
            tauri::async_runtime::spawn(commands::sync_discord(handle.clone()));
        }
    });
    Ok(())
}

fn create_tray(app: &tauri::App) -> tauri::Result<()> {
    let menu = MenuBuilder::new(app)
        .text("show", "Show")
        .text("hide", "Hide")
        .separator()
        .text("exit", "Exit")
        .build()?;
    let mut tray = TrayIconBuilder::new()
        .menu(&menu)
        .tooltip("VNexus")
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "show" => show_main(app),
            "hide" => hide_main(app),
            "exit" => request_exit(app),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if matches!(
                event,
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                } | TrayIconEvent::DoubleClick {
                    button: MouseButton::Left,
                    ..
                }
            ) {
                show_main(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        webview_memory::set_background(app, false);
        let _ = window.unminimize();
        let _ = window.show();
        if app
            .try_state::<LifecycleState>()
            .is_some_and(|lifecycle| lifecycle.maximize_on_show.swap(false, Ordering::AcqRel))
        {
            let _ = window.maximize();
        }
        let _ = window.set_focus();
    }
}

fn hide_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        capture_window(&window);
        let _ = window.hide();
        webview_memory::set_background(app, true);
        persist_config(app.clone());
    }
}

fn conceal_for_game(app: &AppHandle) {
    let action = app
        .state::<AppState>()
        .config
        .read()
        .expect("config lock poisoned")
        .on_game_launch;
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let concealed = match action {
        GameLaunchAction::None => false,
        GameLaunchAction::Minimize => window.minimize().is_ok(),
        GameLaunchAction::Hide => {
            hide_main(app);
            true
        }
    };
    if concealed {
        app.state::<LifecycleState>()
            .concealed_for_game
            .store(true, Ordering::Release);
    }
}

fn reveal_after_games(app: &AppHandle) {
    if app.state::<AppState>().sessions.list().is_empty()
        && app
            .state::<LifecycleState>()
            .concealed_for_game
            .swap(false, Ordering::AcqRel)
    {
        show_main(app);
    }
}

fn handle_window_event(window: &tauri::Window, event: &WindowEvent) {
    if window.label() != "main" {
        return;
    }
    match event {
        WindowEvent::CloseRequested { api, .. } => {
            api.prevent_close();
            let app = window.app_handle();
            let close_to_tray = app
                .state::<AppState>()
                .config
                .read()
                .expect("config lock poisoned")
                .close_to_tray;
            if !close_to_tray {
                request_exit(app);
                return;
            }
            capture_native_window(window);
            let _ = window.hide();
            webview_memory::set_background(app, true);
            persist_config(app.clone());
        }
        WindowEvent::Moved(_)
        | WindowEvent::Resized(_)
        | WindowEvent::ScaleFactorChanged { .. } => {
            capture_native_window(window);
        }
        _ => {}
    }
}

fn capture_window(window: &WebviewWindow) {
    capture_window_values(
        window.app_handle(),
        window.scale_factor(),
        window.outer_position(),
        window.outer_size(),
        window.is_maximized(),
    );
}

fn capture_native_window(window: &tauri::Window) {
    capture_window_values(
        window.app_handle(),
        window.scale_factor(),
        window.outer_position(),
        window.outer_size(),
        window.is_maximized(),
    );
}

fn capture_window_values(
    app: &AppHandle,
    scale: tauri::Result<f64>,
    position: tauri::Result<PhysicalPosition<i32>>,
    size: tauri::Result<PhysicalSize<u32>>,
    maximized: tauri::Result<bool>,
) {
    let state = app.state::<AppState>();
    let mut config = state.config.write().expect("config lock poisoned");
    config.window.maximized = maximized.unwrap_or(false);
    if config.window.maximized {
        return;
    }
    let scale = scale.unwrap_or(1.0);
    if let Ok(position) = position {
        let position = position.to_logical::<i32>(scale);
        config.window.x = Some(position.x);
        config.window.y = Some(position.y);
    }
    if let Ok(size) = size {
        let size = size.to_logical::<u32>(scale);
        config.window.width = size.width;
        config.window.height = size.height;
    }
}

fn restore_window(app: &AppHandle) {
    let state = app.state::<AppState>();
    let saved = state
        .config
        .read()
        .expect("config lock poisoned")
        .window
        .clone();
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let (width, height) = aspect::normalized_size(saved.width, saved.height);
    let size = LogicalSize::new(width, height);
    let _ = window.set_size(size);
    if let (Some(x), Some(y)) = (saved.x, saved.y)
        && position_is_visible(&window, x, y, width, height)
    {
        let _ = window.set_position(LogicalPosition::new(x, y));
    }
    if saved.maximized {
        let lifecycle = app.state::<LifecycleState>();
        if lifecycle.start_hidden.load(Ordering::Acquire) {
            lifecycle.maximize_on_show.store(true, Ordering::Release);
        } else {
            let _ = window.maximize();
        }
    }
}

fn position_is_visible(window: &WebviewWindow, x: i32, y: i32, width: u32, height: u32) -> bool {
    let Ok(scale) = window.scale_factor() else {
        return false;
    };
    let position = LogicalPosition::new(x, y).to_physical::<i32>(scale);
    let size = LogicalSize::new(width, height).to_physical::<u32>(scale);
    let left = i64::from(position.x);
    let top = i64::from(position.y);
    let right = left + i64::from(size.width);
    let bottom = top + i64::from(size.height);
    window.available_monitors().is_ok_and(|monitors| {
        monitors.into_iter().any(|monitor| {
            let monitor_left = i64::from(monitor.position().x);
            let monitor_top = i64::from(monitor.position().y);
            let monitor_right = monitor_left + i64::from(monitor.size().width);
            let monitor_bottom = monitor_top + i64::from(monitor.size().height);
            right > monitor_left
                && left < monitor_right
                && bottom > monitor_top
                && top < monitor_bottom
        })
    })
}

pub(crate) fn persist_config(app: AppHandle) {
    let state = app.state::<AppState>();
    let store = state.config_store.clone();
    let config = state.config.read().expect("config lock poisoned").clone();
    tauri::async_runtime::spawn(async move {
        if let Err(error) = commands::background(move || store.save(config)).await {
            log::warn!("window state could not be saved: {error}");
        }
    });
}

fn request_exit(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main")
        && window.is_visible().unwrap_or(false)
    {
        capture_window(&window);
    }
    let lifecycle = app.state::<LifecycleState>();
    if lifecycle.exiting.swap(true, Ordering::AcqRel) {
        return;
    }
    if app.state::<AppState>().sessions.list().is_empty() {
        finish_exit(app.clone());
        return;
    }
    let handle = app.clone();
    app.dialog()
        .message("Running games will stay open, but VNexus will stop tracking them after saving a final playtime checkpoint.")
        .title("Exit VNexus?")
        .kind(MessageDialogKind::Warning)
        .buttons(MessageDialogButtons::OkCancelCustom(
            "Exit and Detach".into(),
            "Cancel".into(),
        ))
        .show(move |confirmed| {
            if confirmed {
                finish_exit(handle);
            } else {
                handle
                    .state::<LifecycleState>()
                    .exiting
                    .store(false, Ordering::Release);
            }
        });
}

fn finish_exit(app: AppHandle) {
    let state = app.state::<AppState>();
    let sessions = state.sessions.clone();
    let discord = state.discord.clone();
    let translator = state.translator.clone();
    let store = state.config_store.clone();
    let config = state.config.read().expect("config lock poisoned").clone();
    tauri::async_runtime::spawn(async move {
        if let Err(error) = sessions.detach_all().await {
            app.state::<LifecycleState>()
                .exiting
                .store(false, Ordering::Release);
            app.dialog()
                .message(format!(
                    "{}\n\nVNexus is still running so you can retry.",
                    error.message
                ))
                .title("Playtime could not be saved")
                .kind(MessageDialogKind::Error)
                .show(|_| {});
            return;
        }
        if let Err(error) = commands::background(move || store.save(config)).await {
            log::warn!("configuration could not be saved during exit: {error}");
        }
        if let Err(error) = commands::background(move || {
            discord.shutdown();
            translator.shutdown();
            Ok(())
        })
        .await
        {
            log::warn!("shutdown could not finish cleanly: {error}");
        }
        app.exit(0);
    });
}
