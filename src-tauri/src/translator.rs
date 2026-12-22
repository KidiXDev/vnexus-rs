use self::{
    components::ComponentStatus,
    models::{
        HookThread, ProviderConfig, ProviderKind, ReplaceRule, TranslatorAction, TranslatorLine,
        TranslatorStatus,
    },
    secrets::SecretStore,
};
use serde_json::Value;
use std::{
    collections::VecDeque,
    path::PathBuf,
    sync::{
        Arc, Mutex, RwLock,
        atomic::{AtomicU64, Ordering},
        mpsc::{Sender, channel},
    },
    thread::JoinHandle,
};
use tauri::{AppHandle, Emitter};

const HISTORY_LIMIT: usize = 500;

pub(crate) mod components;
pub(crate) mod hotkeys;
pub(crate) mod models;
pub(crate) mod overlay;
pub(crate) mod providers;
pub(crate) mod secrets;
mod text_processing;
mod texthook;
pub(crate) mod tool_windows;
mod worker;

enum WorkerMsg {
    Hook(texthook::HookEvent),
    Control(Control),
}

enum Control {
    Start {
        game_id: String,
        title: String,
        manual: bool,
        process_name: Option<String>,
    },
    Stop(String),
    ConfigChanged,
    ComponentsInstalled,
    SelectThreads(Vec<String>),
    InsertHookCode(String),
    Attach(u32),
    Retranslate,
    ResetContext,
    SetPaused(bool),
    RecordResult {
        generation: u64,
        line_id: u64,
        provider_id: String,
        text: String,
    },
    RecordContext {
        generation: u64,
        provider_id: String,
        query: String,
        sentence: String,
        reply: String,
    },
    Shutdown,
}

#[derive(Default)]
struct Runtime {
    status: TranslatorStatus,
    threads: Vec<HookThread>,
    history: VecDeque<TranslatorLine>,
    game_hwnd: Option<isize>,
}

struct Inner {
    app: AppHandle,
    control: Sender<WorkerMsg>,
    runtime: Arc<RwLock<Runtime>>,
    worker: Mutex<Option<JoinHandle<()>>>,
    dir: PathBuf,
    secrets: SecretStore,
}

#[derive(Clone)]
pub struct TranslatorService {
    inner: Arc<Inner>,
}

impl TranslatorService {
    pub fn new(app: AppHandle, dir: PathBuf, http: reqwest::Client, secrets: SecretStore) -> Self {
        let (control, control_rx) = channel();
        let runtime = Arc::new(RwLock::new(Runtime::default()));
        let deps = worker::WorkerDeps {
            app: app.clone(),
            control: control.clone(),
            control_rx,
            runtime: runtime.clone(),
            dir: dir.clone(),
            http,
            secrets: secrets.clone(),
        };
        let handle = std::thread::Builder::new()
            .name("vnexus-translator".into())
            .spawn(move || worker::run(deps))
            .ok();
        Self {
            inner: Arc::new(Inner {
                app,
                control,
                runtime,
                worker: Mutex::new(handle),
                dir,
                secrets,
            }),
        }
    }

    fn send(&self, control: Control) {
        let _ = self.inner.control.send(WorkerMsg::Control(control));
    }

    pub fn dir(&self) -> &std::path::Path {
        &self.inner.dir
    }

    pub fn secrets(&self) -> &SecretStore {
        &self.inner.secrets
    }

    pub fn status(&self) -> TranslatorStatus {
        self.read().status.clone()
    }

    pub fn threads(&self) -> Vec<HookThread> {
        self.read().threads.clone()
    }

    pub fn history(&self) -> Vec<TranslatorLine> {
        self.read().history.iter().rev().cloned().collect()
    }

    pub fn game_hwnd(&self) -> Option<isize> {
        self.read().game_hwnd
    }

    fn read(&self) -> std::sync::RwLockReadGuard<'_, Runtime> {
        self.inner
            .runtime
            .read()
            .expect("translator runtime poisoned")
    }

    pub fn on_session_started(&self, game_id: String, title: String) {
        self.send(Control::Start {
            game_id,
            title,
            manual: false,
            process_name: None,
        });
    }

    pub fn start_manual(&self, game_id: String, title: String, process_name: Option<String>) {
        self.send(Control::Start {
            game_id,
            title,
            manual: true,
            process_name,
        });
    }

    pub fn on_session_stopped(&self, game_id: String) {
        self.send(Control::Stop(game_id));
    }

    pub fn components_installed(&self) {
        {
            let mut runtime = self
                .inner
                .runtime
                .write()
                .expect("translator runtime poisoned");
            runtime.status.installed = true;
            runtime.status.components = Some(ComponentStatus::current());
        }
        self.send(Control::ComponentsInstalled);
    }

    pub fn config_changed(&self) {
        self.send(Control::ConfigChanged);
    }

    pub fn select_threads(&self, keys: Vec<String>) {
        self.send(Control::SelectThreads(keys));
    }

    pub fn insert_hook_code(&self, hook_code: String) {
        self.send(Control::InsertHookCode(hook_code));
    }

    pub fn attach(&self, pid: u32) {
        self.send(Control::Attach(pid));
    }

    pub fn action(&self, action: TranslatorAction) {
        match action {
            TranslatorAction::Retranslate => self.send(Control::Retranslate),
            TranslatorAction::ResetContext => self.send(Control::ResetContext),
            TranslatorAction::ToggleOverlay => {
                overlay::toggle(&self.inner.app, self.game_hwnd().is_some());
            }
            TranslatorAction::TogglePause => {
                let paused = self.read().status.paused;
                self.send(Control::SetPaused(!paused));
            }
            other => {
                let _ = self.inner.app.emit("translator-action", other);
            }
        }
    }

    pub fn shutdown(&self) {
        self.send(Control::Shutdown);
        if let Some(handle) = self
            .inner
            .worker
            .lock()
            .expect("translator worker lock")
            .take()
        {
            let _ = handle.join();
        }
    }
}

// Provider dispatch, spawned by the worker onto the async runtime.
struct LineDispatch {
    line_id: u64,
    google_source: String,
    placeholders: Vec<(String, String)>,
    fix_rules: Vec<ReplaceRule>,
    source: String,
    target: String,
}

struct ProviderJob {
    provider: ProviderConfig,
    key: Option<String>,
    messages: Vec<Value>,
    query: String,
    sentence: String,
}

static PROVIDER_GENERATION: AtomicU64 = AtomicU64::new(0);

fn cancel_provider_tasks(tasks: &mut Vec<tauri::async_runtime::JoinHandle<()>>) {
    PROVIDER_GENERATION.fetch_add(1, Ordering::SeqCst);
    for task in tasks.drain(..) {
        task.abort();
    }
}

fn current_generation() -> u64 {
    PROVIDER_GENERATION.load(Ordering::SeqCst)
}

#[test]
fn superseding_translation_aborts_pending_provider_tasks() {
    tauri::async_runtime::block_on(async {
        let (started, running) = tokio::sync::oneshot::channel();
        let (finish, stopped) = tokio::sync::oneshot::channel::<()>();
        let mut tasks = vec![tauri::async_runtime::spawn(async move {
            let _finish = finish;
            started.send(()).unwrap();
            std::future::pending::<()>().await;
        })];
        running.await.unwrap();
        let generation = current_generation();
        cancel_provider_tasks(&mut tasks);
        assert_ne!(generation, current_generation());
        assert!(tasks.is_empty());
        assert!(
            tokio::time::timeout(std::time::Duration::from_secs(2), stopped)
                .await
                .unwrap()
                .is_err()
        );
    });
}

fn spawn_provider(
    app: AppHandle,
    http: reqwest::Client,
    control: Sender<WorkerMsg>,
    dispatch: Arc<LineDispatch>,
    job: ProviderJob,
    generation: u64,
) -> tauri::async_runtime::JoinHandle<()> {
    tauri::async_runtime::spawn(async move {
        if generation != current_generation() {
            return;
        }
        let line_id = dispatch.line_id;
        let ProviderJob {
            provider,
            key,
            messages,
            query,
            sentence,
        } = job;
        let result = match provider.kind {
            ProviderKind::Google => {
                providers::google(
                    &http,
                    &dispatch.google_source,
                    &dispatch.source,
                    &dispatch.target,
                )
                .await
            }
            ProviderKind::OpenAi => {
                let partial_app = app.clone();
                let partial_provider = provider.id.clone();
                let partial_dispatch = dispatch.clone();
                providers::openai(&http, &provider.openai, key.as_deref(), messages, |text| {
                    if generation == current_generation() {
                        emit_result(
                            &partial_app,
                            line_id,
                            &partial_provider,
                            &finalize(text, &partial_dispatch),
                            false,
                            None,
                        );
                    }
                })
                .await
            }
        };
        if generation != current_generation() {
            return;
        }
        match result {
            Ok(text) => {
                let finished = finalize(&text, &dispatch);
                emit_result(&app, line_id, &provider.id, &finished, true, None);
                let _ = control.send(WorkerMsg::Control(Control::RecordResult {
                    generation,
                    line_id,
                    provider_id: provider.id.clone(),
                    text: finished.clone(),
                }));
                if provider.kind == ProviderKind::OpenAi {
                    let _ = control.send(WorkerMsg::Control(Control::RecordContext {
                        generation,
                        provider_id: provider.id,
                        query,
                        sentence,
                        reply: finished,
                    }));
                }
            }
            Err(error) => emit_result(&app, line_id, &provider.id, "", true, Some(error.message)),
        }
    })
}

fn finalize(text: &str, dispatch: &LineDispatch) -> String {
    let restored = text_processing::noun_restore(text, &dispatch.placeholders);
    text_processing::apply_rules(&dispatch.fix_rules, &restored)
}

fn emit_result(
    app: &AppHandle,
    line_id: u64,
    provider_id: &str,
    text: &str,
    done: bool,
    error: Option<String>,
) {
    let _ = app.emit(
        "translator-result",
        crate::translator::models::ProviderResult {
            line_id,
            provider_id: provider_id.to_string(),
            text: text.to_string(),
            done,
            error,
        },
    );
}
