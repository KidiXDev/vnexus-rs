import type { Page } from '@playwright/test';
import type {
  AppConfig,
  GameDetail,
  GameInput,
  GameSessionEvent,
  RunningGame,
  VndbOverview
} from '../../src/types/models';

const game = (id: string, title: string): GameDetail => ({
  id,
  vndbId: id === 'moon' ? 'v17' : null,
  title,
  alternateTitle: null,
  developer: 'Mock Studio',
  description: 'A [b]local-first[/b] visual novel.',
  releaseDate: '2025-06-01',
  executablePath: `C:\\Games\\${title}\\game.exe`,
  launchArguments: [],
  launchInJapanese: false,
  customTags: ['Visual Novel'],
  remoteTags: ['Romance'],
  platforms: ['win'],
  rating: 8.2,
  coverSource: null,
  coverProvenance: 'none',
  coverOriginal: null,
  cover320: null,
  cover640: null,
  favorite: false,
  discordDisabled: false,
  discordHideCover: false,
  playtimeSeconds: id === 'moon' ? 7_200 : 0,
  lastPlayedAt: id === 'moon' ? 1_751_000_000 : null,
  dateAddedAt: 1_750_000_000,
  updatedAt: 1_750_000_000,
  installSizeBytes: 1_073_741_824,
  running: false
});

export const mockGames = [
  game('moon', 'Moonlit Promise'),
  game('garden', 'Garden of Echoes'),
  game('winter', 'Winter Signal'),
  game('letter', 'A Letter Beyond')
];

export function makeMockGames(count: number): GameDetail[] {
  return Array.from({ length: count }, (_, index) => {
    const suffix = index.toString().padStart(5, '0');
    return {
      ...game(`game-${suffix}`, `Visual Novel ${suffix}`),
      dateAddedAt: 1_750_000_000 + index,
      playtimeSeconds: index * 60
    };
  });
}

const config: AppConfig = {
  schemaVersion: 1,
  discordRpc: true,
  vndbContent: {
    explicit: 'explicit',
    violence: 'mild',
    filtered: 'show',
    spoiler: 'none'
  },
  libraryView: {
    mode: 'grid',
    gridSize: 150,
    sort: 'lastPlayed',
    direction: 'desc',
    filter: 'all'
  },
  window: { x: null, y: null, width: 1280, height: 720, maximized: false },
  legacyPromptDismissed: null
};

const overview: VndbOverview = {
  vndbId: 'v999',
  title: 'Mock VNDB Novel',
  alternateTitle: 'Mock no Shousetsu',
  description: 'A [b]VNDB-linked[/b] story.',
  released: '2026-04',
  rating: 8.5,
  developers: ['Studio One', 'Studio Two'],
  platforms: ['win'],
  tags: ['Drama'],
  image: null,
  externalLinks: []
};

export async function installTauriMock(
  page: Page,
  games: GameDetail[] = mockGames
) {
  await page.addInitScript(
    ({
      games: seedGames,
      initialConfig,
      vndbOverview
    }: {
      games: GameDetail[];
      initialConfig: AppConfig;
      vndbOverview: VndbOverview;
    }) => {
      const callbacks: Record<number, (payload: unknown) => void> = {};
      const eventListeners: Record<string, number[]> = {};
      let callbackId = 0;
      let currentConfig = initialConfig;
      const library = [...seedGames];
      const running = new Map<string, RunningGame>();
      const testStats = { listCalls: 0 };
      const browserWindow = window as typeof window & {
        __TAURI_INTERNALS__: {
          metadata: {
            currentWindow: { label: string };
            currentWebview: { windowLabel: string; label: string };
          };
          invoke: (
            command: string,
            args?: Record<string, unknown>
          ) => Promise<unknown>;
          transformCallback: (callback: (payload: unknown) => void) => number;
          unregisterCallback: (id: number) => void;
          convertFileSrc: (path: string, protocol?: string) => string;
        };
        __TAURI_EVENT_PLUGIN_INTERNALS__: {
          unregisterListener: (event: string, id: number) => void;
        };
        vnexusTestStats: typeof testStats;
        vnexusEmitSession: (payload: unknown) => void;
      };

      const detailFromInput = (input: GameInput): GameDetail => ({
        id: 'new-game',
        vndbId: input.vndbId,
        title: input.title,
        alternateTitle: input.alternateTitle,
        developer: input.developer,
        description: input.description,
        releaseDate: input.releaseDate,
        executablePath: input.executablePath,
        launchArguments: input.launchArguments,
        launchInJapanese: input.launchInJapanese,
        customTags: input.customTags,
        remoteTags: input.vndbId ? vndbOverview.tags : [],
        platforms: input.vndbId ? vndbOverview.platforms : [],
        rating: input.vndbId ? vndbOverview.rating : null,
        coverSource: input.coverSource,
        coverProvenance: input.vndbId
          ? 'vndb'
          : input.coverSource
            ? 'custom'
            : 'none',
        coverOriginal: null,
        cover320: null,
        cover640: null,
        favorite: false,
        discordDisabled: input.discordDisabled,
        discordHideCover: input.discordHideCover,
        playtimeSeconds: 0,
        lastPlayedAt: null,
        dateAddedAt: 1_760_000_000,
        updatedAt: 1_760_000_000,
        installSizeBytes: null,
        running: false
      });

      browserWindow.__TAURI_EVENT_PLUGIN_INTERNALS__ = {
        unregisterListener(event, id) {
          eventListeners[event] = (eventListeners[event] ?? []).filter(
            (listener) => listener !== id
          );
        }
      };
      browserWindow.vnexusTestStats = testStats;
      browserWindow.vnexusEmitSession = (payload) => {
        const event = payload as GameSessionEvent;
        if (event.type === 'started') running.set(event.running.gameId, event.running);
        if (event.type === 'stopped') running.delete(event.gameId);
        for (const id of eventListeners['game-session'] ?? [])
          callbacks[id]?.({ event: 'game-session', id, payload });
      };
      browserWindow.__TAURI_INTERNALS__ = {
        metadata: {
          currentWindow: { label: 'main' },
          currentWebview: { windowLabel: 'main', label: 'main' }
        },
        transformCallback(callback) {
          const id = ++callbackId;
          callbacks[id] = callback;
          return id;
        },
        unregisterCallback(id) {
          delete callbacks[id];
        },
        convertFileSrc(path, protocol = 'asset') {
          return `http://${protocol}.localhost/${encodeURIComponent(path)}`;
        },
        async invoke(command, args = {}) {
          if (command === 'plugin:event|listen') {
            const event = String(args.event);
            const handler = Number(args.handler);
            eventListeners[event] = [...(eventListeners[event] ?? []), handler];
            return handler;
          }
          if (
            command === 'plugin:event|unlisten' ||
            command.startsWith('plugin:window|')
          )
            return null;
          if (command === 'bootstrap')
            return {
              appVersion: '0.1.0-test',
              config: currentConfig,
              stats: { gameCount: library.length, totalPlaytimeSeconds: 7_200 },
              runningGames: [],
              legacyMigration: {
                detected: false,
                source: null,
                gameCount: null,
                completed: false,
                dismissed: false,
                error: null
              },
              configWarning: null
            };
          if (command === 'list_running_games') return [...running.values()];
          if (command === 'update_config') {
            currentConfig = args.config as AppConfig;
            return currentConfig;
          }
          if (command === 'reset_config') {
            currentConfig = initialConfig;
            return currentConfig;
          }
          if (command === 'list_games') {
            testStats.listCalls += 1;
            const query = args.query as {
              cursor?: string;
              limit: number;
              search: string;
            };
            const search = query.search.toLowerCase();
            const filtered = library.filter((item) =>
              `${item.title} ${item.developer} ${item.customTags.join(' ')}`
                .toLowerCase()
                .includes(search)
            );
            const offset = Number(query.cursor ?? 0);
            const end = Math.min(offset + query.limit, filtered.length);
            const items = filtered.slice(offset, end).map((item) => ({
              id: item.id,
              vndbId: item.vndbId,
              title: item.title,
              alternateTitle: item.alternateTitle,
              developer: item.developer,
              tags: [...item.customTags, ...item.remoteTags],
              cover320: item.cover320,
              cover640: item.cover640,
              playtimeSeconds: item.playtimeSeconds,
              lastPlayedAt: item.lastPlayedAt,
              favorite: item.favorite,
              executableConfigured: Boolean(item.executablePath),
              running: item.running
            }));
            return {
              items,
              nextCursor: end < filtered.length ? String(end) : null,
              filteredCount: offset === 0 ? filtered.length : null
            };
          }
          if (command === 'get_game')
            return library.find((item) => item.id === args.gameId) ?? null;
          if (command === 'create_game') {
            const created = detailFromInput(args.input as GameInput);
            library.push(created);
            return created;
          }
          if (command === 'vndb_search')
            return [
              {
                vndbId: 'v999',
                title: vndbOverview.title,
                alternateTitle: vndbOverview.alternateTitle,
                released: vndbOverview.released,
                rating: vndbOverview.rating,
                developers: vndbOverview.developers,
                image: null
              }
            ];
          if (command === 'vndb_get_overview') return vndbOverview;
          if (
            command === 'vndb_get_screenshots' ||
            command === 'vndb_get_characters'
          )
            return [];
          if (command === 'detect_legacy_library')
            return {
              detected: false,
              source: null,
              gameCount: null,
              completed: false,
              dismissed: false,
              error: null
            };
          if (
            command === 'set_game_favorite' ||
            command === 'open_game_folder' ||
            command === 'delete_game' ||
            command === 'dismiss_legacy_prompt'
          )
            return null;
          throw new Error(`Unhandled mock command: ${command}`);
        }
      };
    },
    { games, initialConfig: config, vndbOverview: overview }
  );
}
