use crate::{
    db::Database,
    error::{AppError, AppResult},
    installer::PinnedArchive,
    models::{GameDetail, GameSessionEvent, RunningGame},
    screenshot,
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
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::Notify;

mod process;
#[cfg(test)]
use process::quote_windows_argument;
use process::system_idle_time;
#[cfg(windows)]
use process::{
    ProcessTree, adopt_launched_process, start_process_tree, stop_process_tree,
    wait_for_process_tree,
};

const CHECKPOINT_INTERVAL: Duration = Duration::from_secs(60);
const STEAM_LAUNCH_TIMEOUT: Duration = Duration::from_secs(120);
const IDLE_POLL_INTERVAL: Duration = Duration::from_secs(5);
const IDLE_THRESHOLD: Duration = Duration::from_secs(5 * 60);
const SLEEP_GAP: Duration = Duration::from_secs(60);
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
    version: None,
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
        if let Err(error) = wait_for_session(&session).await {
            log::error!("stopped process confirmation failed: {error}");
        }
        self.finalize(game_id, session, "stopped").await;
        Ok(())
    }

    pub fn list(&self) -> Vec<RunningGame> {
        self.running_sessions()
            .iter()
            .map(|session| session.running_now())
            .collect()
    }

    pub fn screenshot_targets(&self) -> Vec<screenshot::Target> {
        self.running_sessions()
            .iter()
            .filter(|session| !session.through_steam)
            .map(|session| screenshot::Target {
                game_id: session.running.game_id.clone(),
                title: session.running.title.clone(),
                pids: session.process.pids(),
            })
            .collect()
    }

    pub fn newest_steam_pids(&self) -> Option<Vec<u32>> {
        self.running_sessions()
            .last()
            .filter(|session| session.through_steam)
            .map(|session| session.process.pids())
    }

    fn running_sessions(&self) -> Vec<Arc<Session>> {
        let mut sessions: Vec<_> = self
            .slots
            .lock()
            .expect("session lock poisoned")
            .values()
            .filter_map(|slot| match slot {
                Slot::Running(session) => Some(session.clone()),
                Slot::Reserved | Slot::Replacing => None,
            })
            .collect();
        sessions.sort_by_key(|session| session.order);
        sessions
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

    pub fn is_newest(&self, game_id: &str) -> bool {
        self.running_sessions()
            .last()
            .is_some_and(|session| session.running.game_id == game_id)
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

    pub(crate) fn reserve_replacements(
        &self,
        games: &[GameDetail],
    ) -> AppResult<ReplacementReservation> {
        ReplacementReservation::new(
            self.slots.clone(),
            games.iter().map(|game| game.id.as_str()),
        )
    }

    pub async fn detach_all(&self) -> AppResult<()> {
        let sessions: Vec<_> = self
            .slots
            .lock()
            .expect("session lock poisoned")
            .values()
            .filter_map(|slot| match slot {
                Slot::Running(session) => Some(session.clone()),
                Slot::Reserved | Slot::Replacing => None,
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
        self.slots
            .lock()
            .expect("session lock poisoned")
            .retain(|_, slot| matches!(slot, Slot::Replacing));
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
        if game.steam_app_id.is_some() {
            crate::steam::ensure_running().await?;
        }
        let steam_launch = steam_launch_id(game.steam_app_id, game.launch_in_japanese);
        let process = match steam_launch {
            Some(app_id) => {
                let arguments = game.launch_arguments.clone();
                tokio::task::spawn_blocking(move || {
                    let folder = crate::steam::install_dir(app_id).unwrap_or(working_dir);
                    adopt_launched_process(
                        &folder,
                        crate::steam::is_app_running(app_id),
                        || crate::steam::launch(app_id, &arguments),
                        STEAM_LAUNCH_TIMEOUT,
                    )
                })
            }
            None => {
                let environment = game
                    .steam_app_id
                    .map(crate::steam::launch_environment)
                    .unwrap_or_default();
                tokio::task::spawn_blocking(move || {
                    start_process_tree(&program, &arguments, &working_dir, &environment)
                })
            }
        }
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
            through_steam: steam_launch.is_some(),
            started: Instant::now(),
            order: self.next_order.fetch_add(1, Ordering::Relaxed),
            committed_seconds: AtomicU64::new(0),
            idle: IdleClock::default(),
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
            let mut last_checkpoint = Instant::now();
            let mut idle_counted_until = checkpoint_session.started;
            let mut last_poll = checkpoint_session.started;
            loop {
                tokio::select! {
                    _ = tokio::time::sleep(IDLE_POLL_INTERVAL) => {}
                    _ = checkpoint_session.cancel.notified() => return,
                }
                if checkpoint_session.finalized.load(Ordering::Acquire) {
                    return;
                }
                let now = Instant::now();
                if checkpoint_manager.idle_detection_enabled() {
                    checkpoint_session.idle.sample(
                        system_idle_time(),
                        now,
                        &mut idle_counted_until,
                    );
                } else {
                    checkpoint_session.idle.clear_pending();
                }
                checkpoint_session
                    .idle
                    .exclude_sleep(last_poll, now, &mut idle_counted_until);
                last_poll = now;
                if last_checkpoint.elapsed() < CHECKPOINT_INTERVAL {
                    continue;
                }
                last_checkpoint = Instant::now();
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
            if let Err(error) = wait_for_session(&session).await {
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
        let session_seconds = session.played_seconds(true);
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
        let elapsed = session.played_seconds(!emit_checkpoint);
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
        session
            .committed_seconds
            .fetch_max(elapsed, Ordering::AcqRel);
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
        match slots.get(game_id) {
            Some(Slot::Replacing) => {
                return Err(AppError::new(
                    "already_running",
                    "This game is being replaced by a library import",
                ));
            }
            Some(_) => return Err(AppError::new("already_running", "Game is already running")),
            None => {}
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

    fn idle_detection_enabled(&self) -> bool {
        self.app
            .try_state::<crate::app::AppState>()
            .is_some_and(|state| {
                state
                    .config
                    .read()
                    .expect("config lock poisoned")
                    .idle_detection
            })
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
    Replacing,
    Running(Arc<Session>),
}

pub(crate) struct ReplacementReservation {
    slots: Arc<Mutex<HashMap<String, Slot>>>,
    ids: Vec<String>,
}

impl ReplacementReservation {
    fn new<'a>(
        slots: Arc<Mutex<HashMap<String, Slot>>>,
        ids: impl Iterator<Item = &'a str>,
    ) -> AppResult<Self> {
        let ids: Vec<_> = ids.map(str::to_owned).collect();
        {
            let mut active = slots.lock().expect("session lock poisoned");
            if ids.iter().any(|id| active.contains_key(id)) {
                return Err(AppError::new(
                    "already_running",
                    "Wait for affected games to finish launching or stop them before replacing package records",
                ));
            }
            active.extend(ids.iter().cloned().map(|id| (id, Slot::Replacing)));
        }
        Ok(Self { slots, ids })
    }
}

impl Drop for ReplacementReservation {
    fn drop(&mut self) {
        let mut slots = self.slots.lock().expect("session lock poisoned");
        for id in &self.ids {
            slots.remove(id);
        }
    }
}

struct Session {
    running: RunningGame,
    through_steam: bool,
    started: Instant,
    order: u64,
    committed_seconds: AtomicU64,
    idle: IdleClock,
    finalized: AtomicBool,
    stop_requested: AtomicBool,
    persist_lock: tokio::sync::Mutex<()>,
    cancel: Notify,
    process: ProcessTree,
}

impl Session {
    fn played_seconds(&self, settled: bool) -> u64 {
        self.idle.played(self.started.elapsed(), settled)
    }

    fn running_now(&self) -> RunningGame {
        RunningGame {
            total_playtime_seconds: self.running.total_playtime_seconds + self.played_seconds(true),
            ..self.running.clone()
        }
    }
}

#[derive(Default)]
struct IdleClock {
    excluded_ms: AtomicU64,
    pending_ms: AtomicU64,
}

impl IdleClock {
    fn sample(&self, idle_for: Duration, now: Instant, counted_until: &mut Instant) {
        if idle_for < IDLE_THRESHOLD {
            self.pending_ms.store(millis(idle_for), Ordering::Release);
            return;
        }
        self.pending_ms.store(0, Ordering::Release);
        let idle_start = now.checked_sub(idle_for).unwrap_or(*counted_until);
        self.exclude(idle_start, now, counted_until);
    }

    fn exclude_sleep(&self, last_poll: Instant, now: Instant, counted_until: &mut Instant) {
        if now.saturating_duration_since(last_poll) >= SLEEP_GAP {
            self.exclude(last_poll, now, counted_until);
        }
    }

    fn exclude(&self, from: Instant, now: Instant, counted_until: &mut Instant) {
        let from = from.max(*counted_until);
        self.excluded_ms.fetch_add(
            millis(now.saturating_duration_since(from)),
            Ordering::AcqRel,
        );
        *counted_until = now;
    }

    fn clear_pending(&self) {
        self.pending_ms.store(0, Ordering::Release);
    }

    fn played(&self, elapsed: Duration, settled: bool) -> u64 {
        let mut excluded = self.excluded_ms.load(Ordering::Acquire);
        if !settled {
            excluded += self.pending_ms.load(Ordering::Acquire);
        }
        elapsed
            .saturating_sub(Duration::from_millis(excluded))
            .as_secs()
    }
}

fn millis(duration: Duration) -> u64 {
    u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
}

fn steam_launch_id(steam_app_id: Option<u32>, launch_in_japanese: bool) -> Option<u32> {
    steam_app_id.filter(|_| !launch_in_japanese)
}

async fn wait_for_session(session: &Arc<Session>) -> AppResult<()> {
    let session = Arc::clone(session);
    crate::run_blocking(move || wait_for_process_tree(&session.process), join_error).await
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
mod tests;
