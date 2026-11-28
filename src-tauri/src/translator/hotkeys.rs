use super::models::TranslatorAction;
use crate::{app::AppState, commands::translator::run_action};
use std::{
    collections::{BTreeMap, HashMap},
    sync::Mutex,
};
use tauri::{AppHandle, Manager, Wry, plugin::TauriPlugin};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

#[derive(Default)]
pub struct Hotkeys {
    bindings: Mutex<HashMap<u32, TranslatorAction>>,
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
            tauri::async_runtime::spawn_blocking(move || {
                if let Err(error) = run_action(&app, &app.state::<AppState>(), action) {
                    log::warn!("hotkey {action:?} failed: {}", error.message);
                }
            });
        })
        .build()
}

pub fn apply(app: &AppHandle, hotkeys: &BTreeMap<TranslatorAction, String>) {
    let manager = app.global_shortcut();
    let _ = manager.unregister_all();
    let mut bindings = HashMap::new();
    let mut errors = Vec::new();
    for (action, accelerator) in hotkeys {
        let registered = accelerator
            .parse::<Shortcut>()
            .ok()
            .filter(|shortcut| manager.register(*shortcut).is_ok());
        match registered {
            Some(shortcut) => {
                bindings.insert(shortcut.id(), *action);
            }
            None => errors.push(accelerator.clone()),
        }
    }
    let state = app.state::<Hotkeys>();
    *state.bindings.lock().expect("hotkey bindings lock") = bindings;
    *state.errors.lock().expect("hotkey errors lock") = errors;
}
