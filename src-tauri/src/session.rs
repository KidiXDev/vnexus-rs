use crate::{
    db::Database,
    error::{AppError, AppResult},
    models::{GameSessionEvent, RunningGame},
};
use futures_util::StreamExt;
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    fs::File,
    io::Read,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tauri::{AppHandle, Emitter};
use tokio::{io::AsyncWriteExt, sync::Notify};
use uuid::Uuid;

const CHECKPOINT_INTERVAL: Duration = Duration::from_secs(60);
const LOCALE_URL: &str =
    "https://github.com/KidiXDev/Locale-Emulator/releases/download/v1.0.0/Locale-Emulator-CLI.zip";
const LOCALE_ARCHIVE_SHA256: &str =
    "bd67f7f3ee312f53ad2a4634399ce276ab5ba5e348a678afc8f5bda4dd0af0d9";
const MAX_LOCALE_ARCHIVE: u64 = 128 * 1024 * 1024;
const MAX_LOCALE_UNPACKED: u64 = 256 * 1024 * 1024;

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
        stop_process_tree(&session.process).map_err(|error| {
            session.stop_requested.store(false, Ordering::Release);
            log::error!("failed to stop game {game_id}: {error}");
            AppError::new("io", "The game process could not be stopped")
        })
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
            .await;
            if let Err(error) = waited {
                log::error!("process monitor failed: {error}");
                monitor_manager.emit(GameSessionEvent::Error {
                    game_id: Some(game_id),
                    code: "io".into(),
                    message: "Game process monitoring stopped unexpectedly".into(),
                });
                return;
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
        self.remove_running(game_id, &session);
        let session_seconds = session.started.elapsed().as_secs();
        let last_played_at = unix_now();
        match self.persist(&session, false).await {
            Ok(total_playtime_seconds) => self.emit(GameSessionEvent::Stopped {
                game_id: game_id.to_string(),
                session_seconds,
                total_playtime_seconds,
                last_played_at,
                reason: reason.to_string(),
            }),
            Err(error) => self.emit(GameSessionEvent::Error {
                game_id: Some(game_id.to_string()),
                code: error.code,
                message: error.message,
            }),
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
        let total = tokio::task::spawn_blocking(move || {
            db.update_playtime(&update_id, delta, last_played_at)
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
        let executable = self.locale_dir.join("LEProc.exe");
        let validation_dir = self.locale_dir.clone();
        if tokio::task::spawn_blocking(move || locale_install_valid(&validation_dir))
            .await
            .map_err(join_error)??
        {
            return Ok(executable);
        }

        let parent = self
            .locale_dir
            .parent()
            .ok_or_else(|| AppError::new("io", "Locale Emulator folder has no parent directory"))?;
        tokio::fs::create_dir_all(parent).await?;
        let archive = parent.join(format!(".locale-{}.zip.part", Uuid::new_v4()));
        if let Err(error) = download_locale_archive(&archive).await {
            let _ = tokio::fs::remove_file(&archive).await;
            return Err(error);
        }

        let install_dir = self.locale_dir.clone();
        let archive_for_install = archive.clone();
        let result = tokio::task::spawn_blocking(move || {
            install_locale_archive(&archive_for_install, &install_dir)
        })
        .await
        .map_err(join_error)?;
        let _ = tokio::fs::remove_file(archive).await;
        result?;
        Ok(executable)
    }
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

fn validate_game_id(game_id: &str) -> AppResult<()> {
    Uuid::parse_str(game_id)
        .map(|_| ())
        .map_err(|_| AppError::invalid("gameId", "Game ID must be a UUID"))
}

async fn download_locale_archive(path: &Path) -> AppResult<()> {
    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(60))
        .user_agent(concat!("VNexus/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|_| AppError::new("network", "Locale Emulator download could not start"))?;
    let response = client
        .get(LOCALE_URL)
        .send()
        .await
        .map_err(|_| AppError::new("network", "Locale Emulator download failed"))?
        .error_for_status()
        .map_err(|_| AppError::new("network", "Locale Emulator download was rejected"))?;
    if response
        .content_length()
        .is_some_and(|length| length > MAX_LOCALE_ARCHIVE)
    {
        return Err(AppError::new(
            "network",
            "Locale Emulator archive is unexpectedly large",
        ));
    }

    let mut output = tokio::fs::File::create(path).await?;
    let mut stream = response.bytes_stream();
    let mut hasher = Sha256::new();
    let mut size = 0_u64;
    while let Some(chunk) = stream.next().await {
        let chunk = chunk
            .map_err(|_| AppError::new("network", "Locale Emulator download was interrupted"))?;
        size = size.saturating_add(chunk.len() as u64);
        if size > MAX_LOCALE_ARCHIVE {
            return Err(AppError::new(
                "network",
                "Locale Emulator archive is unexpectedly large",
            ));
        }
        hasher.update(&chunk);
        output.write_all(&chunk).await?;
    }
    output.sync_all().await?;
    let actual = hex::encode(hasher.finalize());
    if actual != LOCALE_ARCHIVE_SHA256 {
        return Err(AppError::new(
            "network",
            "Locale Emulator archive failed integrity verification",
        ));
    }
    Ok(())
}

fn install_locale_archive(archive: &Path, destination: &Path) -> AppResult<()> {
    let parent = destination
        .parent()
        .ok_or_else(|| AppError::new("io", "Locale Emulator folder is invalid"))?;
    let staging = parent.join(format!(".locale-{}.staging", Uuid::new_v4()));
    std::fs::create_dir_all(&staging)?;
    let result = extract_locale_archive(archive, &staging).and_then(|_| {
        let executable = staging.join("LEProc.exe");
        if !executable.is_file() {
            return Err(AppError::new(
                "io",
                "Locale Emulator archive does not contain LEProc.exe",
            ));
        }
        let executable_hash = hash_file(&executable)?;
        std::fs::write(staging.join(".leproc.sha256"), executable_hash)?;
        replace_directory(&staging, destination)
    });
    if staging.exists() {
        let _ = std::fs::remove_dir_all(&staging);
    }
    result
}

fn extract_locale_archive(archive: &Path, destination: &Path) -> AppResult<()> {
    let mut zip = zip::ZipArchive::new(File::open(archive)?)
        .map_err(|_| AppError::new("io", "Locale Emulator archive is invalid"))?;
    let mut total = 0_u64;
    for index in 0..zip.len() {
        let mut entry = zip
            .by_index(index)
            .map_err(|_| AppError::new("io", "Locale Emulator archive is invalid"))?;
        let relative = entry.enclosed_name().ok_or_else(|| {
            AppError::new("io", "Locale Emulator archive contains an unsafe path")
        })?;
        if entry
            .unix_mode()
            .is_some_and(|mode| mode & 0o170000 == 0o120000)
        {
            return Err(AppError::new(
                "io",
                "Locale Emulator archive contains a symbolic link",
            ));
        }
        total = total.saturating_add(entry.size());
        if total > MAX_LOCALE_UNPACKED {
            return Err(AppError::new(
                "io",
                "Locale Emulator archive expands beyond its size limit",
            ));
        }
        let target = destination.join(relative);
        if entry.is_dir() {
            std::fs::create_dir_all(&target)?;
            continue;
        }
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut output = File::create(target)?;
        std::io::copy(&mut entry, &mut output)?;
        output.sync_all()?;
    }
    Ok(())
}

fn replace_directory(staging: &Path, destination: &Path) -> AppResult<()> {
    let backup = destination.with_extension(format!("old-{}", Uuid::new_v4()));
    if destination.exists() {
        std::fs::rename(destination, &backup)?;
    }
    if let Err(error) = std::fs::rename(staging, destination) {
        if backup.exists() {
            let _ = std::fs::rename(&backup, destination);
        }
        return Err(error.into());
    }
    if backup.exists() {
        let _ = std::fs::remove_dir_all(backup);
    }
    Ok(())
}

fn locale_install_valid(directory: &Path) -> AppResult<bool> {
    let executable = directory.join("LEProc.exe");
    let marker = directory.join(".leproc.sha256");
    if !executable.is_file() || !marker.is_file() {
        return Ok(false);
    }
    let expected = match std::fs::read_to_string(marker) {
        Ok(expected) => expected,
        Err(error) if error.kind() == std::io::ErrorKind::InvalidData => return Ok(false),
        Err(error) => return Err(error.into()),
    };
    Ok(expected.trim() == hash_file(&executable)?)
}

fn hash_file(path: &Path) -> AppResult<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0_u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hex::encode(hasher.finalize()))
}

#[cfg(windows)]
mod windows_process {
    use super::*;
    use std::os::windows::ffi::OsStrExt;
    use windows::{
        Win32::{
            Foundation::{CloseHandle, HANDLE},
            System::{
                JobObjects::{
                    AssignProcessToJobObject, CreateJobObjectW,
                    JOBOBJECT_BASIC_ACCOUNTING_INFORMATION, JobObjectBasicAccountingInformation,
                    QueryInformationJobObject, TerminateJobObject,
                },
                Threading::{
                    CREATE_SUSPENDED, CreateProcessW, PROCESS_INFORMATION, ResumeThread,
                    STARTUPINFOW, TerminateProcess,
                },
            },
        },
        core::{PCWSTR, PWSTR},
    };

    pub struct ProcessTree {
        pub pid: u32,
        job: OwnedHandle,
    }

    struct OwnedHandle(HANDLE);

    unsafe impl Send for OwnedHandle {}
    unsafe impl Sync for OwnedHandle {}

    impl Drop for OwnedHandle {
        fn drop(&mut self) {
            unsafe {
                let _ = CloseHandle(self.0);
            }
        }
    }

    pub fn start(program: &Path, args: &[String], cwd: &Path) -> AppResult<ProcessTree> {
        let program_wide = wide(program.as_os_str());
        let cwd_wide = wide(cwd.as_os_str());
        let mut command_wide: Vec<u16> = command_line(program, args).encode_utf16().collect();
        command_wide.push(0);
        let startup = STARTUPINFOW {
            cb: size_of::<STARTUPINFOW>() as u32,
            ..Default::default()
        };
        let mut info = PROCESS_INFORMATION::default();

        let job =
            OwnedHandle(unsafe { CreateJobObjectW(None, PCWSTR::null()) }.map_err(win_error)?);
        unsafe {
            CreateProcessW(
                PCWSTR(program_wide.as_ptr()),
                Some(PWSTR(command_wide.as_mut_ptr())),
                None,
                None,
                false,
                CREATE_SUSPENDED,
                None,
                PCWSTR(cwd_wide.as_ptr()),
                &startup,
                &mut info,
            )
        }
        .map_err(win_error)?;

        let process = OwnedHandle(info.hProcess);
        let thread = OwnedHandle(info.hThread);
        if let Err(error) = unsafe { AssignProcessToJobObject(job.0, process.0) } {
            unsafe {
                let _ = TerminateProcess(process.0, 1);
            }
            return Err(win_error(error));
        }
        if unsafe { ResumeThread(thread.0) } == u32::MAX {
            unsafe {
                let _ = TerminateJobObject(job.0, 1);
            }
            return Err(AppError::new("io", "The game process could not be resumed"));
        }

        Ok(ProcessTree {
            pid: info.dwProcessId,
            job,
        })
    }

    pub fn wait(tree: &ProcessTree) {
        let mut logged_error = false;
        loop {
            let mut accounting = JOBOBJECT_BASIC_ACCOUNTING_INFORMATION::default();
            let result = unsafe {
                QueryInformationJobObject(
                    Some(tree.job.0),
                    JobObjectBasicAccountingInformation,
                    (&mut accounting as *mut JOBOBJECT_BASIC_ACCOUNTING_INFORMATION).cast(),
                    size_of::<JOBOBJECT_BASIC_ACCOUNTING_INFORMATION>() as u32,
                    None,
                )
            };
            match result {
                Ok(()) if accounting.ActiveProcesses == 0 => return,
                Ok(()) => logged_error = false,
                Err(error) if !logged_error => {
                    log::error!("querying game process tree failed: {error}");
                    logged_error = true;
                }
                Err(_) => {}
            }
            std::thread::sleep(Duration::from_millis(250));
        }
    }

    pub fn stop(tree: &ProcessTree) -> Result<(), windows::core::Error> {
        unsafe { TerminateJobObject(tree.job.0, 1) }
    }

    fn wide(value: &std::ffi::OsStr) -> Vec<u16> {
        value.encode_wide().chain(Some(0)).collect()
    }

    fn win_error(error: windows::core::Error) -> AppError {
        log::error!("Windows process error: {error}");
        AppError::new("io", "The game process could not be started")
    }
}

#[cfg(windows)]
use windows_process::ProcessTree;

#[cfg(windows)]
fn start_process_tree(program: &Path, args: &[String], cwd: &Path) -> AppResult<ProcessTree> {
    windows_process::start(program, args, cwd)
}

#[cfg(windows)]
fn wait_for_process_tree(process: &ProcessTree) {
    windows_process::wait(process);
}

#[cfg(windows)]
fn stop_process_tree(process: &ProcessTree) -> Result<(), windows::core::Error> {
    windows_process::stop(process)
}

fn command_line(program: &Path, args: &[String]) -> String {
    let mut command = quote_windows_argument(&program.to_string_lossy());
    for argument in args {
        command.push(' ');
        command.push_str(&quote_windows_argument(argument));
    }
    command
}

fn quote_windows_argument(value: &str) -> String {
    if !value.is_empty() && !value.chars().any(|ch| ch.is_whitespace() || ch == '"') {
        return value.to_string();
    }
    let mut quoted = String::from("\"");
    let mut backslashes = 0;
    for character in value.chars() {
        if character == '\\' {
            backslashes += 1;
        } else {
            if character == '"' {
                quoted.push_str(&"\\".repeat(backslashes * 2 + 1));
            } else {
                quoted.push_str(&"\\".repeat(backslashes));
            }
            quoted.push(character);
            backslashes = 0;
        }
    }
    quoted.push_str(&"\\".repeat(backslashes * 2));
    quoted.push('"');
    quoted
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_windows_arguments_without_losing_backslashes() {
        assert_eq!(quote_windows_argument("plain"), "plain");
        assert_eq!(quote_windows_argument(""), "\"\"");
        assert_eq!(quote_windows_argument("two words"), "\"two words\"");
        assert_eq!(quote_windows_argument(r#"a\"b"#), r#""a\\\"b""#);
        assert_eq!(
            quote_windows_argument(r#"C:\path with space\"#),
            r#""C:\path with space\\""#
        );
    }

    #[test]
    fn game_ids_must_be_uuids() {
        assert!(validate_game_id("550e8400-e29b-41d4-a716-446655440000").is_ok());
        assert!(validate_game_id("../../game").is_err());
    }
}
