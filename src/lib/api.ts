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
  LegacyMigrationPreview,
  PackagePreview,
  RunningGame,
  Statistics,
  TransferProgress,
  TransferReport,
  VndbCharacter,
  VndbOverview,
  VndbScreenshot,
  VndbSearchItem,
  Walkthrough,
  WalkthroughPage
} from '@/types/models';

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
  updateConfig: (config: AppConfig) =>
    call<AppConfig>('update_config', { config }),
  resetConfig: () => call<AppConfig>('reset_config'),

  listGames: (query: GameListQuery) => call<GamePage>('list_games', { query }),
  getGame: (gameId: string) => call<GameDetail>('get_game', { gameId }),
  getStatistics: () => call<Statistics>('get_statistics'),
  createGame: (input: GameInput) => call<GameDetail>('create_game', { input }),
  updateGame: (gameId: string, input: GameInput) =>
    call<GameDetail>('update_game', { gameId, input }),
  deleteGame: (gameId: string) => call<void>('delete_game', { gameId }),
  setFavorite: (gameId: string, favorite: boolean) =>
    call<void>('set_game_favorite', { gameId, favorite }),
  refreshInstallSize: (gameId: string) =>
    call<number | null>('refresh_install_size', { gameId }),
  openGameFolder: (gameId: string) =>
    call<void>('open_game_folder', { gameId }),
  clearLibrary: () => call<void>('clear_library'),

  launchGame: (gameId: string) => call<RunningGame>('launch_game', { gameId }),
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
  getVndbScreenshots: (vndbId: string, refresh = false) =>
    call<VndbScreenshot[]>('vndb_get_screenshots', { vndbId, refresh }),
  getScreenshotThumbnail: (url: string) =>
    call<string>('vndb_screenshot_thumbnail', { url }),
  getVndbCharacters: (vndbId: string, refresh = false) =>
    call<VndbCharacter[]>('vndb_get_characters', { vndbId, refresh }),
  refreshGameFromVndb: (gameId: string) =>
    call<GameDetail>('refresh_game_from_vndb', { gameId }),

  detectLegacyLibrary: () =>
    call<LegacyMigrationPreview>('detect_legacy_library'),
  migrateLegacyLibrary: (
    sourceDir?: string,
    onProgress?: (progress: TransferProgress) => void
  ) => {
    const progress = new Channel<TransferProgress>();
    progress.onmessage = onProgress ?? (() => null);
    return call<TransferReport>('migrate_legacy_library', {
      sourceDir,
      progress
    });
  },
  dismissLegacyPrompt: (permanent: boolean) =>
    call<void>('dismiss_legacy_prompt', { permanent }),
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
  openExternalUrl: (url: string) => call<void>('open_external_url', { url })
};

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
  migrationFolder: () => open({ directory: true, multiple: false }),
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

export function errorMessage(error: unknown): string {
  return error instanceof Error ? error.message : 'Something went wrong';
}
