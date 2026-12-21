use super::{Shared, companion, status_from};
use crate::{
    app::AppState,
    error::{AppError, AppResult},
};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

const HOST_EXE: &str = "xenon-host.exe";
const REPLY_TIMEOUT: Duration = Duration::from_secs(15);
const EXIT_TIMEOUT: Duration = Duration::from_secs(3);

type Pending = Arc<Mutex<HashMap<u64, mpsc::Sender<Value>>>>;

/// The sidecar's stdin, shared so app replies never wait on lifecycle commands.
pub type Writer = Arc<Mutex<Option<ChildStdin>>>;

pub fn write_line(writer: &Writer, body: &Value) -> bool {
    let mut stdin = writer.lock().expect("remote play writer lock");
    stdin.as_mut().is_some_and(|stdin| {
        writeln!(stdin, "{body}")
            .and_then(|()| stdin.flush())
            .is_ok()
    })
}

pub struct Host {
    child: Child,
    writer: Writer,
    pending: Pending,
    next_id: u64,
}

impl Host {
    pub fn spawn(app: &AppHandle, state_dir: &Path, shared: Arc<Shared>) -> AppResult<Self> {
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
        let stdout = child.stdout.take().expect("piped stdout");
        let writer = shared.writer.clone();
        *writer.lock().expect("remote play writer lock") = child.stdin.take();
        let pending = Pending::default();
        let reader = (app.clone(), pending.clone());
        std::thread::spawn(move || read_messages(reader.0, stdout, reader.1, shared));
        Ok(Self {
            child,
            writer,
            pending,
            next_id: 1,
        })
    }

    pub fn alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    pub fn request(&mut self, mut body: Value, failure: &str) -> AppResult<Value> {
        let id = self.next_id;
        self.next_id += 1;
        body["id"] = id.into();
        let (sender, receiver) = mpsc::channel();
        self.pending
            .lock()
            .expect("remote play lock")
            .insert(id, sender);
        let reply = write_line(&self.writer, &body)
            .then(|| receiver.recv_timeout(REPLY_TIMEOUT).ok())
            .flatten();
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

    pub fn exit(mut self) {
        write_line(&self.writer, &json!({ "cmd": "exit" }));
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

fn read_messages(app: AppHandle, stdout: ChildStdout, pending: Pending, shared: Arc<Shared>) {
    for line in BufReader::new(stdout).lines() {
        let Ok(line) = line else { break };
        let Ok(message) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        match message["event"].as_str() {
            Some("state") => {
                let info = &message["info"];
                shared
                    .phone_connected
                    .store(!info["client"].is_null(), Ordering::Release);
                let _ = app.emit("remote-play", status_from(info, shared.hosting()));
            }
            Some("app") => {
                let app = app.clone();
                tauri::async_runtime::spawn(async move {
                    let body = companion::answer(&app, message["body"].clone()).await;
                    app.state::<AppState>().remote_play.send(&json!({
                        "cmd": "appReply",
                        "request": message["request"],
                        "body": body,
                    }));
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
    shared.phone_connected.store(false, Ordering::Release);
    pending.lock().expect("remote play lock").clear();
}
