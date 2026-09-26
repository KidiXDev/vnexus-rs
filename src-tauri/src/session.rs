use crate::{
    db::Database,
    error::{AppError, AppResult},
    installer::PinnedArchive,
    models::{GameSessionEvent, RunningGame},
    validation::validate_game_id,
};
use std::{
    collections::HashMap,
    future::Future,
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tauri::{AppHandle, Emitter};
use tokio::sync::Notify;

#[path = "session_process.rs"]
mod process;
#[cfg(test)]
use process::quote_windows_argument;
#[cfg(windows)]
use process::{ProcessTree, start_process_tree, stop_process_tree, wait_for_process_tree};

const CHECKPOINT_INTERVAL: Duration = Duration::from_secs(60);
const FINAL_PERSIST_RETRY_DELAYS: [Duration; 2] =
    [Duration::from_millis(100), Duration::from_millis(300)];
const LOCALE_EMULATOR: PinnedArchive = PinnedArchive {
    label: "Locale Emulator",
    url: "https://github.com/KidiXDev/Locale-Emulator/releases/download/v1.0.0/Locale-Emulator-CLI.zip",
    sha256: "bd67f7f3ee312f53ad2a4634399ce276ab5ba5e348a678afc8f5bda4dd0af0d9",
    max_archive: 128 * 1024 * 1024,
    max_unpacked: 256 * 1024 * 1024,
    entries: &[("", "")],
    verify_files: &["LEProc.exe"],
    marker: ".leproc.sha256",
};

#[derive(Clone)]
pub struct SessionManager {
    db: Database,
    app: AppHandle,
    locale_dir: PathBuf,
    locale_lock: Arc<tokio::sync::Mutex<()>>,
    slots: Arc<Mutex<HashMap<String, Slot>>>,
    next_order: Arc<AtomicU64>,
}

impl SessionManager {
    pub fn new(db: Database, app: AppHandle, locale_dir: PathBuf) -> Self {
        Self {
            db,
            app,
            locale_dir,
            locale_lock: Arc::new(tokio::sync::Mutex::new(())),
            slots: Arc::new(Mutex::new(HashMap::new())),
            next_order: Arc::new(AtomicU64::new(0)),
        }
    }

    pub async fn launch(&self, game_id: &str) -> AppResult<RunningGame> {
        let game_id = game_id.trim().to_string();
        validate_game_id(&game_id)?;
        self.reserve(&game_id)?;

        let result = self.launch_reserved(game_id.clone()).await;
        if result.is_err() {
            self.remove_reservation(&game_id);
        }
        result
    }

    pub async fn stop(&self, game_id: &str) -> AppResult<()> {
        validate_game_id(game_id)?;
        let session = self.running_session(game_id)?;
        session.stop_requested.store(true, Ordering::Release);
        if let Err(error) = stop_process_tree(&session.process) {
            session.stop_requested.store(false, Ordering::Release);
            log::error!("failed to stop game {game_id}: {error}");
            return Err(AppError::new("io", "The game process could not be stopped"));
        }
        let waited = tokio::task::spawn_blocking({
            let session = session.clone();
            move || wait_for_process_tree(&session.process)
        })
        .await
        .map_err(join_error)
        .and_then(|result| result);
        if let Err(error) = waited {
            log::error!("stopped process confirmation failed: {error}");
        }
        self.finalize(game_id, session, "stopped").await;
        Ok(())
    }

    pub fn list(&self) -> Vec<RunningGame> {
        let mut games: Vec<_> = self
            .slots
            .lock()
            .expect("session lock poisoned")
            .values()
            .filter_map(|slot| match slot {
                Slot::Running(session) => Some((session.order, session.running_now())),
                Slot::Reserved => None,
            })
            .collect();
        games.sort_by_key(|(order, _)| *order);
        games.into_iter().map(|(_, game)| game).collect()
    }

    pub fn is_running(&self, game_id: &str) -> bool {
        matches!(
            self.slots
                .lock()
                .expect("session lock poisoned")
                .get(game_id),
            Some(Slot::Running(_))
        )
    }

    pub fn is_busy(&self, game_id: &str) -> bool {
        self.slots
            .lock()
            .expect("session lock poisoned")
            .contains_key(game_id)
    }

    pub fn process_ids(&self, game_id: &str) -> Vec<u32> {
        match self
            .slots
            .lock()
            .expect("session lock poisoned")
            .get(game_id)
        {
            Some(Slot::Running(session)) => session.process.pids(),
            _ => Vec::new(),
        }
    }

    pub fn has_busy_sessions(&self) -> bool {
        !self.slots.lock().expect("session lock poisoned").is_empty()
    }

    pub async fn detach_all(&self) -> AppResult<()> {
        let sessions: Vec<_> = self
            .slots
            .lock()
            .expect("session lock poisoned")
            .values()
            .filter_map(|slot| match slot {
                Slot::Running(session) => Some(session.clone()),
                Slot::Reserved => None,
            })
            .collect();

        for session in &sessions {
            self.persist(session, false).await?;
        }
        for session in &sessions {
            if !session.finalized.swap(true, Ordering::AcqRel) {
                session.cancel.notify_waiters();
            }
        }
        self.slots.lock().expect("session lock poisoned").clear();
        Ok(())
    }

    async fn launch_reserved(&self, game_id: String) -> AppResult<RunningGame> {
        let db = self.db.clone();
        let lookup_id = game_id.clone();
        let game = tokio::task::spawn_blocking(move || db.get_game(&lookup_id))
            .await
            .map_err(join_error)??;
        let executable = game
            .executable_path
            .as_deref()
            .map(PathBuf::from)
            .filter(|path| path.is_file())
            .ok_or_else(|| {
                AppError::new("not_found", "Configure a valid game executable first")
                    .with_field("executablePath")
            })?;

        let (program, arguments) = if game.launch_in_japanese {
            let locale = self.ensure_locale_emulator().await?;
            let mut arguments = vec!["-run".to_string(), executable.to_string_lossy().into()];
            arguments.extend(game.launch_arguments.clone());
            (locale, arguments)
        } else {
            (executable.clone(), game.launch_arguments.clone())
        };
        let working_dir = executable
            .parent()
            .ok_or_else(|| AppError::invalid("executablePath", "Executable has no parent folder"))?
            .to_path_buf();
        let process = tokio::task::spawn_blocking(move || {
            start_process_tree(&program, &arguments, &working_dir)
        })
        .await
        .map_err(join_error)??;

        let started_at = unix_now();
        let running = RunningGame {
            game_id: game_id.clone(),
            title: game.title,
            pid: process.pid,
            started_at,
            total_playtime_seconds: game.playtime_seconds,
        };
        let session = Arc::new(Session {
            running: running.clone(),
            started: Instant::now(),
            order: self.next_order.fetch_add(1, Ordering::Relaxed),
            committed_seconds: AtomicU64::new(0),
            finalized: AtomicBool::new(false),
            stop_requested: AtomicBool::new(false),
            persist_lock: tokio::sync::Mutex::new(()),
            cancel: Notify::new(),
            process,
        });

        if !self.install_running(&game_id, session.clone()) {
            let _ = stop_process_tree(&session.process);
            return Err(AppError::new("io", "Game launch was cancelled"));
        }
        self.emit(GameSessionEvent::Started {
            running: running.clone(),
        });
        self.spawn_monitor(game_id, session);
        Ok(running)
    }

    fn spawn_monitor(&self, game_id: String, session: Arc<Session>) {
        let checkpoint_manager = self.clone();
        let checkpoint_session = session.clone();
        tokio::spawn(async move {
            loop {
                tokio::select! {
                    _ = tokio::time::sleep(CHECKPOINT_INTERVAL) => {}
                    _ = checkpoint_session.cancel.notified() => return,
                }
                if checkpoint_session.finalized.load(Ordering::Acquire) {
                    return;
                }
                if let Err(error) = checkpoint_manager.persist(&checkpoint_session, true).await {
                    checkpoint_manager.emit(GameSessionEvent::Error {
                        game_id: Some(checkpoint_session.running.game_id.clone()),
                        code: error.code,
                        message: error.message,
                    });
                }
            }
        });

        let monitor_manager = self.clone();
        tokio::spawn(async move {
            let waited = tokio::task::spawn_blocking({
                let session = session.clone();
                move || wait_for_process_tree(&session.process)
            })
            .await
            .map_err(join_error)
            .and_then(|result| result);
            if let Err(error) = waited {
                log::error!("process monitor failed: {error}");
                monitor_manager.emit(GameSessionEvent::Error {
                    game_id: Some(game_id.clone()),
                    code: error.code,
                    message: error.message,
                });
            }
            let reason = if session.stop_requested.load(Ordering::Acquire) {
                "stopped"
            } else {
                "exited"
            };
            monitor_manager.finalize(&game_id, session, reason).await;
        });
    }

    async fn finalize(&self, game_id: &str, session: Arc<Session>, reason: &str) {
        if session.finalized.swap(true, Ordering::AcqRel) {
            return;
        }
        session.cancel.notify_waiters();
        let session_seconds = session.started.elapsed().as_secs();
        let last_played_at = unix_now();
        let result = retry_final_persist(|| self.persist(&session, false)).await;
        self.remove_running(game_id, &session);
        match result {
            Ok(total_playtime_seconds) => self.emit(GameSessionEvent::Stopped {
                game_id: game_id.to_string(),
                session_seconds,
                total_playtime_seconds,
                last_played_at,
                reason: reason.to_string(),
            }),
            Err(error) => {
                self.emit(GameSessionEvent::Error {
                    game_id: Some(game_id.to_string()),
                    code: error.code,
                    message: error.message,
                });
                self.emit(GameSessionEvent::Stopped {
                    game_id: game_id.to_string(),
                    session_seconds,
                    total_playtime_seconds: session.running.total_playtime_seconds
                        + session.committed_seconds.load(Ordering::Acquire),
                    last_played_at,
                    reason: "persist_failed".into(),
                });
            }
        }
    }

    async fn persist(&self, session: &Session, emit_checkpoint: bool) -> AppResult<u64> {
        let _guard = session.persist_lock.lock().await;
        let elapsed = session.started.elapsed().as_secs();
        let committed = session.committed_seconds.load(Ordering::Acquire);
        if elapsed <= committed && emit_checkpoint {
            return Ok(session.running.total_playtime_seconds + committed);
        }
        let delta = elapsed.saturating_sub(committed);
        let game_id = session.running.game_id.clone();
        let last_played_at = unix_now();
        let db = self.db.clone();
        let update_id = game_id.clone();
        let started_at = session.running.started_at;
        let total = tokio::task::spawn_blocking(move || {
            db.update_playtime(&update_id, started_at, delta, last_played_at)
        })
        .await
        .map_err(join_error)??;
        session.committed_seconds.store(elapsed, Ordering::Release);
        if emit_checkpoint {
            self.emit(GameSessionEvent::Checkpoint {
                game_id,
                session_seconds: elapsed,
                total_playtime_seconds: total,
                last_played_at,
            });
        }
        Ok(total)
    }

    fn reserve(&self, game_id: &str) -> AppResult<()> {
        let mut slots = self.slots.lock().expect("session lock poisoned");
        if slots.contains_key(game_id) {
            return Err(AppError::new("already_running", "Game is already running"));
        }
        slots.insert(game_id.to_string(), Slot::Reserved);
        Ok(())
    }

    fn install_running(&self, game_id: &str, session: Arc<Session>) -> bool {
        let mut slots = self.slots.lock().expect("session lock poisoned");
        if matches!(slots.get(game_id), Some(Slot::Reserved)) {
            slots.insert(game_id.to_string(), Slot::Running(session));
            true
        } else {
            false
        }
    }

    fn remove_reservation(&self, game_id: &str) {
        let mut slots = self.slots.lock().expect("session lock poisoned");
        if matches!(slots.get(game_id), Some(Slot::Reserved)) {
            slots.remove(game_id);
        }
    }

    fn remove_running(&self, game_id: &str, session: &Arc<Session>) {
        let mut slots = self.slots.lock().expect("session lock poisoned");
        if matches!(slots.get(game_id), Some(Slot::Running(active)) if Arc::ptr_eq(active, session))
        {
            slots.remove(game_id);
        }
    }

    fn running_session(&self, game_id: &str) -> AppResult<Arc<Session>> {
        match self
            .slots
            .lock()
            .expect("session lock poisoned")
            .get(game_id)
        {
            Some(Slot::Running(session)) => Ok(session.clone()),
            _ => Err(AppError::new("not_running", "Game is not running")),
        }
    }

    fn emit(&self, event: GameSessionEvent) {
        if let Err(error) = self.app.emit("game-session", event) {
            log::debug!("failed to emit game session event: {error}");
        }
    }

    async fn ensure_locale_emulator(&self) -> AppResult<PathBuf> {
        let _guard = self.locale_lock.lock().await;
        LOCALE_EMULATOR.ensure(&self.locale_dir, None).await?;
        Ok(self.locale_dir.join("LEProc.exe"))
    }
}

async fn retry_final_persist<T, F, Fut>(mut persist: F) -> AppResult<T>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = AppResult<T>>,
{
    let mut result = persist().await;
    for delay in FINAL_PERSIST_RETRY_DELAYS {
        if result.is_ok() {
            return result;
        }
        tokio::time::sleep(delay).await;
        result = persist().await;
    }
    result
}

enum Slot {
    Reserved,
    Running(Arc<Session>),
}

struct Session {
    running: RunningGame,
    started: Instant,
    order: u64,
    committed_seconds: AtomicU64,
    finalized: AtomicBool,
    stop_requested: AtomicBool,
    persist_lock: tokio::sync::Mutex<()>,
    cancel: Notify,
    process: ProcessTree,
}

impl Session {
    fn running_now(&self) -> RunningGame {
        RunningGame {
            total_playtime_seconds: self.running.total_playtime_seconds
                + self.started.elapsed().as_secs(),
            ..self.running.clone()
        }
    }
}

fn join_error(error: tokio::task::JoinError) -> AppError {
    log::error!("background task failed: {error}");
    AppError::new("io", "A background operation failed")
}

fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        .min(i64::MAX as u64) as i64
}

#[cfg(test)]
#[path = "session_tests.rs"]
mod tests;
