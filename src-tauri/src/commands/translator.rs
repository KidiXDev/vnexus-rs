use super::{AppState, background, save_config};
use crate::{
    error::{AppError, AppResult},
    game_window,
    hotkeys::{self, Hotkeys},
    luna_components::LUNA_ARCHIVE,
    magpie,
    models::TransferProgress,
    overlay,
    translate::{self, LlmInput},
    translator_models::{
        AttachCandidate, GameTranslatorSettings, HookThread, NounEntry, ProviderKeyStatus,
        ProviderKind, TranslatorAction, TranslatorConfig, TranslatorLine, TranslatorStatus,
    },
};
use std::collections::HashSet;
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder, ipc::Channel};

#[tauri::command]
pub async fn translator_status(
    app: AppHandle,
    state: State<'_, AppState>,
) -> AppResult<TranslatorStatus> {
    let mut status = state.translator.status();
    status.hotkey_errors = app.state::<Hotkeys>().errors();
    Ok(status)
}

#[tauri::command]
pub async fn translator_threads(state: State<'_, AppState>) -> AppResult<Vec<HookThread>> {
    Ok(state.translator.threads())
}

#[tauri::command]
pub async fn translator_history(state: State<'_, AppState>) -> AppResult<Vec<TranslatorLine>> {
    Ok(state.translator.history())
}

#[tauri::command]
pub async fn get_translator_config(state: State<'_, AppState>) -> AppResult<TranslatorConfig> {
    Ok(state
        .config
        .read()
        .expect("config lock poisoned")
        .translator
        .clone())
}

#[tauri::command]
pub async fn update_translator_config(
    app: AppHandle,
    window: tauri::Window,
    state: State<'_, AppState>,
    config: TranslatorConfig,
) -> AppResult<TranslatorConfig> {
    let mut app_config = state.config.read().expect("config lock poisoned").clone();
    app_config.translator = config;
    let saved = save_config(&state, app_config).await?;
    hotkeys::apply(&app, &saved.translator.hotkeys);
    state.translator.config_changed();
    emit_translator_config(&app, Some(window.label()), &saved.translator);
    Ok(saved.translator)
}

#[tauri::command]
pub async fn get_game_translator(
    state: State<'_, AppState>,
    game_id: String,
) -> AppResult<GameTranslatorSettings> {
    let library = state.library.clone();
    background(move || library.game_translator(&game_id)).await
}

#[tauri::command]
pub async fn update_game_translator(
    app: AppHandle,
    window: tauri::Window,
    state: State<'_, AppState>,
    game_id: String,
    mut settings: GameTranslatorSettings,
) -> AppResult<GameTranslatorSettings> {
    let library = state.library.clone();
    let id = game_id.clone();
    let previous = background({
        let library = library.clone();
        let id = id.clone();
        move || library.game_translator(&id)
    })
    .await
    .unwrap_or_default();
    settings.hook = previous.hook.clone();
    let enabled = settings.enabled;
    let saved = settings.clone();
    background(move || library.set_game_translator(&id, &settings)).await?;
    emit_game_translator(&app, Some(window.label()), &game_id, &saved);
    if state.sessions.is_running(&game_id) {
        let title = state
            .sessions
            .list()
            .into_iter()
            .find(|game| game.game_id == game_id)
            .map(|game| game.title)
            .unwrap_or_default();
        match (previous.enabled, enabled) {
            (false, true) => state.translator.on_session_started(game_id, title),
            (true, false) => state.translator.on_session_stopped(),
            _ => state.translator.config_changed(),
        }
    }
    Ok(saved)
}

#[tauri::command]
pub async fn clear_game_hooks(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
) -> AppResult<GameTranslatorSettings> {
    let library = state.library.clone();
    let id = game_id.clone();
    let saved = background(move || {
        let mut settings = library.game_translator(&id)?;
        settings.hook = Default::default();
        library.set_game_translator(&id, &settings)?;
        Ok(settings)
    })
    .await?;
    emit_game_translator(&app, None, &game_id, &saved);
    Ok(saved)
}

pub fn emit_translator_config(app: &AppHandle, source: Option<&str>, config: &TranslatorConfig) {
    let _ = app.emit(
        "translator-config",
        serde_json::json!({ "source": source, "config": config }),
    );
}

fn emit_game_translator(
    app: &AppHandle,
    source: Option<&str>,
    game_id: &str,
    settings: &GameTranslatorSettings,
) {
    let _ = app.emit(
        "game-translator",
        serde_json::json!({ "source": source, "gameId": game_id, "settings": settings }),
    );
}

#[tauri::command]
pub async fn overlay_fit_height(
    app: AppHandle,
    state: State<'_, AppState>,
    height: f64,
) -> AppResult<()> {
    let auto_height = state
        .config
        .read()
        .expect("config lock poisoned")
        .translator
        .overlay
        .auto_height;
    if auto_height && height.is_finite() {
        overlay::fit_height(&app, height);
    }
    Ok(())
}

#[tauri::command]
pub async fn open_translator_settings(app: AppHandle, game_id: Option<String>) -> AppResult<()> {
    let view = serde_json::json!({ "gameId": game_id });
    if let Some(window) = app.get_webview_window(SETTINGS_LABEL) {
        let _ = window.emit_to(SETTINGS_LABEL, "translator-settings-view", &view);
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        return Ok(());
    }
    WebviewWindowBuilder::new(&app, SETTINGS_LABEL, WebviewUrl::App("index.html".into()))
        .title("VNexus Translator Settings")
        .initialization_script(format!("window.__VNX_SETTINGS_VIEW__ = {view};"))
        .inner_size(1120.0, 780.0)
        .min_inner_size(860.0, 560.0)
        .build()
        .map_err(|error| {
            AppError::new(
                "io",
                format!("The translator settings could not open: {error}"),
            )
        })?;
    Ok(())
}

const SETTINGS_LABEL: &str = "translator-settings";

#[tauri::command]
pub async fn install_translator_components(
    state: State<'_, AppState>,
    progress: Channel<TransferProgress>,
) -> AppResult<()> {
    let dir = state.translator.dir().to_path_buf();
    LUNA_ARCHIVE
        .ensure(
            &dir,
            Some(&move |phase: &str, completed: u64, total: u64| {
                let _ = progress.send(TransferProgress {
                    phase: phase.to_string(),
                    completed,
                    total,
                });
            }),
        )
        .await?;
    state.translator.components_installed();
    Ok(())
}

#[tauri::command]
pub async fn select_hook_threads(state: State<'_, AppState>, keys: Vec<String>) -> AppResult<()> {
    state.translator.select_threads(keys);
    Ok(())
}

#[tauri::command]
pub async fn insert_hook_code(state: State<'_, AppState>, hook_code: String) -> AppResult<()> {
    let code = hook_code.trim().to_string();
    if code.is_empty() {
        return Err(AppError::invalid("hookCode", "Enter a hook code"));
    }
    state.translator.insert_hook_code(code);
    Ok(())
}

#[tauri::command]
pub async fn list_attach_candidates(state: State<'_, AppState>) -> AppResult<Vec<AttachCandidate>> {
    let session_pids: HashSet<u32> = state
        .sessions
        .list()
        .into_iter()
        .flat_map(|game| state.sessions.process_ids(&game.game_id))
        .collect();
    let attached: HashSet<u32> = state.translator.status().attached.into_iter().collect();
    let mut candidates =
        background(move || Ok(game_window::attach_candidates(&session_pids))).await?;
    for candidate in &mut candidates {
        candidate.attached = attached.contains(&candidate.pid);
    }
    Ok(candidates)
}

#[tauri::command]
pub async fn attach_process(state: State<'_, AppState>, pid: u32) -> AppResult<()> {
    state.translator.attach(pid);
    Ok(())
}

#[tauri::command]
pub async fn translator_action(
    app: AppHandle,
    state: State<'_, AppState>,
    action: TranslatorAction,
) -> AppResult<()> {
    run_action(&app, &state, action)
}

pub fn run_action(app: &AppHandle, state: &AppState, action: TranslatorAction) -> AppResult<()> {
    match action {
        TranslatorAction::MagpieFullscreen | TranslatorAction::MagpieWindowed => {
            let Some(hwnd) = state.translator.game_hwnd() else {
                return Err(AppError::new("not_running", "No game window to scale"));
            };
            let config = state
                .config
                .read()
                .expect("config lock poisoned")
                .translator
                .magpie
                .clone();
            let windowed = matches!(action, TranslatorAction::MagpieWindowed);
            magpie::toggle(app, state.translator.dir(), hwnd, &config, windowed)?;
        }
        other => state.translator.action(other),
    }
    Ok(())
}

#[tauri::command]
pub async fn open_translator_panel(app: AppHandle, tab: String) -> AppResult<()> {
    let window = match app.get_webview_window("translator") {
        Some(window) => window,
        None => WebviewWindowBuilder::new(&app, "translator", WebviewUrl::App("index.html".into()))
            .title("VNexus Translator")
            .inner_size(780.0, 560.0)
            .min_inner_size(420.0, 320.0)
            .build()
            .map_err(|error| {
                AppError::new(
                    "io",
                    format!("The translator panel could not open: {error}"),
                )
            })?,
    };
    let _ = window.show();
    let _ = window.set_focus();
    let _ = app.emit("translator-panel-tab", tab);
    Ok(())
}

#[tauri::command]
pub async fn set_provider_key(
    state: State<'_, AppState>,
    provider_id: String,
    key: Option<String>,
) -> AppResult<()> {
    state.translator.secrets().set(&provider_id, key.as_deref())
}

#[tauri::command]
pub async fn provider_key_status(state: State<'_, AppState>) -> AppResult<Vec<ProviderKeyStatus>> {
    let ids: HashSet<String> = state.translator.secrets().ids()?.into_iter().collect();
    Ok(state
        .config
        .read()
        .expect("config lock poisoned")
        .translator
        .providers
        .iter()
        .filter(|provider| provider.kind == ProviderKind::OpenAi)
        .map(|provider| ProviderKeyStatus {
            provider_id: provider.id.clone(),
            has_key: ids.contains(&provider.id),
        })
        .collect())
}

#[tauri::command]
pub async fn test_provider(state: State<'_, AppState>, provider_id: String) -> AppResult<String> {
    let config = state
        .config
        .read()
        .expect("config lock poisoned")
        .translator
        .clone();
    let provider = config
        .providers
        .iter()
        .find(|provider| provider.id == provider_id)
        .cloned()
        .ok_or_else(|| AppError::not_found("Provider"))?;
    let sample = "こんにちは";
    let client = translate::client()?;
    match provider.kind {
        ProviderKind::Google => {
            translate::google(&client, sample, &config.source_lang, &config.target_lang).await
        }
        ProviderKind::OpenAi => {
            let key = state.translator.secrets().get(&provider_id)?;
            let input = LlmInput {
                text: sample,
                raw: sample,
                nouns: &[],
                source: &config.source_lang,
                target: &config.target_lang,
            };
            let request = translate::build_request(&provider.openai, &input, &[]);
            translate::openai(
                &client,
                &provider.openai,
                key.as_deref(),
                request.messages,
                |_| {},
            )
            .await
        }
    }
}

#[tauri::command]
pub async fn import_vndb_nouns(
    state: State<'_, AppState>,
    game_id: String,
) -> AppResult<Vec<NounEntry>> {
    let library = state.library.clone();
    let lookup = game_id.clone();
    let game = background(move || library.get(&lookup)).await?;
    let vndb_id = game
        .vndb_id
        .ok_or_else(|| AppError::invalid("vndbId", "Link this game to VNDB first"))?;
    let characters: Vec<crate::models::VndbCharacter> = state
        .library
        .cached_vndb(vndb_id, "characters", None)
        .await?
        .ok_or_else(|| AppError::new("not_found", "Refresh VNDB characters for this game first"))?;
    Ok(nouns_from_characters(&characters))
}

fn nouns_from_characters(characters: &[crate::models::VndbCharacter]) -> Vec<NounEntry> {
    let mut entries: Vec<NounEntry> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut push = |source: String, target: String, entries: &mut Vec<NounEntry>| {
        let source = source.trim().to_string();
        if source.is_empty() || target.trim().is_empty() || !seen.insert(source.clone()) {
            return;
        }
        entries.push(NounEntry {
            source,
            target: target.trim().to_string(),
            note: String::new(),
        });
    };
    for character in characters {
        let Some(original) = character.original_name.as_ref() else {
            continue;
        };
        push(
            original.replace(' ', ""),
            character.name.clone(),
            &mut entries,
        );
        let original_parts: Vec<&str> = original.split_whitespace().collect();
        let name_parts: Vec<&str> = character.name.split_whitespace().collect();
        if original_parts.len() == 2 && name_parts.len() == 2 {
            push(
                original_parts[0].to_string(),
                name_parts[1].to_string(),
                &mut entries,
            );
            push(
                original_parts[1].to_string(),
                name_parts[0].to_string(),
                &mut entries,
            );
        }
    }
    entries
}
