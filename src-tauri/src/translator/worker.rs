use super::{
    Control, HISTORY_LIMIT, LineDispatch, ProviderJob, Runtime, WorkerMsg, cancel_provider_tasks,
    components::{self, ComponentStatus},
    current_generation, magpie,
    models::{
        GameTranslatorSettings, HookThread, MagpieConfig, NounEntry, OverlayConfig,
        ProcessorConfig, ProviderConfig, ReplaceRule, SavedThread, TranslatorLine,
        TranslatorStatus,
    },
    overlay,
    providers::ContextTurn,
    secrets::SecretStore,
    spawn_provider, text_processing,
    texthook::{self, HookEvent, ThreadParam, thread_key},
    tool_windows,
};
use crate::{app::AppState, error::AppResult, game_window};
use std::{
    collections::{HashMap, VecDeque},
    path::PathBuf,
    sync::{
        Arc, RwLock,
        mpsc::{Receiver, RecvTimeoutError, Sender, channel},
    },
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter, Manager};

const MERGE_WINDOW: Duration = Duration::from_millis(100);
const ATTACH_INTERVAL: Duration = Duration::from_millis(500);
const WINDOW_STABLE: Duration = Duration::from_millis(500);
const PREVIEW_CHARS: usize = 100;
const THREADS_PUBLISH_INTERVAL: Duration = Duration::from_millis(250);
const IDLE_TIMEOUT: Duration = Duration::from_secs(3600);
const CONTEXT_CAP: usize = 24;

mod pipeline;

pub(super) struct WorkerDeps {
    pub(super) app: AppHandle,
    pub(super) control: Sender<WorkerMsg>,
    pub(super) control_rx: Receiver<WorkerMsg>,
    pub(super) runtime: Arc<RwLock<Runtime>>,
    pub(super) dir: PathBuf,
    pub(super) http: reqwest::Client,
    pub(super) secrets: SecretStore,
}

struct ThreadEntry {
    key: String,
    param: ThreadParam,
    hook_code: String,
    name: String,
    text: String,
}

struct Active {
    game_id: String,
    title: String,
    source: String,
    target: String,
    providers: Vec<ProviderConfig>,
    processors: Vec<ProcessorConfig>,
    string_rules: Vec<ReplaceRule>,
    pre_rules: Vec<ReplaceRule>,
    nouns: Vec<NounEntry>,
    fix_rules: Vec<ReplaceRule>,
    skip_punctuation_only: bool,
    min_length: usize,
    max_length: usize,
    flush_delay_ms: u32,
    codepage: u32,
    max_buffer: u32,
    overlay: OverlayConfig,
    magpie: MagpieConfig,
    process_name: Option<String>,
    saved_keys: Vec<String>,
    hook_codes: Vec<String>,
    attached: Vec<u32>,
    injected: bool,
    window_since: Option<Instant>,
    registry: Vec<ThreadEntry>,
    selected: Vec<String>,
    pending: HashMap<String, String>,
    pending_deadline: Option<Instant>,
    last_original: Option<String>,
    contexts: HashMap<String, VecDeque<ContextTurn>>,
    current: Option<String>,
    next_line: u64,
    paused: bool,
}

struct Worker {
    deps: WorkerDeps,
    hook_tx: Sender<HookEvent>,
    active: Option<Active>,
    provider_tasks: Vec<tauri::async_runtime::JoinHandle<()>>,
    components: ComponentStatus,
    last_attach: Instant,
    threads_dirty: bool,
    last_threads_publish: Instant,
}

pub(super) fn run(deps: WorkerDeps) {
    let (hook_tx, hook_rx) = channel::<HookEvent>();
    let forward = deps.control.clone();
    std::thread::Builder::new()
        .name("vnexus-hook-forward".into())
        .spawn(move || {
            while let Ok(event) = hook_rx.recv() {
                if forward.send(WorkerMsg::Hook(event)).is_err() {
                    break;
                }
            }
        })
        .ok();
    let components = components::detect(&deps.dir);
    let mut worker = Worker {
        deps,
        hook_tx,
        active: None,
        provider_tasks: Vec::new(),
        components,
        last_attach: Instant::now(),
        threads_dirty: false,
        last_threads_publish: Instant::now(),
    };
    worker.publish_default_status();
    worker.event_loop();
    cancel_provider_tasks(&mut worker.provider_tasks);
}

impl Worker {
    fn event_loop(&mut self) {
        loop {
            let timeout = self.next_timeout();
            match self.recv(timeout) {
                Ok(WorkerMsg::Hook(event)) => self.on_hook(event),
                Ok(WorkerMsg::Control(control)) => {
                    if self.on_control(control) {
                        break;
                    }
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
            self.run_due();
        }
    }

    fn recv(&self, timeout: Duration) -> Result<WorkerMsg, RecvTimeoutError> {
        self.deps.control_rx.recv_timeout(timeout)
    }

    fn next_timeout(&self) -> Duration {
        let Some(active) = self.active.as_ref() else {
            return IDLE_TIMEOUT;
        };
        let now = Instant::now();
        let deadlines = [
            active.pending_deadline,
            (!active.injected).then(|| self.last_attach + ATTACH_INTERVAL),
            self.threads_dirty
                .then(|| self.last_threads_publish + THREADS_PUBLISH_INTERVAL),
        ];
        deadlines
            .into_iter()
            .flatten()
            .min()
            .map_or(IDLE_TIMEOUT, |deadline| {
                deadline.saturating_duration_since(now)
            })
    }

    fn run_due(&mut self) {
        let now = Instant::now();
        if self
            .active
            .as_ref()
            .and_then(|active| active.pending_deadline)
            .is_some_and(|deadline| now >= deadline)
        {
            self.flush_merge();
        }
        if self.threads_dirty && now >= self.last_threads_publish + THREADS_PUBLISH_INTERVAL {
            self.publish_threads();
        }
        if now >= self.last_attach + ATTACH_INTERVAL {
            self.last_attach = now;
            self.attach_tick();
        }
    }

    // Session lifecycle
    fn on_control(&mut self, control: Control) -> bool {
        match control {
            Control::Start {
                game_id,
                title,
                manual,
                process_name,
            } => self.start(game_id, title, manual, process_name),
            Control::Stop => self.stop(),
            Control::ConfigChanged => self.reload_config(),
            Control::ComponentsInstalled => {
                self.components = ComponentStatus::current();
                self.publish_status();
            }
            Control::SelectThreads(keys) => self.select_threads(keys),
            Control::InsertHookCode(code) => self.insert_hook_code(code),
            Control::Attach(pid) => self.manual_attach(pid),
            Control::Retranslate => self.retranslate(),
            Control::ResetContext => {
                if let Some(active) = self.active.as_mut() {
                    active.contexts.clear();
                }
            }
            Control::SetPaused(paused) => self.set_paused(paused),
            Control::RecordResult {
                generation,
                line_id,
                provider_id,
                text,
            } => {
                if generation == current_generation() {
                    self.record_result(line_id, &provider_id, text);
                }
            }
            Control::RecordContext {
                generation,
                provider_id,
                query,
                sentence,
                reply,
            } => {
                if generation == current_generation() {
                    self.record_context(provider_id, query, sentence, reply);
                }
            }
            Control::Shutdown => {
                self.stop();
                magpie::stop(&self.deps.app, &self.deps.dir);
                return true;
            }
        }
        false
    }

    fn start(
        &mut self,
        game_id: String,
        title: String,
        manual: bool,
        process_name: Option<String>,
    ) {
        cancel_provider_tasks(&mut self.provider_tasks);
        let settings = self
            .with_state(|state| state.library.game_translator(&game_id))
            .unwrap_or_default();
        if !settings.enabled && !manual {
            self.active = None;
            self.publish_default_status();
            return;
        }
        let global = self.with_state(|state| {
            state
                .config
                .read()
                .expect("config poisoned")
                .translator
                .clone()
        });
        let mut active = pipeline::merge(global, &settings, game_id, title);
        if active.process_name.is_none() {
            active.process_name = process_name;
        }
        active.saved_keys = settings
            .hook
            .threads
            .iter()
            .map(pipeline::saved_key)
            .collect();
        self.active = Some(active);
        {
            let mut runtime = self.runtime();
            runtime.threads.clear();
            runtime.history.clear();
            runtime.game_hwnd = None;
        }
        let message = (!self.components.installed())
            .then(|| "Install the translation components from the Translator page.".to_string());
        self.set_status(|status| status.message = message.clone());
    }

    fn stop(&mut self) {
        cancel_provider_tasks(&mut self.provider_tasks);
        if let Some(active) = self.active.take() {
            for pid in &active.attached {
                texthook::detach(*pid);
            }
        }
        overlay::close(&self.deps.app);
        tool_windows::close_panels(&self.deps.app);
        {
            let mut runtime = self.runtime();
            runtime.game_hwnd = None;
            runtime.threads.clear();
        }
        self.publish_default_status();
    }

    fn reload_config(&mut self) {
        let Some(active) = self.active.as_ref() else {
            self.publish_default_status();
            return;
        };
        let game_id = active.game_id.clone();
        let title = active.title.clone();
        let settings = self
            .with_state(|state| state.library.game_translator(&game_id))
            .unwrap_or_default();
        let global = self.with_state(|state| {
            state
                .config
                .read()
                .expect("config poisoned")
                .translator
                .clone()
        });
        let mut refreshed = pipeline::merge(global, &settings, game_id, title);
        if let Some(active) = self.active.take() {
            refreshed.attached = active.attached;
            refreshed.injected = active.injected;
            refreshed.window_since = active.window_since;
            refreshed.registry = active.registry;
            refreshed.selected = active.selected;
            refreshed.contexts = active.contexts;
            refreshed.current = active.current;
            refreshed.next_line = active.next_line;
            refreshed.paused = active.paused;
            refreshed.saved_keys = active.saved_keys;
        }
        self.active = Some(refreshed);
        if let Some(active) = self.active.as_ref()
            && active.injected
        {
            texthook::apply_settings(&pipeline::hook_config(active));
        }
    }

    // Attach / injection
    fn attach_tick(&mut self) {
        let Some(active) = self.active.as_mut() else {
            return;
        };
        if active.injected {
            return;
        }
        if !self.components.installed() {
            return;
        }
        let pids = pipeline::candidate_pids(&self.deps.app, active);
        if pids.is_empty() {
            active.window_since = None;
            return;
        }
        let Some(hwnd) = game_window::main_window_for(&pids) else {
            active.window_since = None;
            return;
        };
        let since = *active.window_since.get_or_insert_with(Instant::now);
        if since.elapsed() < WINDOW_STABLE {
            return;
        }
        self.attach_pids(pids, hwnd);
    }

    fn attach_pids(&mut self, pids: Vec<u32>, hwnd: isize) {
        if let Err(error) = self.ensure_host_started() {
            self.set_status(|status| status.message = Some(error.message.clone()));
            return;
        }
        let Some(active) = self.active.as_mut() else {
            return;
        };
        texthook::apply_settings(&pipeline::hook_config(active));
        let dir = self.deps.dir.clone();
        for pid in &pids {
            pipeline::attach_single(&dir, *pid);
        }
        active.injected = true;
        active.attached = pids;
        let overlay_config = active.overlay.clone();
        let magpie_config = active.magpie.clone();
        self.runtime().game_hwnd = Some(hwnd);
        overlay::show(&self.deps.app, &overlay_config);
        if magpie_config.auto_scale {
            let app = self.deps.app.clone();
            let dir = self.deps.dir.clone();
            std::thread::spawn(move || {
                if let Err(error) = magpie::start(&app, &dir, hwnd, &magpie_config) {
                    log::warn!("Magpie could not start: {}", error.message);
                }
            });
        }
        self.publish_status();
    }

    fn manual_attach(&mut self, pid: u32) {
        if !self.components.installed() || self.ensure_host_started().is_err() {
            return;
        }
        let name = game_window::image_name(pid);
        let hwnd = game_window::main_window_for(&[pid]);
        let Some(active) = self.active.as_mut() else {
            return;
        };
        for previous in std::mem::take(&mut active.attached) {
            texthook::detach(previous);
        }
        texthook::apply_settings(&pipeline::hook_config(active));
        pipeline::attach_single(&self.deps.dir, pid);
        active.attached = vec![pid];
        active.injected = true;
        active.process_name = name;
        self.persist_settings();
        if let Some(hwnd) = hwnd {
            self.runtime().game_hwnd = Some(hwnd);
            let overlay_config = self.active.as_ref().unwrap().overlay.clone();
            overlay::show(&self.deps.app, &overlay_config);
        }
        self.publish_status();
    }

    fn ensure_host_started(&mut self) -> AppResult<()> {
        if texthook::started() {
            return Ok(());
        }
        texthook::start(&self.deps.dir, self.hook_tx.clone())
    }

    // Hook events
    fn on_hook(&mut self, event: HookEvent) {
        match event {
            HookEvent::Connect(pid) => self.on_connect(pid),
            HookEvent::Disconnect(pid) => self.on_disconnect(pid),
            HookEvent::ThreadCreate {
                param,
                hook_code,
                name,
            } => self.on_thread_create(param, hook_code, name),
            HookEvent::ThreadRemove { param } => self.on_thread_remove(param),
            HookEvent::Output { param, text } => self.on_output(param, text),
            HookEvent::HostInfo { kind, message } => {
                if matches!(kind, 1 | 2) && !message.is_empty() {
                    log::info!("LunaHook: {message}");
                }
            }
        }
    }

    fn on_connect(&mut self, pid: u32) {
        let Some(active) = self.active.as_mut() else {
            return;
        };
        if !active.attached.contains(&pid) {
            active.attached.push(pid);
        }
        for code in &active.hook_codes {
            texthook::insert_hook_code(pid, code);
        }
        self.publish_status();
    }

    fn on_disconnect(&mut self, pid: u32) {
        let Some(active) = self.active.as_mut() else {
            return;
        };
        active.attached.retain(|&attached| attached != pid);
        let game_id = active.game_id.clone();
        let orphaned = active.injected
            && active.attached.is_empty()
            && !self.with_state(|state| state.sessions.is_running(&game_id));
        if orphaned {
            self.stop();
        } else {
            self.publish_status();
        }
    }

    fn on_thread_create(&mut self, param: ThreadParam, hook_code: String, name: String) {
        let Some(active) = self.active.as_mut() else {
            return;
        };
        let key = thread_key(&hook_code, &param);
        if !active.registry.iter().any(|entry| entry.key == key) {
            active.registry.push(ThreadEntry {
                key: key.clone(),
                param,
                hook_code,
                name,
                text: String::new(),
            });
        }
        if active.saved_keys.contains(&key) && !active.selected.contains(&key) {
            active.selected.push(key);
            texthook::sync_thread(param, true);
        }
        self.publish_threads();
    }

    fn on_thread_remove(&mut self, param: ThreadParam) {
        if let Some(active) = self.active.as_mut() {
            active.registry.retain(|entry| entry.param != param);
        }
        self.publish_threads();
    }

    fn on_output(&mut self, param: ThreadParam, text: String) {
        let Some(active) = self.active.as_mut() else {
            return;
        };
        let Some(index) = active
            .registry
            .iter()
            .position(|entry| entry.param == param)
        else {
            return;
        };
        active.registry[index].text = pipeline::preview(&text);
        let key = active.registry[index].key.clone();
        self.threads_dirty = true;
        if active.paused || !active.selected.contains(&key) {
            return;
        }
        let context = text_processing::Context {
            source_lang: &active.source,
            string_rules: &active.string_rules,
        };
        let processed = text_processing::run(&active.processors, &text, &context);
        if processed.trim().is_empty() {
            return;
        }
        active.pending.insert(key, processed);
        active.pending_deadline = Some(Instant::now() + MERGE_WINDOW);
    }

    fn flush_merge(&mut self) {
        let Some(active) = self.active.as_mut() else {
            return;
        };
        active.pending_deadline = None;
        let mut parts = Vec::new();
        for key in &active.selected {
            if let Some(text) = active.pending.get(key) {
                parts.push(text.clone());
            }
        }
        active.pending.clear();
        if parts.is_empty() {
            return;
        }
        let merged = parts.join("\n");
        if active.last_original.as_deref() == Some(merged.as_str()) {
            return;
        }
        active.last_original = Some(merged.clone());
        self.dispatch_line(merged);
    }

    // Thread selection
    fn select_threads(&mut self, keys: Vec<String>) {
        let Some(active) = self.active.as_mut() else {
            return;
        };
        active.selected = keys;
        for entry in &active.registry {
            texthook::sync_thread(entry.param, active.selected.contains(&entry.key));
        }
        active.saved_keys = active.selected.clone();
        self.persist_settings();
        self.publish_threads();
        self.publish_status();
    }

    fn insert_hook_code(&mut self, code: String) {
        let Some(active) = self.active.as_mut() else {
            return;
        };
        if !active.hook_codes.contains(&code) {
            active.hook_codes.push(code.clone());
        }
        for pid in &active.attached {
            texthook::insert_hook_code(*pid, &code);
        }
        self.persist_settings();
    }

    fn set_paused(&mut self, paused: bool) {
        if let Some(active) = self.active.as_mut() {
            active.paused = paused;
        }
        self.publish_status();
    }

    // Persistence and status
    fn persist_settings(&self) {
        let Some(active) = self.active.as_ref() else {
            return;
        };
        let game_id = active.game_id.clone();
        let threads: Vec<SavedThread> = active
            .selected
            .iter()
            .filter_map(|key| active.registry.iter().find(|entry| &entry.key == key))
            .map(|entry| SavedThread {
                hook_code: entry.hook_code.clone(),
                name: entry.name.clone(),
                ctx: (entry.param.ctx & 0xFFFF) as u32,
                ctx2: (entry.param.ctx2 & 0xFFFF) as u32,
            })
            .collect();
        let process_name = active.process_name.clone();
        let hook_codes = active.hook_codes.clone();
        let saved: AppResult<GameTranslatorSettings> = self.with_state(|state| {
            let mut settings = state.library.game_translator(&game_id)?;
            settings.hook.threads = threads.clone();
            settings.hook.process_name = process_name.clone();
            settings.hook.hook_codes = hook_codes.clone();
            state.library.set_game_translator(&game_id, &settings)?;
            Ok(settings)
        });
        if let Ok(settings) = saved {
            crate::commands::translator::emit_game_translator(
                &self.deps.app,
                None,
                &game_id,
                &settings,
            );
        }
    }

    fn publish_threads(&mut self) {
        self.threads_dirty = false;
        self.last_threads_publish = Instant::now();
        let Some(active) = self.active.as_ref() else {
            return;
        };
        let threads: Vec<HookThread> = active
            .registry
            .iter()
            .map(|entry| HookThread {
                key: entry.key.clone(),
                pid: entry.param.process_id,
                name: entry.name.clone(),
                hook_code: entry.hook_code.clone(),
                text: entry.text.clone(),
                selected: active.selected.contains(&entry.key),
            })
            .collect();
        self.runtime().threads = threads.clone();
        let _ = self.deps.app.emit("translator-threads", threads);
    }

    fn publish_default_status(&self) {
        self.runtime().status = TranslatorStatus {
            installed: self.components.installed(),
            components: Some(self.components.clone()),
            ..TranslatorStatus::default()
        };
        self.emit_status();
    }

    fn set_status(&self, apply: impl FnOnce(&mut TranslatorStatus)) {
        {
            let mut runtime = self.runtime();
            runtime.status = self.build_status();
            apply(&mut runtime.status);
        }
        self.emit_status();
    }

    fn publish_status(&self) {
        self.runtime().status = self.build_status();
        self.emit_status();
    }

    fn build_status(&self) -> TranslatorStatus {
        let installed = self.components.installed();
        let components = Some(self.components.clone());
        match self.active.as_ref() {
            Some(active) => TranslatorStatus {
                installed,
                components,
                game_id: Some(active.game_id.clone()),
                game_title: Some(active.title.clone()),
                attached: active.attached.clone(),
                has_selection: !active.selected.is_empty(),
                paused: active.paused,
                message: None,
                hotkey_errors: Vec::new(),
            },
            None => TranslatorStatus {
                installed,
                components,
                ..TranslatorStatus::default()
            },
        }
    }

    fn emit_status(&self) {
        let status = self.runtime().status.clone();
        let _ = self.deps.app.emit("translator-status", status);
    }

    fn push_history(&self, line: TranslatorLine) {
        let mut runtime = self.runtime();
        runtime.history.push_back(line);
        while runtime.history.len() > HISTORY_LIMIT {
            runtime.history.pop_front();
        }
    }

    fn runtime(&self) -> std::sync::RwLockWriteGuard<'_, Runtime> {
        self.deps
            .runtime
            .write()
            .expect("translator runtime poisoned")
    }

    fn with_state<T>(&self, read: impl FnOnce(&AppState) -> T) -> T {
        let state = self.deps.app.state::<AppState>();
        read(&state)
    }
}
