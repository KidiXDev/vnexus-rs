type ProviderKind = 'google' | 'openAi';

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
export type ToolbarPosition = 'top' | 'bottom';
export type GrowDirection = 'down' | 'up';

export type TranslatorAction =
  | 'toggleTranslator'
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
  preset: string | null;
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

interface HookConfig {
  flushDelayMs: number;
  codepage: number;
  maxBuffer: number;
  autoOpenPicker: boolean;
}

interface OverlayBounds {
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
  toolbarPosition: ToolbarPosition;
  growDirection: GrowDirection;
  growDelayMs: number;
  shrinkDelayMs: number;
}

export type MagpieEffect =
  | 'bilinear'
  | 'bicubic'
  | 'anime4k-upscale-s'
  | 'cunny-nvl-fast';

interface MagpieConfig {
  effect: MagpieEffect;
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

interface GameHookSettings {
  processName: string | null;
  threads: SavedThread[];
  hookCodes: string[];
}

interface SavedThread {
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
  translating: boolean;
  results: ProviderResult[];
}

export interface TranslatorStatus {
  installed: boolean;
  components: {
    state: 'missing' | 'current' | 'updateAvailable' | 'reinstall';
    installedVersion: string | null;
    targetVersion: string;
  } | null;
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

export interface DefaultPrompts {
  system: string;
  user: string;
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
  normalize: 'Unicode Normalization',
  stringReplace: 'String Replacement',
  removeNonShiftJis: 'Filter Non-Japanese Characters',
  removeControl: 'Filter Control Characters',
  removeAsciiPunct: 'Filter English Punctuation',
  keepJaBrackets: 'Keep Only 「」 Content',
  removeBraces: 'Filter Curly Braces {}',
  removeAngleBrackets: 'Filter Angle Brackets <>',
  removeLineBreaks: 'Filter Line Breaks',
  removeDigits: 'Filter Numbers',
  removeLatin: 'Filter English Letters',
  lineCount: 'Extract a Number of Lines',
  dedupChars: 'Remove Duplicate Characters (AAAABBBB→AB)',
  dedupLines: 'Remove Duplicate Lines (ABCABC→ABC)',
  dedupLineRuns: 'Remove Duplicate Runs (S1S1S2S2→S1S2)',
  dedupShrinkingSuffix: 'Remove Shrinking Repeats (ABCDBCDCDD→ABCD)',
  dedupGrowingPrefix: 'Remove Growing Repeats (AABABCABCD→ABCD)'
};

export const TRANSLATOR_ACTION_LABELS: Record<TranslatorAction, string> = {
  toggleTranslator: 'Start/Stop Translator',
  toggleOverlay: 'Show/Hide Overlay',
  toggleClickThrough: 'Toggle Click-Through',
  toggleOriginal: 'Show/Hide Original Text',
  toggleLock: 'Lock/Unlock Toolbar',
  togglePause: 'Pause/Resume Translation',
  retranslate: 'Re-translate Current Line',
  copyOriginal: 'Copy Original Text',
  copyTranslation: 'Copy Translation',
  resetContext: 'Reset LLM Context',
  selectText: 'Select Text Thread',
  selectProcess: 'Select Game Process',
  openHistory: 'Open History',
  magpieFullscreen: 'Magpie Fullscreen Scale',
  magpieWindowed: 'Magpie Windowed Scale'
};
