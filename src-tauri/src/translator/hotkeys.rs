use super::models::TranslatorAction;
use crate::{
    app::AppState,
    commands::translator::run_action,
    error::{AppError, AppResult},
    screenshot,
};
use std::{
    collections::{BTreeMap, HashMap},
    sync::Mutex,
};
use tauri::{AppHandle, Manager, Wry, plugin::TauriPlugin};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HotkeyAction {
    Translator(TranslatorAction),
    Screenshot,
}

#[derive(Default)]
pub struct Hotkeys {
    applying: Mutex<()>,
    bindings: Mutex<HashMap<u32, HotkeyAction>>,
    errors: Mutex<Vec<String>>,
}

impl Hotkeys {
    pub fn errors(&self) -> Vec<String> {
        self.errors.lock().expect("hotkey errors lock").clone()
    }
}

pub fn plugin() -> TauriPlugin<Wry> {
    tauri_plugin_global_shortcut::Builder::new()
        .with_handler(|app, shortcut, event| {
            if event.state != ShortcutState::Pressed {
                return;
            }
            let Some(action) = app
                .state::<Hotkeys>()
                .bindings
                .lock()
                .expect("hotkey bindings lock")
                .get(&shortcut.id())
                .copied()
            else {
                return;
            };
            let app = app.clone();
            tauri::async_runtime::spawn_blocking(move || run(&app, action));
        })
        .build()
}

fn run(app: &AppHandle, action: HotkeyAction) {
    let state = app.state::<AppState>();
    match action {
        HotkeyAction::Translator(action) => {
            if let Err(error) = run_action(app, &state, action) {
                log::warn!("hotkey {action:?} failed: {}", error.message);
            }
        }
        HotkeyAction::Screenshot => {
            let _ = state.screenshots.take(app);
        }
    }
}

pub fn apply(app: &AppHandle) {
    let hotkeys = app.state::<Hotkeys>();
    let _turn = hotkeys.applying.lock().expect("hotkey apply lock");
    let state = app.state::<AppState>();
    let screenshot_ready = !state.sessions.screenshot_targets().is_empty();
    let wanted = {
        let config = state.config.read().expect("config lock poisoned");
        wanted(
            &config.translator.hotkeys,
            &config.screenshot_hotkey,
            screenshot_ready,
        )
    };

    let manager = app.global_shortcut();
    let _ = manager.unregister_all();
    let mut bindings = HashMap::new();
    let mut errors = Vec::new();
    for (action, accelerator) in wanted {
        let registered = accelerator
            .parse::<Shortcut>()
            .ok()
            .filter(|shortcut| manager.register(*shortcut).is_ok());
        match (registered, action) {
            (Some(shortcut), _) => {
                bindings.insert(shortcut.id(), action);
                if action == HotkeyAction::Screenshot {
                    let app = app.clone();
                    tauri::async_runtime::spawn_blocking(move || {
                        app.state::<AppState>().screenshots.prepare();
                    });
                }
            }
            (None, HotkeyAction::Translator(_)) => errors.push(accelerator),
            (None, HotkeyAction::Screenshot) => screenshot::report_failure(
                app,
                &AppError::new(
                    "hotkey",
                    format!("The screenshot shortcut {accelerator} could not be registered"),
                ),
            ),
        }
    }
    *hotkeys.bindings.lock().expect("hotkey bindings lock") = bindings;
    *hotkeys.errors.lock().expect("hotkey errors lock") = errors;
}

pub fn validate_screenshot(
    accelerator: &str,
    translator: &BTreeMap<TranslatorAction, String>,
) -> AppResult<()> {
    if accelerator.is_empty() {
        return Ok(());
    }
    let invalid = |message: &str| AppError::invalid("screenshotHotkey", message);
    let shortcut = accelerator
        .parse::<Shortcut>()
        .map_err(|_| invalid("This shortcut can't be used"))?;
    let taken = translator
        .values()
        .filter_map(|used| used.parse::<Shortcut>().ok())
        .any(|used| used.id() == shortcut.id());
    if taken {
        return Err(invalid("The translator already uses this shortcut"));
    }
    Ok(())
}

fn wanted(
    translator: &BTreeMap<TranslatorAction, String>,
    screenshot: &str,
    screenshot_ready: bool,
) -> Vec<(HotkeyAction, String)> {
    translator
        .iter()
        .map(|(action, accelerator)| (HotkeyAction::Translator(*action), accelerator.clone()))
        .chain(
            (screenshot_ready && !screenshot.is_empty())
                .then(|| (HotkeyAction::Screenshot, screenshot.to_owned())),
        )
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn translator() -> BTreeMap<TranslatorAction, String> {
        BTreeMap::from([(TranslatorAction::ToggleOverlay, "Ctrl+Alt+O".into())])
    }

    #[test]
    fn wants_the_screenshot_shortcut_only_for_a_running_target() {
        let overlay = (
            HotkeyAction::Translator(TranslatorAction::ToggleOverlay),
            "Ctrl+Alt+O".to_owned(),
        );
        let screenshot = (HotkeyAction::Screenshot, "Shift+F11".to_owned());
        assert_eq!(
            wanted(&translator(), "Shift+F11", false),
            std::slice::from_ref(&overlay)
        );
        assert_eq!(
            wanted(&translator(), "Shift+F11", true),
            [overlay.clone(), screenshot]
        );
        assert_eq!(wanted(&translator(), "", true), [overlay]);
    }

    #[test]
    fn rejects_unusable_screenshot_shortcuts() {
        assert!(validate_screenshot("", &translator()).is_ok());
        assert!(validate_screenshot("Shift+F11", &translator()).is_ok());
        for accelerator in ["Shift+Nothing", "Alt+Ctrl+O"] {
            let error = validate_screenshot(accelerator, &translator()).unwrap_err();
            assert_eq!(error.field.as_deref(), Some("screenshotHotkey"));
        }
    }
}
