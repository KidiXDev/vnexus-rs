export type ProviderKind = 'google' | 'openAi';

export type ProcessorKind =
  | 'normalize'
  | 'stringReplace'
  | 'removeNonShiftJis'
  | 'removeControl'
  | 'removeAsciiPunct'
  | 'keepJaBrackets'
  | 'removeBraces'
  | 'removeAngleBrackets'
  | 'removeLineBreaks'
  | 'removeDigits'
  | 'removeLatin'
  | 'lineCount'
  | 'dedupChars'
  | 'dedupLines'
  | 'dedupLineRuns'
  | 'dedupShrinkingSuffix'
  | 'dedupGrowingPrefix';

export type NormalizeForm = 'nfc' | 'nfd' | 'nfkc' | 'nfkd';
export type TextEffect = 'none' | 'shadow' | 'stroke';

export type TranslatorAction =
  | 'toggleOverlay'
  | 'toggleClickThrough'
  | 'toggleOriginal'
  | 'toggleLock'
  | 'togglePause'
  | 'retranslate'
  | 'copyOriginal'
  | 'copyTranslation'
  | 'resetContext'
  | 'selectText'
  | 'selectProcess'
  | 'openHistory'
  | 'magpieFullscreen'
  | 'magpieWindowed';

export interface OpenAiConfig {
  baseUrl: string;
  model: string;
  systemPrompt: string;
  userPrompt: string;
  temperature: number;
  topP: number;
  maxTokens: number;
  stream: boolean;
  contextTurns: number;
}

export interface ProviderConfig {
  id: string;
  kind: ProviderKind;
  name: string;
  enabled: boolean;
  color: string;
  openai: OpenAiConfig;
}

export interface ProcessorConfig {
  kind: ProcessorKind;
  enabled: boolean;
  form: NormalizeForm;
  repeat: number;
  keepUnique: boolean;
  lineCount: number;
  fromEnd: boolean;
}

export interface ReplaceRule {
  pattern: string;
  replacement: string;
  regex: boolean;
  caseSensitive: boolean;
  wholeWord: boolean;
}

export interface NounEntry {
  source: string;
  target: string;
  note: string;
}

export interface HookConfig {
  flushDelayMs: number;
  codepage: number;
  maxBuffer: number;
  autoOpenPicker: boolean;
}

export interface OverlayBounds {
  x: number | null;
  y: number | null;
  width: number;
  height: number;
}

export interface OverlayConfig {
  bounds: OverlayBounds;
  visible: boolean;
  originalFont: string;
  originalSize: number;
  originalColor: string;
  translationFont: string;
  translationSize: number;
  showOriginal: boolean;
  showProviderName: boolean;
  originalFirst: boolean;
  centered: boolean;
  effect: TextEffect;
  effectColor: string;
  effectWidth: number;
  backgroundColor: string;
  backgroundOpacity: number;
  alwaysOnTop: boolean;
  followWindow: boolean;
  clickThrough: boolean;
  lockToolbar: boolean;
  autoHideSeconds: number;
  autoHeight: boolean;
}

export interface MagpieConfig {
  scalingMode: number;
  autoScale: boolean;
  windowed: boolean;
}

export interface TranslatorConfig {
  sourceLang: string;
  targetLang: string;
  providers: ProviderConfig[];
  processors: ProcessorConfig[];
  stringRules: ReplaceRule[];
  preRules: ReplaceRule[];
  nouns: NounEntry[];
  fixRules: ReplaceRule[];
  skipPunctuationOnly: boolean;
  minLength: number;
  maxLength: number;
  hook: HookConfig;
  overlay: OverlayConfig;
  hotkeys: Partial<Record<TranslatorAction, string>>;
  magpie: MagpieConfig;
}

export interface GameHookSettings {
  processName: string | null;
  threads: SavedThread[];
  hookCodes: string[];
}

export interface SavedThread {
  hookCode: string;
  name: string;
  ctx: number;
  ctx2: number;
}

export interface GameTranslatorSettings {
  enabled: boolean;
  sourceLang: string | null;
  targetLang: string | null;
  providers: string[] | null;
  stringRules: ReplaceRule[] | null;
  preRules: ReplaceRule[] | null;
  nouns: NounEntry[] | null;
  fixRules: ReplaceRule[] | null;
  hook: GameHookSettings;
}

export interface HookThread {
  key: string;
  pid: number;
  name: string;
  hookCode: string;
  text: string;
  selected: boolean;
}

export interface ProviderResult {
  lineId: number;
  providerId: string;
  text: string;
  done: boolean;
  error: string | null;
}

export interface TranslatorLine {
  id: number;
  original: string;
  at: number;
  results: ProviderResult[];
}

export interface TranslatorStatus {
  installed: boolean;
  gameId: string | null;
  gameTitle: string | null;
  attached: number[];
  hasSelection: boolean;
  paused: boolean;
  message: string | null;
  hotkeyErrors: string[];
}

export interface AttachCandidate {
  pid: number;
  processName: string;
  title: string;
  inSession: boolean;
  attached: boolean;
}

export interface ProviderKeyStatus {
  providerId: string;
  hasKey: boolean;
}

export const TRANSLATOR_LANGUAGES: { code: string; name: string }[] = [
  { code: 'ja', name: 'Japanese' },
  { code: 'en', name: 'English' },
  { code: 'zh', name: 'Simplified Chinese' },
  { code: 'cht', name: 'Traditional Chinese' },
  { code: 'ko', name: 'Korean' },
  { code: 'ru', name: 'Russian' },
  { code: 'es', name: 'Spanish' },
  { code: 'fr', name: 'French' },
  { code: 'de', name: 'German' },
  { code: 'it', name: 'Italian' },
  { code: 'pt', name: 'Portuguese' },
  { code: 'pt-br', name: 'Brazilian Portuguese' },
  { code: 'vi', name: 'Vietnamese' },
  { code: 'th', name: 'Thai' },
  { code: 'id', name: 'Indonesian' },
  { code: 'ms', name: 'Malay' },
  { code: 'tr', name: 'Turkish' },
  { code: 'pl', name: 'Polish' },
  { code: 'uk', name: 'Ukrainian' },
  { code: 'ar', name: 'Arabic' },
  { code: 'nl', name: 'Dutch' },
  { code: 'sv', name: 'Swedish' },
  { code: 'cs', name: 'Czech' },
  { code: 'hu', name: 'Hungarian' },
  { code: 'la', name: 'Latin' }
];

export const PROCESSOR_LABELS: Record<ProcessorKind, string> = {
  normalize: 'Unicode normalization',
  stringReplace: 'String replacement',
  removeNonShiftJis: 'Filter non-Japanese characters',
  removeControl: 'Filter control characters',
  removeAsciiPunct: 'Filter English punctuation',
  keepJaBrackets: 'Keep only 「」 content',
  removeBraces: 'Filter curly braces {}',
  removeAngleBrackets: 'Filter angle brackets <>',
  removeLineBreaks: 'Filter line breaks',
  removeDigits: 'Filter numbers',
  removeLatin: 'Filter English letters',
  lineCount: 'Extract a number of lines',
  dedupChars: 'Remove duplicate characters (AAAABBBB→AB)',
  dedupLines: 'Remove duplicate lines (ABCABC→ABC)',
  dedupLineRuns: 'Remove duplicate runs (S1S1S2S2→S1S2)',
  dedupShrinkingSuffix: 'Remove shrinking repeats (ABCDBCDCDD→ABCD)',
  dedupGrowingPrefix: 'Remove growing repeats (AABABCABCD→ABCD)'
};

export const TRANSLATOR_ACTION_LABELS: Record<TranslatorAction, string> = {
  toggleOverlay: 'Show/hide overlay',
  toggleClickThrough: 'Toggle click-through',
  toggleOriginal: 'Show/hide original text',
  toggleLock: 'Lock/unlock toolbar',
  togglePause: 'Pause/resume translation',
  retranslate: 'Re-translate current line',
  copyOriginal: 'Copy original text',
  copyTranslation: 'Copy translation',
  resetContext: 'Reset LLM context',
  selectText: 'Select text thread',
  selectProcess: 'Select game process',
  openHistory: 'Open history',
  magpieFullscreen: 'Magpie fullscreen scale',
  magpieWindowed: 'Magpie windowed scale'
};
