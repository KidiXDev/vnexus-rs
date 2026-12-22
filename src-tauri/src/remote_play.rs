mod companion;
mod diagnostics;
mod host;

use crate::{
    app::AppState,
    error::{AppError, AppResult},
    models::{
        HostingKind, PairedDevice, PairingCode, RemotePlayConfig, RemotePlayDiagnostics,
        RemotePlayStatus,
    },
};
use host::{Host, Writer};
use serde_json::{Map, Value, json};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Listener, Manager};

const PAIRING_TTL_SECS: u64 = 120;
const HOST_RETRY_INTERVAL: Duration = Duration::from_secs(15);
const FOLLOW_INTERVAL: Duration = Duration::from_secs(1);
const FAILED_ATTACH_DELAY: Duration = Duration::from_secs(5);
const MIN_LISTEN_PORT: u16 = 1024;
const MAX_LISTEN_PORT: u16 = 65_534;
const MAX_SERVER_NAME_BYTES: usize = 64;
const EXCLUSIVE_FULLSCREEN_EVENT: &str = "exclusive-fullscreen";
const FORWARDED_EVENTS: [&str; 4] = [
    "game-session",
    "translator-line",
    "translator-result",
    EXCLUSIVE_FULLSCREEN_EVENT,
];

/// State the sidecar reader thread needs without taking the lifecycle lock.
#[derive(Default)]
struct Shared {
    writer: Writer,
    phone_connected: AtomicBool,
    exclusive_fullscreen: AtomicBool,
    hosting: Mutex<Option<HostingKind>>,
}

impl Shared {
    fn hosting(&self) -> Option<HostingKind> {
        *self.hosting.lock().expect("remote play lock")
    }

    fn set_hosting(&self, hosting: Option<HostingKind>) {
        *self.hosting.lock().expect("remote play lock") = hosting;
    }
}

fn lan_address() -> Option<String> {
    let socket = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("192.0.2.1:9").ok()?;
    Some(socket.local_addr().ok()?.ip().to_string())
}

fn status_from(info: &Value, hosting: Option<HostingKind>) -> RemotePlayStatus {
    let mut status: RemotePlayStatus = serde_json::from_value(info.clone()).unwrap_or_default();
    status.hosting = hosting;
    if status.address.is_none() {
        status.address = lan_address();
    }
    if status
        .last_error
        .as_deref()
        .is_some_and(|message| message.trim().is_empty())
    {
        status.last_error = None;
    }
    status
}

fn pairing_code(reply: &Value, info: &Value) -> Option<PairingCode> {
    serde_json::from_value(json!({
        "pin": reply["pin"],
        "secondsLeft": reply["secondsLeft"],
        "fingerprint": info["fingerprint"],
        "serverName": info["serverName"],
        "port": info["port"],
    }))
    .ok()
}

fn sanitize_server_name(name: Option<&str>) -> Option<String> {
    let trimmed = name?.trim();
    if trimmed.is_empty() {
        return None;
    }
    let mut end = trimmed.len().min(MAX_SERVER_NAME_BYTES);
    while end > 0 && !trimmed.is_char_boundary(end) {
        end -= 1;
    }
    (end > 0).then(|| trimmed[..end].to_string())
}

fn listen_config_value(config: &RemotePlayConfig) -> Value {
    let mut object = Map::new();
    object.insert(
        "port".into(),
        json!(config.port.clamp(MIN_LISTEN_PORT, MAX_LISTEN_PORT)),
    );
    object.insert("discovery".into(), json!(config.discovery));
    object.insert("allowKeyboard".into(), json!(config.allow_keyboard));
    object.insert(
        "allowSystemKeys".into(),
        json!(config.allow_keyboard && config.allow_system_keys),
    );
    if let Some(name) = sanitize_server_name(config.server_name.as_deref()) {
        object.insert("serverName".into(), json!(name));
    }
    Value::Object(object)
}

fn listen_request(config: &RemotePlayConfig) -> Value {
    json!({
        "cmd": "listen",
        "config": listen_config_value(config),
    })
}

fn attach_request(hwnd: i64, config: &RemotePlayConfig) -> Value {
    json!({
        "cmd": "attach",
        "hwnd": hwnd,
        "config": {
            "audio": config.audio,
            "bitrateKbps": config.quality.bitrate_kbps(),
            "fps": config.fps.clamp(1, 120),
            "hardwareEncoder": config.hardware_encoder,
            "inputMode": config.input_mode,
            "followMagpie": true,
        },
    })
}

fn settled_window(
    previous: &mut Option<isize>,
    listening: bool,
    newest: bool,
    window: impl FnOnce() -> Option<isize>,
) -> Option<isize> {
    let current = if listening && newest { window() } else { None };
    let settled = current.filter(|_| current == *previous);
    *previous = current;
    settled
}

fn needs_attach(attached: Option<&Value>, streaming: bool, wanted: &Value) -> bool {
    !streaming || attached != Some(wanted)
}

fn forwarded(event: &str, phone_connected: bool) -> bool {
    phone_connected && FORWARDED_EVENTS.contains(&event)
}

#[derive(Default)]
struct Inner {
    host: Option<Host>,
    listening: bool,
    listen_config: Option<Value>,
    game: Option<String>,
    attached: Option<Value>,
}

pub struct RemotePlay {
    app: AppHandle,
    state_dir: PathBuf,
    shared: Arc<Shared>,
    inner: Mutex<Inner>,
}

impl RemotePlay {
    pub fn new(app: AppHandle, state_dir: PathBuf) -> Self {
        Self {
            app,
            state_dir,
            shared: Arc::default(),
            inner: Mutex::default(),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().expect("remote play lock")
    }

    fn config(&self) -> RemotePlayConfig {
        self.app
            .state::<AppState>()
            .config
            .read()
            .expect("config lock poisoned")
            .remote_play
            .clone()
    }

    fn host<'a>(&self, inner: &'a mut Inner) -> AppResult<&'a mut Host> {
        if !inner.host.as_mut().is_some_and(Host::alive) {
            inner.listening = false;
            inner.listen_config = None;
            inner.game = None;
            self.shared.set_hosting(None);
            inner.host = Some(Host::spawn(
                &self.app,
                &self.state_dir,
                self.shared.clone(),
            )?);
        }
        Ok(inner.host.as_mut().expect("host started"))
    }

    fn listen(&self, inner: &mut Inner) -> AppResult<()> {
        let config = self.config();
        let desired = listen_config_value(&config);
        if inner.listening
            && inner.listen_config.as_ref() == Some(&desired)
            && inner.host.as_mut().is_some_and(Host::alive)
        {
            return Ok(());
        }
        let reply = self
            .host(inner)?
            .request(listen_request(&config), "Remote Play could not start")?;
        inner.listening = true;
        inner.listen_config = Some(desired);
        let status = status_from(&reply["info"], self.shared.hosting());
        let _ = self.app.emit("remote-play", status);
        Ok(())
    }

    fn stop_listening(&self, inner: &mut Inner) {
        inner.listening = false;
        inner.listen_config = None;
        inner.game = None;
        self.shared.set_hosting(None);
        if let Some(host) = inner.host.as_mut() {
            for cmd in ["stopPairing", "stop"] {
                let _ = host.request(json!({ "cmd": cmd }), "Remote Play could not stop");
            }
        }
    }

    /// Keeps the host listening while Remote Play is enabled and forwards app events.
    pub fn watch(app: AppHandle) {
        for event in FORWARDED_EVENTS {
            let handle = app.clone();
            app.listen(event, move |message| {
                let remote_play = &handle.state::<AppState>().remote_play;
                if !forwarded(
                    event,
                    remote_play.shared.phone_connected.load(Ordering::Acquire),
                ) {
                    return;
                }
                let payload =
                    serde_json::from_str::<Value>(message.payload()).unwrap_or(Value::Null);
                remote_play.send(&json!({
                    "cmd": "appEvent",
                    "body": { "event": event, "payload": payload },
                }));
            });
        }
        std::thread::spawn(move || {
            loop {
                app.state::<AppState>().remote_play.refresh();
                std::thread::sleep(HOST_RETRY_INTERVAL);
            }
        });
    }

    fn refresh(&self) {
        let mut inner = self.lock();
        if !self.config().enabled {
            return;
        }
        if let Err(error) = self.listen(&mut inner) {
            log::warn!("Remote Play could not listen: {}", error.message);
        }
    }

    /// Writes to the sidecar without waiting, so replies never wait on lifecycle commands.
    fn send(&self, body: &Value) {
        host::write_line(&self.shared.writer, body);
    }

    pub fn on_session_started(&self, game_id: String) {
        let app = self.app.clone();
        std::thread::spawn(move || {
            let remote_play = &app.state::<AppState>().remote_play;
            remote_play.follow_game(&game_id);
            remote_play.set_exclusive_fullscreen(false);
        });
    }

    pub fn exclusive_fullscreen(&self) -> bool {
        self.shared.exclusive_fullscreen.load(Ordering::Acquire)
    }

    fn set_exclusive_fullscreen(&self, active: bool) {
        if self
            .shared
            .exclusive_fullscreen
            .swap(active, Ordering::AcqRel)
            == active
        {
            return;
        }
        if active {
            log::warn!("Remote Play can't capture the game in exclusive fullscreen");
        }
        let _ = self.app.emit(EXCLUSIVE_FULLSCREEN_EVENT, active);
    }

    /// Hosts the game's current window whenever the host is listening, even when Remote Play
    /// is enabled after the game started. The most recently started game owns the stream.
    fn follow_game(&self, game_id: &str) {
        let sessions = &self.app.state::<AppState>().sessions;
        let mut previous = None;
        while sessions.is_running(game_id) {
            std::thread::sleep(FOLLOW_INTERVAL);
            let mut inner = self.lock();
            let settled = settled_window(
                &mut previous,
                inner.listening,
                sessions.is_newest(game_id),
                || {
                    let pids = sessions.process_ids(game_id);
                    self.set_exclusive_fullscreen(crate::game_window::exclusive_fullscreen(&pids));
                    crate::game_window::main_window_for(&pids)
                },
            );
            let Some(window) = settled else {
                continue;
            };
            let request = attach_request(window as i64, &self.config());
            let streaming = inner.host.as_mut().is_some_and(Host::alive)
                && inner.host.as_mut().is_some_and(|host| {
                    host.request(json!({ "cmd": "info" }), "Remote Play is unavailable")
                        .is_ok_and(|reply| !reply["info"]["target"].is_null())
                });
            if !needs_attach(inner.attached.as_ref(), streaming, &request) {
                continue;
            }
            log::info!("Remote Play attaches to the game window");
            if let Err(error) = self.host_game(&mut inner, game_id, request) {
                log::warn!("Remote Play could not host the game: {}", error.message);
                drop(inner);
                std::thread::sleep(FAILED_ATTACH_DELAY);
            }
        }
    }

    fn host_game(&self, inner: &mut Inner, game_id: &str, request: Value) -> AppResult<()> {
        if !self.config().enabled {
            return Ok(());
        }
        self.listen(inner)?;
        self.host(inner)?
            .request(request.clone(), "Remote Play could not stream the game")?;
        inner.game = Some(game_id.to_string());
        inner.attached = Some(request);
        self.shared.set_hosting(Some(HostingKind::Game));
        Ok(())
    }

    pub fn on_session_stopped(&self, game_id: String) {
        let app = self.app.clone();
        std::thread::spawn(move || {
            let remote_play = &app.state::<AppState>().remote_play;
            let mut inner = remote_play.lock();
            if inner.game.as_deref() != Some(game_id.as_str()) {
                return;
            }
            inner.game = None;
            inner.attached = None;
            remote_play.shared.set_hosting(None);
            if let Some(host) = inner.host.as_mut() {
                let _ = host.request(json!({ "cmd": "detach" }), "Remote Play could not stop");
            }
        });
    }

    pub fn config_changed(&self, config: &RemotePlayConfig) {
        if config.enabled {
            let app = self.app.clone();
            std::thread::spawn(move || app.state::<AppState>().remote_play.refresh());
        } else {
            let mut inner = self.lock();
            if !self.config().enabled {
                self.stop_listening(&mut inner);
            }
        }
    }

    pub fn start_pairing(&self) -> AppResult<PairingCode> {
        let mut inner = self.lock();
        if !self.config().enabled {
            return Err(AppError::new("remote_play", "Remote Play is disabled"));
        }
        let failure = "Remote Play could not start pairing";
        self.listen(&mut inner)?;
        let host = self.host(&mut inner)?;
        let reply = host.request(
            json!({ "cmd": "startPairing", "ttlSecs": PAIRING_TTL_SECS }),
            failure,
        )?;
        let info = host.request(json!({ "cmd": "info" }), failure)?;
        pairing_code(&reply, &info["info"]).ok_or_else(|| AppError::new("remote_play", failure))
    }

    pub fn stop_pairing(&self) {
        if let Some(host) = self.lock().host.as_mut() {
            let _ = host.request(
                json!({ "cmd": "stopPairing" }),
                "Remote Play could not stop pairing",
            );
        }
    }

    fn status_locked(&self, inner: &mut Inner) -> AppResult<RemotePlayStatus> {
        let reply = self
            .host(inner)?
            .request(json!({ "cmd": "info" }), "Remote Play is unavailable")?;
        Ok(status_from(&reply["info"], self.shared.hosting()))
    }

    pub fn status(&self) -> AppResult<RemotePlayStatus> {
        self.status_locked(&mut self.lock())
    }

    pub fn devices(&self) -> AppResult<Vec<PairedDevice>> {
        let mut inner = self.lock();
        let reply = self.host(&mut inner)?.request(
            json!({ "cmd": "listDevices" }),
            "Paired devices could not be loaded",
        )?;
        serde_json::from_value(reply["devices"].clone())
            .map_err(|_| AppError::new("remote_play", "Paired devices could not be loaded"))
    }

    pub fn forget_device(&self, fingerprint: String) -> AppResult<()> {
        let mut inner = self.lock();
        self.host(&mut inner)?.request(
            json!({ "cmd": "forgetDevice", "fingerprint": fingerprint }),
            "The device could not be removed",
        )?;
        Ok(())
    }

    pub fn forget_all_devices(&self) -> AppResult<()> {
        let mut inner = self.lock();
        self.host(&mut inner)?.request(
            json!({ "cmd": "forgetAllDevices" }),
            "Paired devices could not be cleared",
        )?;
        Ok(())
    }

    pub fn diagnostics(&self) -> AppResult<RemotePlayDiagnostics> {
        let config = self.config();
        let now = diagnostics::unix_now();
        if !config.enabled {
            return Ok(diagnostics::build(&config, None, None, None, None, now));
        }

        let (status, host_error, paired_count) = {
            let mut inner = self.lock();
            if let Err(error) = self.listen(&mut inner) {
                (None, Some(error.message), None)
            } else {
                match self.status_locked(&mut inner) {
                    Ok(status) => {
                        let count = self
                            .host(&mut inner)
                            .and_then(|host| {
                                host.request(
                                    json!({ "cmd": "listDevices" }),
                                    "Paired devices could not be loaded",
                                )
                            })
                            .ok()
                            .and_then(|reply| {
                                serde_json::from_value::<Vec<PairedDevice>>(
                                    reply["devices"].clone(),
                                )
                                .ok()
                            })
                            .map(|list| list.len());
                        (Some(status), None, count)
                    }
                    Err(error) => (None, Some(error.message), None),
                }
            }
        };

        let tcp_rtt_ms = status
            .as_ref()
            .map(|value| value.port.unwrap_or(config.port))
            .and_then(diagnostics::probe_local_tcp);

        Ok(diagnostics::build(
            &config,
            status.as_ref(),
            host_error.as_deref(),
            paired_count,
            tcp_rtt_ms,
            now,
        ))
    }

    pub fn shutdown(&self) {
        let mut inner = self.lock();
        inner.listening = false;
        inner.listen_config = None;
        inner.game = None;
        if let Some(host) = inner.host.take() {
            host.exit();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{RemotePlayConfig, RemotePlayInputMode, RemotePlayQuality};

    #[test]
    fn builds_attach_requests() {
        let config = RemotePlayConfig {
            audio: false,
            quality: RemotePlayQuality::Ultra,
            fps: 30,
            hardware_encoder: false,
            input_mode: RemotePlayInputMode::PostMessage,
            ..RemotePlayConfig::default()
        };
        assert_eq!(
            attach_request(42, &config),
            json!({
                "cmd": "attach",
                "hwnd": 42,
                "config": {
                    "audio": false,
                    "bitrateKbps": 35_000,
                    "fps": 30,
                    "hardwareEncoder": false,
                    "inputMode": "postMessage",
                    "followMagpie": true,
                },
            })
        );
    }

    #[test]
    fn follows_a_game_that_started_before_remote_play() {
        let mut previous = None;
        let mut poll =
            |listening, newest, window| settled_window(&mut previous, listening, newest, || window);
        assert_eq!(poll(false, true, Some(7)), None, "remote play is off");
        assert_eq!(poll(false, true, Some(7)), None, "still off");
        assert_eq!(poll(true, true, Some(7)), None, "first look");
        assert_eq!(poll(true, true, Some(7)), Some(7), "settled");
        assert_eq!(poll(true, true, Some(9)), None, "window changed");
        assert_eq!(poll(true, true, Some(9)), Some(9), "settled again");
        assert_eq!(poll(true, false, Some(9)), None, "a newer game streams");
        assert_eq!(poll(true, true, Some(9)), None, "newest again, first look");
        assert_eq!(poll(true, true, Some(9)), Some(9));
        assert_eq!(poll(true, true, None), None, "window closed");
    }

    #[test]
    fn attaches_again_after_a_new_window_changed_settings_or_lost_capture() {
        let config = RemotePlayConfig::default();
        let muted = RemotePlayConfig {
            audio: !config.audio,
            ..config.clone()
        };
        let attached = attach_request(7, &config);
        assert!(needs_attach(None, false, &attached));
        assert!(!needs_attach(Some(&attached), true, &attached));
        assert!(needs_attach(Some(&attached), false, &attached));
        assert!(needs_attach(
            Some(&attached),
            true,
            &attach_request(9, &config)
        ));
        assert!(needs_attach(
            Some(&attached),
            true,
            &attach_request(7, &muted)
        ));
    }

    #[test]
    fn builds_listen_requests_with_sanitized_fields() {
        let config = RemotePlayConfig {
            port: 49000,
            discovery: false,
            allow_keyboard: false,
            allow_system_keys: true,
            server_name: Some("  Living Room PC  ".into()),
            ..RemotePlayConfig::default()
        };
        assert_eq!(
            listen_request(&config),
            json!({
                "cmd": "listen",
                "config": {
                    "port": 49000,
                    "discovery": false,
                    "allowKeyboard": false,
                    "allowSystemKeys": false,
                    "serverName": "Living Room PC",
                },
            })
        );

        let default_req = listen_request(&RemotePlayConfig::default());
        assert!(default_req["config"].get("serverName").is_none());
    }

    #[test]
    fn app_replies_go_out_while_a_lifecycle_command_holds_the_lock() {
        let mut child = std::process::Command::new(if cfg!(windows) { "findstr" } else { "cat" })
            .args(if cfg!(windows) { &["x"][..] } else { &[][..] })
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let shared = Shared::default();
        *shared.writer.lock().unwrap() = child.stdin.take();
        let inner = Mutex::new(Inner::default());
        let held = inner.lock().unwrap();
        let sent = std::thread::scope(|scope| {
            scope
                .spawn(|| host::write_line(&shared.writer, &json!({ "cmd": "appReply" })))
                .join()
                .unwrap()
        });
        drop(held);
        assert!(sent);
        drop(shared);
        let _ = child.kill();
        let _ = child.wait();
    }

    #[test]
    fn forwards_only_session_and_translator_events_to_a_connected_phone() {
        assert!(forwarded("game-session", true));
        assert!(forwarded("translator-line", true));
        assert!(forwarded("translator-result", true));
        assert!(forwarded("exclusive-fullscreen", true));
        assert!(!forwarded("game-session", false));
        assert!(!forwarded("remote-play", true));
        assert!(!forwarded("config-changed", true));
    }

    #[test]
    fn builds_pairing_codes_from_host_info() {
        let reply = json!({ "ok": true, "pin": "482913", "secondsLeft": 120 });
        let info =
            json!({ "fingerprint": "ab".repeat(32), "serverName": "DESKTOP-1", "port": 48010 });
        let code = pairing_code(&reply, &info).expect("pairing code");
        assert_eq!(code.pin, "482913");
        assert_eq!(code.seconds_left, 120);
        assert_eq!(code.fingerprint, "ab".repeat(32));
        assert_eq!(code.server_name, "DESKTOP-1");
        assert_eq!(code.port, 48010);
        assert!(pairing_code(&reply, &json!({ "serverName": "DESKTOP-1" })).is_none());
    }

    #[test]
    fn reads_host_status() {
        let info = json!({
            "state": "streaming",
            "pairing": { "active": false },
            "address": "192.168.0.20",
            "port": 48010,
            "width": 1920,
            "height": 1080,
            "fps": 60,
            "client": { "address": "192.168.0.31:5000", "deviceName": "Pixel", "fingerprint": "ab", "screenWidth": 2400, "screenHeight": 1080, "connectedAtUnix": 1 },
            "failure": null,
            "lastError": "",
        });
        let status = status_from(&info, Some(HostingKind::Game));
        assert_eq!(json!(status.state), "streaming");
        assert_eq!(status.hosting, Some(HostingKind::Game));
        assert_eq!(
            status.client.map(|client| client.device_name).as_deref(),
            Some("Pixel")
        );
        assert_eq!(status.address.as_deref(), Some("192.168.0.20"));

        let idle = status_from(
            &json!({ "state": "listening", "pairing": { "active": true, "pin": "1" } }),
            None,
        );
        assert_eq!(json!(idle.state), "listening");
        assert!(idle.pairing.active);
        assert!(idle.width.is_none());
    }
}
