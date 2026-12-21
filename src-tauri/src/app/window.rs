use super::{AppState, aspect, background, webview_memory};
use crate::{error::AppResult, models::GameLaunchAction};
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{
    AppHandle, LogicalPosition, LogicalSize, Manager, PhysicalPosition, PhysicalSize,
    WebviewWindow, WindowEvent,
    menu::MenuBuilder,
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};

#[derive(Default)]
struct LifecycleState {
    exiting: AtomicBool,
    start_hidden: AtomicBool,
    maximize_on_show: AtomicBool,
    concealed_for_game: AtomicBool,
}

pub(super) fn manage_lifecycle(app: &tauri::App, start_hidden: bool) {
    app.manage(LifecycleState {
        start_hidden: AtomicBool::new(start_hidden),
        ..LifecycleState::default()
    });
}

pub(super) fn setup(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    aspect::install(app.get_webview_window("main").as_ref())?;
    restore_window(app.handle());
    create_tray(app)?;
    Ok(())
}

pub(super) fn main_page_loaded(window: tauri::Window) {
    let app = window.app_handle();
    let start_hidden = app
        .try_state::<LifecycleState>()
        .is_some_and(|lifecycle| lifecycle.start_hidden.swap(false, Ordering::AcqRel));
    if start_hidden {
        webview_memory::set_background(app, true);
        return;
    }
    let _ = window.show();
    let _ = window.set_focus();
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

pub(super) fn show_main(app: &AppHandle) {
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

pub(super) fn conceal_for_game(app: &AppHandle) {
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

pub(super) fn reveal_after_games(app: &AppHandle) {
    if app.state::<AppState>().sessions.list().is_empty()
        && app
            .state::<LifecycleState>()
            .concealed_for_game
            .swap(false, Ordering::AcqRel)
    {
        show_main(app);
    }
}

pub(super) fn handle_event(window: &tauri::Window, event: &WindowEvent) {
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
    tauri::async_runtime::spawn(async move {
        if let Err(error) = save_runtime_config(app).await {
            log::warn!("window state could not be saved: {error}");
        }
    });
}

async fn save_runtime_config(app: AppHandle) -> AppResult<()> {
    background(move || {
        let state = app.state::<AppState>();
        state
            .config_store
            .update(&state.config, |_| Ok(()))
            .map(|_| ())
    })
    .await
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
    let remote_app = app.clone();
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
        if let Err(error) = save_runtime_config(app.clone()).await {
            log::warn!("configuration could not be saved during exit: {error}");
        }
        if let Err(error) = background(move || {
            discord.shutdown();
            translator.shutdown();
            crate::magpie::shutdown();
            remote_app.state::<AppState>().remote_play.shutdown();
            Ok(())
        })
        .await
        {
            log::warn!("shutdown could not finish cleanly: {error}");
        }
        app.exit(0);
    });
}
