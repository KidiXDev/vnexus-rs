use crate::luna_components::ComponentStatus;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const LANGUAGES: &[(&str, &str)] = &[
    ("ja", "Japanese"),
    ("en", "English"),
    ("zh", "Simplified Chinese"),
    ("cht", "Traditional Chinese"),
    ("ko", "Korean"),
    ("ru", "Russian"),
    ("es", "Spanish"),
    ("fr", "French"),
    ("de", "German"),
    ("it", "Italian"),
    ("pt", "Portuguese"),
    ("pt-br", "Brazilian Portuguese"),
    ("vi", "Vietnamese"),
    ("th", "Thai"),
    ("id", "Indonesian"),
    ("ms", "Malay"),
    ("tr", "Turkish"),
    ("pl", "Polish"),
    ("uk", "Ukrainian"),
    ("ar", "Arabic"),
    ("nl", "Dutch"),
    ("sv", "Swedish"),
    ("cs", "Czech"),
    ("hu", "Hungarian"),
    ("la", "Latin"),
];

pub const DEFAULT_SYSTEM_PROMPT: &str = "You are a translator. Please help me translate the following {srclang} text into {tgtlang}. You should only tell me the translation result without any additional explanations.";
pub const DEFAULT_USER_PROMPT: &str = "{DictWithPrompt[When translating, please ensure to translate the specified nouns into the translations I have designated: ]}\n{sentence}";

pub fn language_name(code: &str) -> Option<&'static str> {
    LANGUAGES
        .iter()
        .find(|(known, _)| *known == code)
        .map(|(_, name)| *name)
}

// Global configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TranslatorConfig {
    pub source_lang: String,
    pub target_lang: String,
    pub providers: Vec<ProviderConfig>,
    pub processors: Vec<ProcessorConfig>,
    pub string_rules: Vec<ReplaceRule>,
    pub pre_rules: Vec<ReplaceRule>,
    pub nouns: Vec<NounEntry>,
    pub fix_rules: Vec<ReplaceRule>,
    pub skip_punctuation_only: bool,
    pub min_length: u32,
    pub max_length: u32,
    pub hook: HookConfig,
    pub overlay: OverlayConfig,
    pub hotkeys: BTreeMap<TranslatorAction, String>,
    pub magpie: MagpieConfig,
}

impl Default for TranslatorConfig {
    fn default() -> Self {
        Self {
            source_lang: "ja".into(),
            target_lang: "en".into(),
            providers: vec![
                ProviderConfig {
                    id: "google".into(),
                    kind: ProviderKind::Google,
                    name: "Google".into(),
                    enabled: true,
                    color: "#7dd3fc".into(),
                    openai: OpenAiConfig::default(),
                },
                ProviderConfig {
                    id: "llm".into(),
                    kind: ProviderKind::OpenAi,
                    name: "LLM".into(),
                    enabled: false,
                    color: "#fcd34d".into(),
                    openai: OpenAiConfig::default(),
                },
            ],
            processors: default_processors(),
            string_rules: Vec::new(),
            pre_rules: Vec::new(),
            nouns: Vec::new(),
            fix_rules: Vec::new(),
            skip_punctuation_only: true,
            min_length: 0,
            max_length: 10_000,
            hook: HookConfig::default(),
            overlay: OverlayConfig::default(),
            hotkeys: BTreeMap::new(),
            magpie: MagpieConfig::default(),
        }
    }
}

impl TranslatorConfig {
    pub fn normalize(&mut self) {
        if language_name(&self.source_lang).is_none() && self.source_lang != "auto" {
            self.source_lang = "ja".into();
        }
        if language_name(&self.target_lang).is_none() {
            self.target_lang = "en".into();
        }
        let mut seen = Vec::new();
        self.processors.retain(|processor| {
            let fresh = !seen.contains(&processor.kind);
            seen.push(processor.kind);
            fresh
        });
        for processor in default_processors() {
            if !seen.contains(&processor.kind) {
                self.processors.push(processor);
            }
        }
        for provider in &mut self.providers {
            provider.openai.context_turns = provider.openai.context_turns.min(20);
            provider.openai.max_tokens = provider.openai.max_tokens.clamp(16, 32_768);
            provider.openai.temperature = provider.openai.temperature.clamp(0.0, 2.0);
            provider.openai.top_p = provider.openai.top_p.clamp(0.0, 1.0);
        }
        self.max_length = self.max_length.clamp(1, 100_000);
        self.min_length = self.min_length.min(self.max_length);
        self.hook.flush_delay_ms = self.hook.flush_delay_ms.clamp(10, 10_000);
        self.hook.max_buffer = self.hook.max_buffer.clamp(100, 100_000);
        let overlay = &mut self.overlay;
        overlay.bounds.width = overlay.bounds.width.clamp(200, 7680);
        overlay.bounds.height = overlay.bounds.height.clamp(60, 4320);
        overlay.original_size = overlay.original_size.clamp(8, 96);
        overlay.translation_size = overlay.translation_size.clamp(8, 96);
        overlay.background_opacity = overlay.background_opacity.min(100);
        overlay.effect_width = overlay.effect_width.clamp(0.0, 1.0);
        overlay.grow_delay_ms = overlay.grow_delay_ms.min(MAX_RESIZE_DELAY_MS);
        overlay.shrink_delay_ms = overlay.shrink_delay_ms.min(MAX_RESIZE_DELAY_MS);
        self.magpie.scaling_mode = self.magpie.scaling_mode.min(6);
        self.hotkeys
            .retain(|_, accelerator| !accelerator.trim().is_empty());
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ProviderKind {
    Google,
    OpenAi,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderConfig {
    pub id: String,
    pub kind: ProviderKind,
    pub name: String,
    pub enabled: bool,
    pub color: String,
    #[serde(default)]
    pub openai: OpenAiConfig,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct OpenAiConfig {
    pub preset: Option<String>,
    pub base_url: String,
    pub model: String,
    pub system_prompt: String,
    pub user_prompt: String,
    pub temperature: f32,
    pub top_p: f32,
    pub max_tokens: u32,
    pub stream: bool,
    pub context_turns: u8,
}

impl Default for OpenAiConfig {
    fn default() -> Self {
        Self {
            preset: None,
            base_url: "https://api.openai.com/v1".into(),
            model: String::new(),
            system_prompt: DEFAULT_SYSTEM_PROMPT.into(),
            user_prompt: DEFAULT_USER_PROMPT.into(),
            temperature: 0.0,
            top_p: 0.3,
            max_tokens: 1024,
            stream: true,
            context_turns: 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ProcessorKind {
    Normalize,
    StringReplace,
    RemoveNonShiftJis,
    RemoveControl,
    RemoveAsciiPunct,
    KeepJaBrackets,
    RemoveBraces,
    RemoveAngleBrackets,
    RemoveLineBreaks,
    RemoveDigits,
    RemoveLatin,
    LineCount,
    DedupChars,
    DedupLines,
    DedupLineRuns,
    DedupShrinkingSuffix,
    DedupGrowingPrefix,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum NormalizeForm {
    Nfc,
    Nfd,
    #[default]
    Nfkc,
    Nfkd,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessorConfig {
    pub kind: ProcessorKind,
    pub enabled: bool,
    #[serde(default)]
    pub form: NormalizeForm,
    #[serde(default = "one")]
    pub repeat: u32,
    #[serde(default = "enabled")]
    pub keep_unique: bool,
    #[serde(default = "one")]
    pub line_count: u32,
    #[serde(default = "enabled")]
    pub from_end: bool,
}

fn one() -> u32 {
    1
}

fn enabled() -> bool {
    true
}

impl ProcessorConfig {
    fn new(kind: ProcessorKind, enabled: bool) -> Self {
        Self {
            kind,
            enabled,
            form: NormalizeForm::Nfkc,
            repeat: 1,
            keep_unique: true,
            line_count: 1,
            from_end: true,
        }
    }
}

pub fn default_processors() -> Vec<ProcessorConfig> {
    use ProcessorKind::*;
    [
        (Normalize, true),
        (DedupChars, true),
        (DedupLines, true),
        (DedupLineRuns, false),
        (DedupShrinkingSuffix, false),
        (DedupGrowingPrefix, false),
        (StringReplace, false),
        (RemoveBraces, false),
        (RemoveAngleBrackets, false),
        (RemoveLineBreaks, false),
        (RemoveNonShiftJis, false),
        (RemoveControl, false),
        (RemoveAsciiPunct, false),
        (KeepJaBrackets, false),
        (RemoveDigits, false),
        (RemoveLatin, false),
        (LineCount, false),
    ]
    .into_iter()
    .map(|(kind, enabled)| ProcessorConfig::new(kind, enabled))
    .collect()
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ReplaceRule {
    pub pattern: String,
    pub replacement: String,
    pub regex: bool,
    pub case_sensitive: bool,
    pub whole_word: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NounEntry {
    pub source: String,
    pub target: String,
    pub note: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct HookConfig {
    pub flush_delay_ms: u32,
    pub codepage: u32,
    pub max_buffer: u32,
    pub auto_open_picker: bool,
}

impl Default for HookConfig {
    fn default() -> Self {
        Self {
            flush_delay_ms: 500,
            codepage: 932,
            max_buffer: 3000,
            auto_open_picker: true,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum GrowDirection {
    #[default]
    Down,
    Up,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ToolbarPosition {
    #[default]
    Top,
    Bottom,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum TextEffect {
    None,
    #[default]
    Shadow,
    Stroke,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct OverlayBounds {
    pub x: Option<i32>,
    pub y: Option<i32>,
    pub width: u32,
    pub height: u32,
}

impl Default for OverlayBounds {
    fn default() -> Self {
        Self {
            x: None,
            y: None,
            width: 900,
            height: 200,
        }
    }
}

const MAX_RESIZE_DELAY_MS: u32 = 10_000;

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct OverlayConfig {
    pub bounds: OverlayBounds,
    pub visible: bool,
    pub original_font: String,
    pub original_size: u16,
    pub original_color: String,
    pub translation_font: String,
    pub translation_size: u16,
    pub show_original: bool,
    pub show_provider_name: bool,
    pub original_first: bool,
    pub centered: bool,
    pub effect: TextEffect,
    pub effect_color: String,
    pub effect_width: f32,
    pub background_color: String,
    pub background_opacity: u8,
    pub always_on_top: bool,
    pub follow_window: bool,
    pub click_through: bool,
    pub lock_toolbar: bool,
    pub auto_hide_seconds: u16,
    pub auto_height: bool,
    pub toolbar_position: ToolbarPosition,
    pub grow_direction: GrowDirection,
    pub grow_delay_ms: u32,
    pub shrink_delay_ms: u32,
}

impl Default for OverlayConfig {
    fn default() -> Self {
        Self {
            bounds: OverlayBounds::default(),
            visible: true,
            original_font: "Yu Gothic UI, Meiryo, sans-serif".into(),
            original_size: 16,
            original_color: "#e5e5e5".into(),
            translation_font: "Inter Variable, Segoe UI, sans-serif".into(),
            translation_size: 20,
            show_original: true,
            show_provider_name: false,
            original_first: true,
            centered: false,
            effect: TextEffect::Shadow,
            effect_color: "#000000".into(),
            effect_width: 0.2,
            background_color: "#0a0a0a".into(),
            background_opacity: 55,
            always_on_top: true,
            follow_window: true,
            click_through: false,
            lock_toolbar: false,
            auto_hide_seconds: 0,
            auto_height: true,
            toolbar_position: ToolbarPosition::Top,
            grow_direction: GrowDirection::Down,
            grow_delay_ms: 0,
            shrink_delay_ms: 600,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum TranslatorAction {
    ToggleTranslator,
    ToggleOverlay,
    ToggleClickThrough,
    ToggleOriginal,
    ToggleLock,
    TogglePause,
    Retranslate,
    CopyOriginal,
    CopyTranslation,
    ResetContext,
    SelectText,
    SelectProcess,
    OpenHistory,
    MagpieFullscreen,
    MagpieWindowed,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct MagpieConfig {
    pub scaling_mode: u8,
    pub auto_scale: bool,
    pub windowed: bool,
}

impl Default for MagpieConfig {
    fn default() -> Self {
        Self {
            scaling_mode: 4,
            auto_scale: false,
            windowed: false,
        }
    }
}

// Per-game settings
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GameTranslatorSettings {
    pub enabled: bool,
    pub source_lang: Option<String>,
    pub target_lang: Option<String>,
    pub providers: Option<Vec<String>>,
    pub string_rules: Option<Vec<ReplaceRule>>,
    pub pre_rules: Option<Vec<ReplaceRule>>,
    pub nouns: Option<Vec<NounEntry>>,
    pub fix_rules: Option<Vec<ReplaceRule>>,
    pub hook: GameHookSettings,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GameHookSettings {
    pub process_name: Option<String>,
    pub threads: Vec<SavedThread>,
    pub hook_codes: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SavedThread {
    pub hook_code: String,
    pub name: String,
    pub ctx: u32,
    pub ctx2: u32,
}

// Runtime state
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HookThread {
    pub key: String,
    pub pid: u32,
    pub name: String,
    pub hook_code: String,
    pub text: String,
    pub selected: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderResult {
    pub line_id: u64,
    pub provider_id: String,
    pub text: String,
    pub done: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TranslatorLine {
    pub id: u64,
    pub original: String,
    pub at: i64,
    pub translating: bool,
    pub results: Vec<ProviderResult>,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TranslatorStatus {
    pub installed: bool,
    pub components: Option<ComponentStatus>,
    pub game_id: Option<String>,
    pub game_title: Option<String>,
    pub attached: Vec<u32>,
    pub has_selection: bool,
    pub paused: bool,
    pub message: Option<String>,
    pub hotkey_errors: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AttachCandidate {
    pub pid: u32,
    pub process_name: String,
    pub title: String,
    pub in_session: bool,
    pub attached: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderKeyStatus {
    pub provider_id: String,
    pub has_key: bool,
}
