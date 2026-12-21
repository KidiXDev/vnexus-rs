use crate::{
    app::AppState,
    error::{AppError, AppResult},
    models::{HostingKind, PairedDevice, PairingCode, RemotePlayConfig, RemotePlayStatus},
};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

const HOST_EXE: &str = "xenon-host.exe";
const REPLY_TIMEOUT: Duration = Duration::from_secs(15);
const EXIT_TIMEOUT: Duration = Duration::from_secs(3);
const PAIRING_TTL_SECS: u64 = 120;
const PAIRING_MONITOR: i64 = 0;

type Pending = Arc<Mutex<HashMap<u64, mpsc::Sender<Value>>>>;
type SharedKind = Arc<Mutex<Option<HostingKind>>>;

#[derive(Debug, Clone, PartialEq)]
enum Hosting {
    Game(String),
    Pairing,
}

impl Hosting {
    fn kind(&self) -> HostingKind {
        match self {
            Self::Game(_) => HostingKind::Game,
            Self::Pairing => HostingKind::Pairing,
        }
    }
}

struct Host {
    child: Child,
    stdin: ChildStdin,
    pending: Pending,
    next_id: u64,
}

impl Host {
    fn spawn(app: &AppHandle, state_dir: &Path, kind: SharedKind) -> AppResult<Self> {
        let exe = std::env::current_exe()?.with_file_name(HOST_EXE);
        let mut command = Command::new(&exe);
        command
            .arg("--state-dir")
            .arg(state_dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        let mut child = command.spawn().map_err(|error| {
            log::error!("starting {} failed: {error}", exe.display());
            AppError::new("remote_play", "Remote Play could not start")
        })?;
        let stdin = child.stdin.take().expect("piped stdin");
        let stdout = child.stdout.take().expect("piped stdout");
        let pending = Pending::default();
        let reader = (app.clone(), pending.clone());
        std::thread::spawn(move || read_messages(reader.0, stdout, reader.1, kind));
        Ok(Self {
            child,
            stdin,
            pending,
            next_id: 1,
        })
    }

    fn alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    fn request(&mut self, mut body: Value, failure: &str) -> AppResult<Value> {
        let id = self.next_id;
        self.next_id += 1;
        body["id"] = id.into();
        let (sender, receiver) = mpsc::channel();
        self.pending
            .lock()
            .expect("remote play lock")
            .insert(id, sender);
        let reply = writeln!(self.stdin, "{body}")
            .and_then(|()| self.stdin.flush())
            .ok()
            .and_then(|()| receiver.recv_timeout(REPLY_TIMEOUT).ok());
        self.pending.lock().expect("remote play lock").remove(&id);
        let Some(reply) = reply else {
            log::error!("xenon-host did not answer {}", body["cmd"]);
            return Err(AppError::new("remote_play", failure));
        };
        if reply["ok"] != true {
            log::warn!("xenon-host {} failed: {}", body["cmd"], reply["error"]);
            return Err(AppError::new("remote_play", failure));
        }
        Ok(reply)
    }

    fn exit(mut self) {
        let _ = writeln!(self.stdin, r#"{{"cmd":"exit"}}"#).and_then(|()| self.stdin.flush());
        let deadline = Instant::now() + EXIT_TIMEOUT;
        while Instant::now() < deadline {
            if !self.alive() {
                return;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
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
    status
}

fn read_messages(app: AppHandle, stdout: ChildStdout, pending: Pending, kind: SharedKind) {
    for line in BufReader::new(stdout).lines() {
        let Ok(line) = line else { break };
        let Ok(message) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        match message["event"].as_str() {
            Some("state") => {
                let hosting = *kind.lock().expect("remote play lock");
                let _ = app.emit("remote-play", status_from(&message["info"], hosting));
                let app = app.clone();
                std::thread::spawn(move || {
                    app.state::<AppState>().remote_play.end_finished_pairing();
                });
            }
            Some("fatal") => log::error!("xenon-host stopped: {}", message["error"]),
            _ => {
                let sender = message["id"]
                    .as_u64()
                    .and_then(|id| pending.lock().expect("remote play lock").remove(&id));
                if let Some(sender) = sender {
                    let _ = sender.send(message);
                }
            }
        }
    }
    pending.lock().expect("remote play lock").clear();
}

fn start_request(target: &str, value: i64, config: &RemotePlayConfig) -> Value {
    let mut request = json!({
        "cmd": "start",
        "config": {
            "audio": config.audio,
            "bitrateKbps": config.quality.bitrate_kbps(),
        },
    });
    request[target] = value.into();
    request
}

#[derive(Default)]
struct Inner {
    host: Option<Host>,
    hosting: Option<Hosting>,
    kind: SharedKind,
}

impl Inner {
    fn host(&mut self, app: &AppHandle, state_dir: &Path) -> AppResult<&mut Host> {
        if !self.host.as_mut().is_some_and(Host::alive) {
            self.set_hosting(None);
            self.host = Some(Host::spawn(app, state_dir, self.kind.clone())?);
        }
        Ok(self.host.as_mut().expect("host started"))
    }

    fn set_hosting(&mut self, hosting: Option<Hosting>) {
        *self.kind.lock().expect("remote play lock") = hosting.as_ref().map(Hosting::kind);
        self.hosting = hosting;
    }

    fn stop_stream(&mut self) {
        self.set_hosting(None);
        if let Some(host) = self.host.as_mut() {
            for cmd in ["stopPairing", "stop"] {
                let _ = host.request(json!({ "cmd": cmd }), "Remote Play could not stop");
            }
        }
    }
}

pub struct RemotePlay {
    app: AppHandle,
    state_dir: PathBuf,
    inner: Mutex<Inner>,
}

impl RemotePlay {
    pub fn new(app: AppHandle, state_dir: PathBuf) -> Self {
        Self {
            app,
            state_dir,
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

    pub fn on_session_started(&self, game_id: String) {
        if !self.config().enabled {
            return;
        }
        let app = self.app.clone();
        std::thread::spawn(move || {
            let Some(hwnd) = crate::magpie::wait_for_window(&app, &game_id) else {
                return;
            };
            if let Err(error) = app.state::<AppState>().remote_play.host_game(game_id, hwnd) {
                log::warn!("Remote Play could not host the game: {}", error.message);
            }
        });
    }

    fn host_game(&self, game_id: String, hwnd: isize) -> AppResult<()> {
        let config = self.config();
        if !config.enabled {
            return Ok(());
        }
        let mut inner = self.lock();
        inner.host(&self.app, &self.state_dir)?.request(
            start_request("hwnd", hwnd as i64, &config),
            "Remote Play could not stream the game",
        )?;
        inner.set_hosting(Some(Hosting::Game(game_id)));
        Ok(())
    }

    pub fn on_session_stopped(&self, game_id: String) {
        let app = self.app.clone();
        std::thread::spawn(move || {
            let state = app.state::<AppState>();
            let mut inner = state.remote_play.lock();
            if inner.hosting == Some(Hosting::Game(game_id)) {
                inner.stop_stream();
            }
        });
    }

    pub fn config_changed(&self, config: &RemotePlayConfig) {
        let mut inner = self.lock();
        if !config.enabled && matches!(inner.hosting, Some(Hosting::Game(_))) {
            inner.stop_stream();
        }
    }

    pub fn start_pairing(&self) -> AppResult<PairingCode> {
        let config = self.config();
        let mut inner = self.lock();
        let unhosted = inner.hosting.is_none();
        let host = inner.host(&self.app, &self.state_dir)?;
        if unhosted {
            host.request(
                start_request("monitor", PAIRING_MONITOR, &config),
                "Remote Play could not start pairing",
            )?;
        }
        let reply = host.request(
            json!({ "cmd": "startPairing", "ttlSecs": PAIRING_TTL_SECS }),
            "Remote Play could not start pairing",
        )?;
        if unhosted {
            inner.set_hosting(Some(Hosting::Pairing));
        }
        serde_json::from_value(reply)
            .map_err(|_| AppError::new("remote_play", "Remote Play could not start pairing"))
    }

    pub fn stop_pairing(&self) {
        let mut inner = self.lock();
        if inner.hosting == Some(Hosting::Pairing) {
            inner.stop_stream();
        } else if let Some(host) = inner.host.as_mut() {
            let _ = host.request(
                json!({ "cmd": "stopPairing" }),
                "Remote Play could not stop pairing",
            );
        }
    }

    fn end_finished_pairing(&self) {
        let mut inner = self.lock();
        if inner.hosting != Some(Hosting::Pairing) {
            return;
        }
        let active = inner.host.as_mut().and_then(|host| {
            host.request(json!({ "cmd": "info" }), "Remote Play is unavailable")
                .ok()
        });
        if active.is_none_or(|reply| reply["info"]["pairing"]["active"] != true) {
            inner.stop_stream();
        }
    }

    pub fn status(&self) -> AppResult<RemotePlayStatus> {
        let mut inner = self.lock();
        let reply = inner
            .host(&self.app, &self.state_dir)?
            .request(json!({ "cmd": "info" }), "Remote Play is unavailable")?;
        Ok(status_from(
            &reply["info"],
            inner.hosting.as_ref().map(Hosting::kind),
        ))
    }

    pub fn devices(&self) -> AppResult<Vec<PairedDevice>> {
        let reply = self.lock().host(&self.app, &self.state_dir)?.request(
            json!({ "cmd": "listDevices" }),
            "Paired devices could not be loaded",
        )?;
        serde_json::from_value(reply["devices"].clone())
            .map_err(|_| AppError::new("remote_play", "Paired devices could not be loaded"))
    }

    pub fn forget_device(&self, fingerprint: String) -> AppResult<()> {
        self.lock().host(&self.app, &self.state_dir)?.request(
            json!({ "cmd": "forgetDevice", "fingerprint": fingerprint }),
            "The device could not be removed",
        )?;
        Ok(())
    }

    pub fn shutdown(&self) {
        let mut inner = self.lock();
        inner.set_hosting(None);
        if let Some(host) = inner.host.take() {
            host.exit();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::RemotePlayConfig;

    #[test]
    fn builds_start_requests() {
        let config = RemotePlayConfig {
            audio: false,
            ..RemotePlayConfig::default()
        };
        assert_eq!(
            start_request("hwnd", 42, &config),
            json!({
                "cmd": "start",
                "hwnd": 42,
                "config": { "audio": false, "bitrateKbps": 12_000 },
            })
        );
        assert_eq!(start_request("monitor", 0, &config)["monitor"], 0);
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
            &json!({ "state": "idle", "pairing": { "active": true, "pin": "1" } }),
            None,
        );
        assert_eq!(json!(idle.state), "idle");
        assert!(idle.pairing.active);
        assert!(idle.width.is_none());
    }
}
