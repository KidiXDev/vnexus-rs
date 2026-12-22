import { Channel, invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { open, save } from '@tauri-apps/plugin-dialog';

import type {
  AppConfig,
  AppError,
  BootstrapData,
  ConflictPolicy,
  GameDetail,
  GameInput,
  GameListQuery,
  GamePage,
  GameSessionEvent,
  LinkedGame,
  PackagePreview,
  PairedDevice,
  PairingCode,
  RemotePlayDiagnostics,
  RemotePlayStatus,
  RunningGame,
  Statistics,
  SteamCandidate,
  TransferProgress,
  TransferReport,
  VndbCharacter,
  VndbOverview,
  VndbScreenshot,
  VndbSearchItem,
  Walkthrough,
  WalkthroughPage
} from '@/types/models';
import type {
  AttachCandidate,
  DefaultPrompts,
  GameTranslatorSettings,
  HookThread,
  NounEntry,
  ProviderKeyStatus,
  ProviderResult,
  TranslatorAction,
  TranslatorConfig,
  TranslatorLine,
  TranslatorStatus
} from '@/types/translator';

export interface AppUpdate {
  version: string;
  canInstall: boolean;
}

export class BackendError extends Error implements AppError {
  code: string;
  field?: string;
  retryAfterMs?: number;

  constructor(error: unknown) {
    const value =
      typeof error === 'object' && error !== null
        ? (error as Partial<AppError>)
        : {};
    super(value.message ?? String(error));
    this.name = 'BackendError';
    this.code = value.code ?? 'unknown';
    this.field = value.field;
    this.retryAfterMs = value.retryAfterMs;
  }
}

async function call<T>(
  command: string,
  args?: Record<string, unknown>
): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (error) {
    throw new BackendError(error);
  }
}

export const api = {
  bootstrap: () => call<BootstrapData>('bootstrap'),
  updateConfig: (
    changes: Partial<Omit<AppConfig, 'schemaVersion' | 'window' | 'translator'>>
  ) => call<AppConfig>('update_config', { changes }),
  resetConfig: () => call<AppConfig>('reset_config'),

  remotePlayStatus: () => call<RemotePlayStatus>('remote_play_status'),
  remotePlayDevices: () => call<PairedDevice[]>('remote_play_devices'),
  remotePlayForgetDevice: (fingerprint: string) =>
    call<void>('remote_play_forget_device', { fingerprint }),
  remotePlayForgetAllDevices: () =>
    call<void>('remote_play_forget_all_devices'),
  remotePlayStartPairing: () => call<PairingCode>('remote_play_start_pairing'),
  remotePlayStopPairing: () => call<void>('remote_play_stop_pairing'),
  remotePlayDiagnostics: () =>
    call<RemotePlayDiagnostics>('remote_play_diagnostics'),

  listGames: (query: GameListQuery) => call<GamePage>('list_games', { query }),
  getGame: (gameId: string) => call<GameDetail>('get_game', { gameId }),
  getStatistics: () => call<Statistics>('get_statistics'),
  createGame: (input: GameInput) => call<GameDetail>('create_game', { input }),
  scanSteamLibrary: () => call<SteamCandidate[]>('scan_steam_library'),
  updateGame: (gameId: string, input: GameInput) =>
    call<GameDetail>('update_game', { gameId, input }),
  deleteGame: (gameId: string) => call<void>('delete_game', { gameId }),
  setFavorite: (gameId: string, favorite: boolean) =>
    call<void>('set_game_favorite', { gameId, favorite }),
  setHidden: (gameId: string, hidden: boolean) =>
    call<void>('set_game_hidden', { gameId, hidden }),
  refreshInstallSize: (gameId: string) =>
    call<number | null>('refresh_install_size', { gameId }),
  openGameFolder: (gameId: string) =>
    call<void>('open_game_folder', { gameId }),
  clearLibrary: () => call<void>('clear_library'),

  launchGame: (gameId: string) => call<RunningGame>('launch_game', { gameId }),
  waitForGameWindow: (gameId: string) =>
    call<boolean>('wait_for_game_window', { gameId }),
  stopGame: (gameId: string) => call<void>('stop_game', { gameId }),
  listRunningGames: () => call<RunningGame[]>('list_running_games'),

  searchVndb: (query: string) =>
    call<VndbSearchItem[]>('vndb_search', { query }),
  getVndbOverview: (vndbId: string, refresh = false) =>
    call<VndbOverview>('vndb_get_overview', { vndbId, refresh }),
  findWalkthrough: (gameId: string) =>
    call<Walkthrough | null>('find_walkthrough', { gameId }),
  getWalkthroughPage: (url: string) =>
    call<WalkthroughPage>('get_walkthrough_page', { url }),
  translateWalkthrough: (texts: string[], target: string) =>
    call<string[]>('translate_walkthrough', { texts, target }),
  getVndbScreenshots: (vndbId: string, refresh = false) =>
    call<VndbScreenshot[]>('vndb_get_screenshots', { vndbId, refresh }),
  getScreenshotThumbnail: (url: string) =>
    call<string>('vndb_screenshot_thumbnail', { url }),
  getVndbCharacters: (vndbId: string, refresh = false) =>
    call<VndbCharacter[]>('vndb_get_characters', { vndbId, refresh }),
  refreshGameFromVndb: (gameId: string) =>
    call<GameDetail>('refresh_game_from_vndb', { gameId }),
  findGameByVndbId: (vndbId: string) =>
    call<LinkedGame | null>('find_game_by_vndb_id', { vndbId }),

  inspectLibraryPackage: (path: string) =>
    call<PackagePreview>('inspect_library_package', { path }),
  importLibraryPackage: (
    path: string,
    policy: ConflictPolicy,
    onProgress?: (progress: TransferProgress) => void
  ) => {
    const progress = new Channel<TransferProgress>();
    progress.onmessage = onProgress ?? (() => null);
    return call<TransferReport>('import_library_package', {
      path,
      policy,
      progress
    });
  },
  exportLibraryPackage: (
    path: string,
    onProgress?: (progress: TransferProgress) => void
  ) => {
    const progress = new Channel<TransferProgress>();
    progress.onmessage = onProgress ?? (() => null);
    return call<void>('export_library_package', { path, progress });
  },
  copyText: (text: string) => call<void>('copy_text', { text }),
  openExternalUrl: (url: string) => call<void>('open_external_url', { url }),
  openLogsFolder: () => call<void>('open_logs_folder'),
  openScreenshotsFolder: () => call<void>('open_screenshots_folder'),
  checkForUpdate: () => call<AppUpdate | null>('check_for_update'),
  installUpdate: (
    version: string,
    onProgress?: (progress: TransferProgress) => void
  ) => {
    const progress = new Channel<TransferProgress>();
    progress.onmessage = onProgress ?? (() => null);
    return call<void>('install_update', { version, progress });
  },

  translatorStatus: () => call<TranslatorStatus>('translator_status'),
  translatorThreads: () => call<HookThread[]>('translator_threads'),
  translatorHistory: () => call<TranslatorLine[]>('translator_history'),
  getTranslatorConfig: () => call<TranslatorConfig>('get_translator_config'),
  updateTranslatorConfig: (config: TranslatorConfig) =>
    call<TranslatorConfig>('update_translator_config', { config }),
  translatorDefaultPrompts: () =>
    call<DefaultPrompts>('translator_default_prompts'),
  getGameTranslator: (gameId: string) =>
    call<GameTranslatorSettings>('get_game_translator', { gameId }),
  updateGameTranslator: (gameId: string, settings: GameTranslatorSettings) =>
    call<GameTranslatorSettings>('update_game_translator', {
      gameId,
      settings
    }),
  clearGameHooks: (gameId: string) =>
    call<GameTranslatorSettings>('clear_game_hooks', { gameId }),
  overlayFitHeight: (height: number) =>
    call<void>('overlay_fit_height', { height }),
  openTranslatorSettings: (gameId: string | null) =>
    call<void>('open_translator_settings', { gameId }),
  installTranslatorComponents: (
    onProgress?: (progress: TransferProgress) => void
  ) => {
    const progress = new Channel<TransferProgress>();
    progress.onmessage = onProgress ?? (() => null);
    return call<void>('install_translator_components', { progress });
  },
  selectHookThreads: (keys: string[]) =>
    call<void>('select_hook_threads', { keys }),
  insertHookCode: (hookCode: string) =>
    call<void>('insert_hook_code', { hookCode }),
  listAttachCandidates: () => call<AttachCandidate[]>('list_attach_candidates'),
  attachProcess: (pid: number) => call<void>('attach_process', { pid }),
  pickWindowProcess: () => call<number | null>('pick_window_process'),
  cancelWindowPick: () => call<void>('cancel_window_pick'),
  translatorAction: (action: TranslatorAction) =>
    call<void>('translator_action', { action }),
  openTranslatorPanel: (tab: string) =>
    call<void>('open_translator_panel', { tab }),
  setProviderKey: (providerId: string, key: string | null) =>
    call<void>('set_provider_key', { providerId, key }),
  providerKeyStatus: () => call<ProviderKeyStatus[]>('provider_key_status'),
  testProvider: (providerId: string) =>
    call<string>('test_provider', { providerId }),
  importVndbNouns: (gameId: string) =>
    call<NounEntry[]>('import_vndb_nouns', { gameId })
};

export function disposeListeners(...listeners: Promise<UnlistenFn>[]) {
  return () =>
    listeners.forEach((listener) => void listener.then((off) => off()));
}

export interface TranslatorConfigEvent {
  source: string | null;
  config: TranslatorConfig;
}

export interface GameTranslatorEvent {
  source: string | null;
  gameId: string;
  settings: GameTranslatorSettings;
}

export function onTranslatorConfig(
  handler: (event: TranslatorConfigEvent) => void
) {
  return listen<TranslatorConfigEvent>('translator-config', ({ payload }) =>
    handler(payload)
  );
}

export function onGameTranslator(
  handler: (event: GameTranslatorEvent) => void
) {
  return listen<GameTranslatorEvent>('game-translator', ({ payload }) =>
    handler(payload)
  );
}

export function onTranslatorLine(
  handler: (line: TranslatorLine) => void
): Promise<UnlistenFn> {
  return listen<TranslatorLine>('translator-line', ({ payload }) =>
    handler(payload)
  );
}

export function onTranslatorResult(
  handler: (result: ProviderResult) => void
): Promise<UnlistenFn> {
  return listen<ProviderResult>('translator-result', ({ payload }) =>
    handler(payload)
  );
}

export function onTranslatorStatus(
  handler: (status: TranslatorStatus) => void
): Promise<UnlistenFn> {
  return listen<TranslatorStatus>('translator-status', ({ payload }) =>
    handler(payload)
  );
}

export function onTranslatorThreads(
  handler: (threads: HookThread[]) => void
): Promise<UnlistenFn> {
  return listen<HookThread[]>('translator-threads', ({ payload }) =>
    handler(payload)
  );
}

export function onTranslatorAction(
  handler: (action: TranslatorAction) => void
): Promise<UnlistenFn> {
  return listen<TranslatorAction>('translator-action', ({ payload }) =>
    handler(payload)
  );
}

export const dialogs = {
  executable: () =>
    open({
      multiple: false,
      filters: [{ name: 'Windows executable', extensions: ['exe'] }]
    }),
  image: () =>
    open({
      multiple: false,
      filters: [
        {
          name: 'Image',
          extensions: ['png', 'jpg', 'jpeg', 'webp', 'gif', 'bmp']
        }
      ]
    }),
  package: () =>
    open({
      multiple: false,
      filters: [{ name: 'VNexus package', extensions: ['vnxpkg'] }]
    }),
  exportPackage: () =>
    save({
      defaultPath: 'vnexus-library.vnxpkg',
      filters: [{ name: 'VNexus package', extensions: ['vnxpkg'] }]
    })
};

export function onGameSession(
  handler: (event: GameSessionEvent) => void
): Promise<UnlistenFn> {
  return listen<GameSessionEvent>('game-session', ({ payload }) =>
    handler(payload)
  );
}

export function onCoversChanged(
  handler: (payload: null) => void
): Promise<UnlistenFn> {
  return listen<null>('covers-changed', ({ payload }) => handler(payload));
}

export function onScreenshotFailed(
  handler: (error: AppError) => void
): Promise<UnlistenFn> {
  return listen<AppError>('screenshot-failed', ({ payload }) =>
    handler(payload)
  );
}

export function onRemotePlay(
  handler: (status: RemotePlayStatus) => void
): Promise<UnlistenFn> {
  return listen<RemotePlayStatus>('remote-play', ({ payload }) =>
    handler(payload)
  );
}

export function errorMessage(error: unknown): string {
  return error instanceof Error ? error.message : 'Something went wrong';
}
