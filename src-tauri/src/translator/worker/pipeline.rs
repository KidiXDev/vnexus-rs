use super::super::{
    models::{
        GameTranslatorSettings, HookConfig, ProviderConfig, ProviderKind, ProviderResult,
        SavedThread, TranslatorConfig, TranslatorLine,
    },
    providers::{self, ContextTurn, LlmInput},
    text_processing, texthook,
};
use super::{
    Active, CONTEXT_CAP, LineDispatch, PREVIEW_CHARS, ProviderJob, Worker, cancel_provider_tasks,
    current_generation, spawn_provider,
};
use crate::{app::AppState, game_window};
use std::{collections::HashMap, path::Path, sync::Arc};
use tauri::{AppHandle, Emitter, Manager};

const LEPROC_EXE: &str = "LEProc.exe";

impl Worker {
    pub(super) fn dispatch_line(&mut self, original: String) {
        let Some(active) = self.active.as_mut() else {
            return;
        };
        cancel_provider_tasks(&mut self.provider_tasks);
        active.current = Some(original.clone());
        let char_count = original.chars().count();
        let translatable = char_count >= active.min_length
            && char_count <= active.max_length
            && !(active.skip_punctuation_only && text_processing::only_punctuation(&original));
        let translating = translatable && !active.providers.is_empty();
        let display = if char_count > active.max_length {
            let mut clipped: String = original.chars().take(active.max_length).collect();
            clipped.push_str("……");
            clipped
        } else {
            original.clone()
        };
        let line_id = active.next_line;
        active.next_line += 1;
        let at = now_seconds();
        self.push_history(TranslatorLine {
            id: line_id,
            original: display.clone(),
            at,
            translating,
            results: Vec::new(),
        });
        let _ = self.deps.app.emit(
            "translator-line",
            TranslatorLine {
                id: line_id,
                original: display,
                at,
                translating,
                results: Vec::new(),
            },
        );
        if !translating {
            return;
        }
        self.dispatch_providers(line_id, &original);
    }

    fn dispatch_providers(&mut self, line_id: u64, original: &str) {
        let generation = current_generation();
        let Some(active) = self.active.as_mut() else {
            return;
        };
        let pre = text_processing::apply_rules(&active.pre_rules, original);
        let prepared = text_processing::noun_prepare(&active.nouns, &pre);
        let dispatch = Arc::new(LineDispatch {
            line_id,
            google_source: prepared.text.clone(),
            placeholders: prepared.placeholders.clone(),
            fix_rules: active.fix_rules.clone(),
            source: active.source.clone(),
            target: active.target.clone(),
        });
        let providers = active.providers.clone();
        for provider in providers {
            let job = self.build_job(provider, &prepared, &pre);
            self.provider_tasks.push(spawn_provider(
                self.deps.app.clone(),
                self.deps.http.clone(),
                self.deps.control.clone(),
                dispatch.clone(),
                job,
                generation,
            ));
        }
    }

    fn build_job(
        &mut self,
        provider: ProviderConfig,
        prepared: &text_processing::NounPrepared,
        pre: &str,
    ) -> ProviderJob {
        let active = self.active.as_ref().expect("active");
        let key = if provider.kind == ProviderKind::OpenAi {
            self.deps.secrets.get(&provider.id).ok().flatten()
        } else {
            None
        };
        let (messages, query, sentence) = if provider.kind == ProviderKind::OpenAi {
            let context = active
                .contexts
                .get(&provider.id)
                .map(|turns| turns.iter().cloned().collect::<Vec<_>>())
                .unwrap_or_default();
            let input = LlmInput {
                text: &prepared.text,
                raw: pre,
                nouns: &prepared.matched,
                source: &active.source,
                target: &active.target,
            };
            let request = providers::build_request(&provider.openai, &input, &context);
            (request.messages, request.query, request.sentence)
        } else {
            (Vec::new(), String::new(), String::new())
        };
        ProviderJob {
            provider,
            key,
            messages,
            query,
            sentence,
        }
    }

    pub(super) fn retranslate(&mut self) {
        if let Some(original) = self
            .active
            .as_ref()
            .and_then(|active| active.current.clone())
        {
            self.dispatch_line(original);
        }
    }

    pub(super) fn record_result(&mut self, line_id: u64, provider_id: &str, text: String) {
        let mut runtime = self.runtime();
        if let Some(line) = runtime.history.iter_mut().find(|line| line.id == line_id) {
            match line
                .results
                .iter_mut()
                .find(|result| result.provider_id == provider_id)
            {
                Some(result) => {
                    result.text = text;
                    result.done = true;
                }
                None => line.results.push(ProviderResult {
                    line_id,
                    provider_id: provider_id.to_string(),
                    text,
                    done: true,
                    error: None,
                }),
            }
        }
    }

    pub(super) fn record_context(
        &mut self,
        provider_id: String,
        query: String,
        sentence: String,
        reply: String,
    ) {
        if reply.trim().is_empty() {
            return;
        }
        if let Some(active) = self.active.as_mut() {
            let context = active.contexts.entry(provider_id).or_default();
            context.push_back(ContextTurn {
                query,
                sentence,
                reply,
            });
            while context.len() > CONTEXT_CAP {
                context.pop_front();
            }
        }
    }
}

pub(super) fn candidate_pids(app: &AppHandle, active: &Active) -> Vec<u32> {
    let raw: Vec<u32> = match &active.process_name {
        Some(name) => game_window::pids_by_name(name).into_iter().collect(),
        None => {
            let state = app.state::<AppState>();
            state.sessions.process_ids(&active.game_id)
        }
    };
    raw.into_iter()
        .filter(|&pid| {
            game_window::image_name(pid)
                .map(|name| !name.eq_ignore_ascii_case(LEPROC_EXE))
                .unwrap_or(true)
        })
        .collect()
}

pub(super) fn attach_single(dir: &Path, pid: u32) {
    texthook::connect(pid);
    if texthook::needs_injection(pid) {
        let is_64bit = game_window::process_is_64bit(pid);
        if let Err(error) = texthook::inject(dir, pid, is_64bit) {
            log::warn!("injecting the text hook failed: {}", error.message);
        }
    }
}

pub(super) fn hook_config(active: &Active) -> HookConfig {
    HookConfig {
        flush_delay_ms: active.flush_delay_ms,
        codepage: active.codepage,
        max_buffer: active.max_buffer,
        auto_open_picker: true,
    }
}

pub(super) fn preview(text: &str) -> String {
    let trimmed = text.replace('\n', " ");
    if trimmed.chars().count() > PREVIEW_CHARS {
        trimmed.chars().take(PREVIEW_CHARS).collect::<String>() + "…"
    } else {
        trimmed
    }
}

pub(super) fn saved_key(thread: &SavedThread) -> String {
    format!(
        "{}|{:04x}|{:04x}",
        thread.hook_code,
        thread.ctx & 0xFFFF,
        thread.ctx2 & 0xFFFF
    )
}

pub(super) fn now_seconds() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or_default()
}

pub(super) fn merge(
    global: TranslatorConfig,
    game: &GameTranslatorSettings,
    game_id: String,
    title: String,
) -> Active {
    let source = game.source_lang.clone().unwrap_or(global.source_lang);
    let target = game.target_lang.clone().unwrap_or(global.target_lang);
    let providers = match &game.providers {
        Some(ids) => ids
            .iter()
            .filter_map(|id| {
                global
                    .providers
                    .iter()
                    .find(|provider| &provider.id == id)
                    .cloned()
            })
            .filter(|provider| provider.enabled)
            .collect(),
        None => global
            .providers
            .iter()
            .filter(|provider| provider.enabled)
            .cloned()
            .collect(),
    };
    Active {
        game_id,
        title,
        source,
        target,
        providers,
        processors: global.processors,
        string_rules: game.string_rules.clone().unwrap_or(global.string_rules),
        pre_rules: game.pre_rules.clone().unwrap_or(global.pre_rules),
        nouns: game.nouns.clone().unwrap_or(global.nouns),
        fix_rules: game.fix_rules.clone().unwrap_or(global.fix_rules),
        skip_punctuation_only: global.skip_punctuation_only,
        min_length: global.min_length as usize,
        max_length: global.max_length as usize,
        flush_delay_ms: global.hook.flush_delay_ms,
        codepage: global.hook.codepage,
        max_buffer: global.hook.max_buffer,
        overlay: global.overlay,
        magpie: global.magpie,
        process_name: game.hook.process_name.clone(),
        saved_keys: Vec::new(),
        hook_codes: game.hook.hook_codes.clone(),
        attached: Vec::new(),
        injected: false,
        window_since: None,
        registry: Vec::new(),
        selected: Vec::new(),
        pending: HashMap::new(),
        pending_deadline: None,
        last_original: None,
        contexts: HashMap::new(),
        current: None,
        next_line: 0,
        paused: false,
    }
}
