import type { TranslatorConfig } from '@/types/translator';

export type LibraryFilter =
  | 'all'
  | 'recent'
  | 'favorite'
  | 'steam'
  | 'hidden'
  | 'highPlaytime';
export type GameSort =
  | 'lastPlayed'
  | 'title'
  | 'playtime'
  | 'dateAdded'
  | 'releaseDate';
export type SortDirection = 'asc' | 'desc';
export type ViewMode = 'grid' | 'list';
type ExplicitLevel = 'safe' | 'suggestive' | 'explicit';
type ViolenceLevel = 'safe' | 'mild' | 'graphic';
type FilteredContent = 'hide' | 'show';
export type SpoilerLevel = 'none' | 'minor' | 'major';

export interface VndbContentConfig {
  explicit: ExplicitLevel;
  violence: ViolenceLevel;
  filtered: FilteredContent;
  spoiler: SpoilerLevel;
}

export interface LibraryViewConfig {
  mode: ViewMode;
  gridSize: number;
  sort: GameSort;
  direction: SortDirection;
  filter: LibraryFilter;
}

interface WindowConfig {
  x: number | null;
  y: number | null;
  width: number;
  height: number;
  maximized: boolean;
}

type StartupMode = 'off' | 'window' | 'tray';
type GameLaunchAction = 'none' | 'minimize' | 'hide';

export interface AppConfig {
  schemaVersion: number;
  discordRpc: boolean;
  discordButtons: boolean;
  vndbContent: VndbContentConfig;
  libraryView: LibraryViewConfig;
  window: WindowConfig;
  showFpsCounter: boolean;
  translator: TranslatorConfig;
  startup: StartupMode;
  closeToTray: boolean;
  onGameLaunch: GameLaunchAction;
  checkUpdates: boolean;
  idleDetection: boolean;
  screenshotHotkey: string;
  remotePlay: RemotePlayConfig;
}

export type RemotePlayQuality = 'low' | 'medium' | 'high' | 'ultra';
export type RemotePlayInputMode = 'sendInput' | 'postMessage';

export interface RemotePlayConfig {
  enabled: boolean;
  audio: boolean;
  quality: RemotePlayQuality;
  fps: number;
  hardwareEncoder: boolean;
  inputMode: RemotePlayInputMode;
  discovery: boolean;
  allowKeyboard: boolean;
  allowSystemKeys: boolean;
  port: number;
  serverName: string | null;
}

export interface PairedDevice {
  fingerprint: string;
  name: string;
  pairedAtUnix: number;
  lastSeenUnix: number;
}

export interface PairingCode {
  pin: string;
  secondsLeft: number;
  fingerprint: string;
  serverName: string;
  port: number;
}

export interface RemotePlayClient {
  deviceName: string;
  fingerprint: string;
  address?: string | null;
  screenWidth?: number | null;
  screenHeight?: number | null;
  connectedAtUnix?: number | null;
}

export interface RemotePlayStatus {
  state: 'idle' | 'listening' | 'waiting' | 'streaming' | 'failed';
  hosting: 'game' | null;
  pairing: { active: boolean };
  address: string | null;
  port: number | null;
  discoveryPort?: number | null;
  serverName?: string | null;
  fingerprint?: string | null;
  encoder?: string | null;
  width: number | null;
  height: number | null;
  fps: number | null;
  bitrateKbps?: number | null;
  framesSent?: number | null;
  client: RemotePlayClient | null;
  failure: string | null;
  lastError?: string | null;
}

export type RemotePlayCheckStatus = 'pass' | 'warn' | 'fail';
export type RemotePlayDiagnosticVerdict = 'ready' | 'attention' | 'issue';

interface RemotePlayDiagnosticCheck {
  id: string;
  label: string;
  status: RemotePlayCheckStatus;
  detail: string;
}

export interface RemotePlayDiagnostics {
  verdict: RemotePlayDiagnosticVerdict;
  summary: string;
  checkedAtUnix: number;
  localRttMs: number | null;
  checks: RemotePlayDiagnosticCheck[];
}

export interface GameInput {
  title: string;
  alternateTitle: string | null;
  developer: string;
  description: string;
  releaseDate: string | null;
  executablePath: string | null;
  launchArguments: string[];
  launchInJapanese: boolean;
  customTags: string[];
  coverSource: string | null;
  vndbId: string | null;
  discordDisabled: boolean;
  discordHideCover: boolean;
  walkthroughUrl: string | null;
  steamAppId?: number | null;
}

export interface VnRef {
  vndbId: string;
  title: string;
}

export interface SteamCandidate {
  appId: number;
  name: string;
  installDir: string;
  executablePath: string | null;
  executableUncertain: boolean;
  sizeOnDisk: number | null;
  vns: VnRef[];
  existing: LinkedGame | null;
}

export interface GameListQuery {
  cursor?: string;
  limit: number;
  search: string;
  filter: LibraryFilter;
  sort: GameSort;
  direction: SortDirection;
}

export interface GameListItem {
  id: string;
  vndbId: string | null;
  title: string;
  alternateTitle: string | null;
  developer: string;
  tags: string[];
  cover320: string | null;
  cover640: string | null;
  playtimeSeconds: number;
  lastPlayedAt: number | null;
  favorite: boolean;
  hidden: boolean;
  executableConfigured: boolean;
  steam: boolean;
  running: boolean;
}

export interface GamePage {
  items: GameListItem[];
  nextCursor: string | null;
  filteredCount: number | null;
}

export interface GameDetail {
  id: string;
  vndbId: string | null;
  title: string;
  alternateTitle: string | null;
  developer: string;
  description: string;
  releaseDate: string | null;
  executablePath: string | null;
  launchArguments: string[];
  launchInJapanese: boolean;
  customTags: string[];
  remoteTags: string[];
  platforms: string[];
  rating: number | null;
  coverSource: string | null;
  coverProvenance: 'none' | 'custom' | 'vndb';
  coverOriginal: string | null;
  cover320: string | null;
  cover640: string | null;
  favorite: boolean;
  hidden: boolean;
  discordDisabled: boolean;
  discordHideCover: boolean;
  playtimeSeconds: number;
  lastPlayedAt: number | null;
  dateAddedAt: number;
  updatedAt: number;
  installSizeBytes: number | null;
  walkthroughUrl: string | null;
  steamAppId: number | null;
  running: boolean;
  executableMissing: boolean;
}

interface LibraryStats {
  gameCount: number;
  totalPlaytimeSeconds: number;
}

export interface Statistics {
  gameCount: number;
  playedCount: number;
  totalPlaytimeSeconds: number;
  sessionCount: number;
  trackedSeconds: number;
  longestSessionSeconds: number;
  daily: DailyPlaytime[];
  byWeekday: number[];
  byHour: number[];
  topGames: GamePlaytime[];
  topTags: TagPlaytime[];
  recentSessions: PlaySession[];
}

export interface DailyPlaytime {
  date: string;
  seconds: number;
}

export interface GamePlaytime {
  gameId: string;
  title: string;
  cover320: string | null;
  playtimeSeconds: number;
}

export interface TagPlaytime {
  tag: string;
  gameCount: number;
  playtimeSeconds: number;
}

export interface PlaySession {
  gameId: string;
  title: string;
  cover320: string | null;
  startedAt: number;
  seconds: number;
}

export interface VndbImage {
  url: string;
  thumbnailUrl: string | null;
  width: number | null;
  height: number | null;
  sexual: number;
  violence: number;
}

export interface VndbSearchItem {
  vndbId: string;
  title: string;
  alternateTitle: string | null;
  released: string | null;
  rating: number | null;
  developers: string[];
  image: VndbImage | null;
}

interface VndbExternalLink {
  label: string;
  url: string;
}

export interface Walkthrough {
  title: string;
  url: string;
}

export type WalkthroughTone =
  | 'red'
  | 'orange'
  | 'yellow'
  | 'green'
  | 'cyan'
  | 'blue'
  | 'purple'
  | 'pink'
  | 'muted';

export interface WalkthroughSpan {
  text: string;
  bold: boolean;
  tone: WalkthroughTone | null;
  href: string | null;
}

export type WalkthroughLine =
  | { kind: 'text'; spans: WalkthroughSpan[]; choice: boolean }
  | { kind: 'gap' }
  | { kind: 'rule' };

export interface WalkthroughCell {
  header: boolean;
  centered: boolean;
  colSpan: number;
  rowSpan: number;
  lines: WalkthroughLine[];
}

interface WalkthroughTable {
  rows: WalkthroughCell[][];
}

export interface LinkedGame {
  id: string;
  title: string;
}

export interface WalkthroughPage {
  url: string;
  title: string;
  tables: WalkthroughTable[];
}

export interface VndbOverview {
  vndbId: string;
  title: string;
  alternateTitle: string | null;
  description: string;
  released: string | null;
  rating: number | null;
  developers: string[];
  platforms: string[];
  tags: string[];
  image: VndbImage | null;
  externalLinks: VndbExternalLink[];
}

export interface VndbScreenshot {
  image: VndbImage;
}

interface VndbVoiceActor {
  staffId: string;
  name: string;
  note: string | null;
}

export interface VndbTrait {
  id: string;
  name: string;
  groupName: string | null;
  spoiler: number;
}

export interface VndbCharacter {
  vndbId: string;
  name: string;
  originalName: string | null;
  description: string;
  image: VndbImage | null;
  role: string;
  spoiler: number;
  sex: string | null;
  gender: string | null;
  age: number | null;
  birthday: number[] | null;
  height: number | null;
  weight: number | null;
  bloodType: string | null;
  measurements: number[] | null;
  traits: VndbTrait[];
  voiceActors: VndbVoiceActor[];
}

export interface RunningGame {
  gameId: string;
  title: string;
  pid: number;
  startedAt: number;
  totalPlaytimeSeconds: number;
}

export type GameSessionEvent =
  | { type: 'started'; running: RunningGame }
  | {
      type: 'checkpoint';
      gameId: string;
      sessionSeconds: number;
      totalPlaytimeSeconds: number;
      lastPlayedAt: number;
    }
  | {
      type: 'stopped';
      gameId: string;
      sessionSeconds: number;
      totalPlaytimeSeconds: number;
      lastPlayedAt: number;
      reason: string;
    }
  | { type: 'error'; gameId: string | null; code: string; message: string };

export interface TransferWarning {
  category: string;
  message: string;
}
export interface TransferReport {
  imported: number;
  replaced: number;
  skipped: number;
  warnings: TransferWarning[];
}
export type ConflictPolicy = 'keepExisting' | 'replace' | 'importAsCopy';
export interface PackagePreview {
  version: number;
  gameCount: number;
  conflictCount: number;
  warnings: TransferWarning[];
}
export interface TransferProgress {
  phase: string;
  completed: number;
  total: number;
}

export interface BootstrapData {
  appVersion: string;
  config: AppConfig;
  stats: LibraryStats;
  runningGames: RunningGame[];
  configWarning: string | null;
}

export interface AppError {
  code: string;
  message: string;
  field?: string;
  retryAfterMs?: number;
}
