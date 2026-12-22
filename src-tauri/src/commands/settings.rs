use super::translator::emit_translator_config;
use crate::{
    app::{AppState, background, startup, sync_discord},
    error::AppResult,
    models::{
        AppConfig, BootstrapData, GameLaunchAction, LibraryViewConfig, RemotePlayConfig,
        StartupMode, VndbContentConfig,
    },
    translator::hotkeys,
};
use serde::Deserialize;
use tauri::{AppHandle, Manager, State};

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
    discord_buttons: Option<bool>,
    vndb_content: Option<VndbContentConfig>,
    library_view: Option<LibraryViewConfig>,
    show_fps_counter: Option<bool>,
    startup: Option<StartupMode>,
    close_to_tray: Option<bool>,
    on_game_launch: Option<GameLaunchAction>,
    check_updates: Option<bool>,
    idle_detection: Option<bool>,
    screenshot_hotkey: Option<String>,
    remote_play: Option<RemotePlayConfig>,
}

#[tauri::command]
pub async fn update_config(app: AppHandle, changes: ConfigChanges) -> AppResult<AppConfig> {
    let update_hotkeys = changes.screenshot_hotkey.is_some();
    if let Some(hotkey) = &changes.screenshot_hotkey {
        let state = app.state::<AppState>();
        let config = state.config.read().expect("config lock poisoned");
        hotkeys::validate_screenshot(hotkey, &config.translator.hotkeys)?;
    }
    let update_discord = changes.discord_rpc.is_some() || changes.discord_buttons.is_some();
    let saved = save_config(app.clone(), move |config| {
        config.discord_rpc = changes.discord_rpc.unwrap_or(config.discord_rpc);
        config.discord_buttons = changes.discord_buttons.unwrap_or(config.discord_buttons);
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
        if let Some(hotkey) = changes.screenshot_hotkey {
            config.screenshot_hotkey = hotkey;
        }
        if let Some(remote_play) = changes.remote_play {
            config.remote_play = remote_play;
        }
    })
    .await?;
    app.state::<AppState>()
        .remote_play
        .config_changed(&saved.remote_play);
    if update_hotkeys {
        hotkeys::apply(&app);
    }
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
        hotkeys::apply(&app);
        state.translator.config_changed();
        state.remote_play.config_changed(&saved.remote_play);
        emit_translator_config(&app, None, &saved.translator);
        tauri::async_runtime::spawn(sync_discord(app));
    })
}

pub(super) async fn save_config(
    app: AppHandle,
    edit: impl FnOnce(&mut AppConfig) + Send + 'static,
) -> AppResult<AppConfig> {
    background(move || {
        let state = app.state::<AppState>();
        let saved = state.config_store.update(&state.config, |config| {
            let previous_startup = config.startup;
            edit(config);
            if previous_startup != config.startup {
                startup::register(config.startup)?;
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
