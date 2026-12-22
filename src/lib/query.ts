import {
  MutationCache,
  QueryCache,
  QueryClient,
  queryOptions,
  type InfiniteData
} from '@tanstack/react-query';
import { toast } from 'sonner';

import { api } from '@/lib/api';
import { coverSources } from '@/lib/covers';
import { preloadImage } from '@/lib/image-cache';
import { logToFile } from '@/lib/log';
import { useUiStore } from '@/stores/ui-store';
import type {
  BootstrapData,
  GameDetail,
  GameListItem,
  GamePage,
  GameSessionEvent,
  RunningGame
} from '@/types/models';

export const queryClient = new QueryClient({
  queryCache: new QueryCache({
    onError: (error, query) =>
      logToFile('warn', `Query ${JSON.stringify(query.queryKey)} failed`, error)
  }),
  mutationCache: new MutationCache({
    onError: (error) => logToFile('warn', 'Action failed', error)
  }),
  defaultOptions: {
    queries: { staleTime: 30_000, retry: 1, refetchOnWindowFocus: false },
    mutations: { retry: false }
  }
});

export const queryKeys = {
  bootstrap: ['bootstrap'] as const,
  library: ['library'] as const,
  game: (id: string) => ['game', id] as const,
  running: ['running-games'] as const,
  vndbOverview: (id: string) => ['vndb', 'overview', id] as const,
  walkthrough: (id: string, titles: (string | null)[]) =>
    ['walkthrough', id, ...titles] as const,
  walkthroughPage: (url: string) => ['walkthrough-page', url] as const,
  walkthroughTranslation: (url: string, target: string, updatedAt: number) =>
    ['walkthrough-translation', url, target, updatedAt] as const,
  vndbScreenshots: (id: string) => ['vndb', 'screenshots', id] as const,
  screenshotThumbnail: (url: string) => ['screenshot-thumbnail', url] as const,
  vndbCharacters: (id: string) => ['vndb', 'characters', id] as const,
  statistics: ['statistics'] as const,
  remotePlayDevices: ['remote-play-devices'] as const,
  remotePlayStatus: ['remote-play-status'] as const
};

export const bootstrapQueryOptions = queryOptions({
  queryKey: queryKeys.bootstrap,
  queryFn: api.bootstrap,
  staleTime: Infinity
});

export async function prepareGamePage(id: string) {
  const game = await queryClient.ensureQueryData({
    queryKey: queryKeys.game(id),
    queryFn: () => api.getGame(id)
  });
  const sources = coverSources(game.cover320, game.cover640);
  await Promise.all(
    [
      ...new Set(
        [sources.src, sources.large].filter((source): source is string =>
          Boolean(source)
        )
      )
    ].map((source) => preloadImage(source))
  );
}

export async function refreshGameQueries(gameId?: string) {
  useUiStore.setState((state) => ({
    scroll: { grid: 0, list: 0 },
    scrollReset: state.scrollReset + 1
  }));
  queryClient.setQueriesData<InfiniteData<GamePage>>(
    { queryKey: queryKeys.library },
    (data) =>
      data && data.pages.length > 1
        ? {
            pages: data.pages.slice(0, 1),
            pageParams: data.pageParams.slice(0, 1)
          }
        : data
  );
  await queryClient.invalidateQueries({ queryKey: queryKeys.library });
  if (gameId)
    await queryClient.invalidateQueries({ queryKey: queryKeys.game(gameId) });
  await queryClient.invalidateQueries({ queryKey: queryKeys.bootstrap });
  await queryClient.invalidateQueries({ queryKey: queryKeys.statistics });
}

export function refreshCovers() {
  void queryClient.invalidateQueries({ queryKey: queryKeys.library });
  void queryClient.invalidateQueries({ queryKey: ['game'] });
}

function removeFromLibraryQueries(gameId: string, hidden?: boolean) {
  queryClient.setQueriesData<InfiniteData<GamePage>>(
    {
      queryKey: queryKeys.library,
      predicate: (query) =>
        hidden === undefined || (query.queryKey[2] === 'hidden') !== hidden
    },
    (data) =>
      data?.pages.some((page) => page.items.some((game) => game.id === gameId))
        ? {
            ...data,
            pages: data.pages.map((page) => ({
              ...page,
              items: page.items.filter((game) => game.id !== gameId),
              filteredCount:
                page.filteredCount === null ? null : page.filteredCount - 1
            }))
          }
        : undefined
  );
}

export async function setGameHidden(gameId: string, hidden: boolean) {
  await api.setHidden(gameId, hidden);
  const library = { queryKey: queryKeys.library };
  const statistics = { queryKey: queryKeys.statistics };
  await Promise.all([
    queryClient.cancelQueries(library),
    queryClient.cancelQueries(statistics)
  ]);
  removeFromLibraryQueries(gameId, hidden);
  queryClient.setQueryData<GameDetail>(queryKeys.game(gameId), (game) =>
    game ? { ...game, hidden } : undefined
  );
  queryClient.removeQueries({ ...statistics, type: 'inactive' });
  await Promise.all([
    queryClient.invalidateQueries(library),
    queryClient.invalidateQueries(statistics)
  ]);
}

export function applyGameDeleted(gameId: string) {
  removeFromLibraryQueries(gameId);
  queryClient.removeQueries({ queryKey: ['screenshot-thumbnail'] });
  void queryClient.invalidateQueries({
    queryKey: queryKeys.library,
    refetchType: 'none'
  });
  void queryClient.invalidateQueries({ queryKey: queryKeys.bootstrap });
  void queryClient.invalidateQueries({ queryKey: queryKeys.statistics });
}

type CachedGameValues = Partial<
  Pick<
    GameListItem,
    'running' | 'playtimeSeconds' | 'lastPlayedAt' | 'favorite'
  >
>;

function patchGame<T extends GameListItem | GameDetail>(
  game: T,
  gameId: string,
  values: CachedGameValues
) {
  if (game.id !== gameId) return game;
  const changed = Object.entries(values).some(
    ([key, value]) => game[key as keyof T] !== value
  );
  return changed ? ({ ...game, ...values } as T) : game;
}

function patchCachedGame(gameId: string, values: CachedGameValues) {
  queryClient.setQueriesData<InfiniteData<GamePage>>(
    {
      queryKey: queryKeys.library,
      // A cache write marks the query fresh, even when its order still needs a refetch.
      predicate: (query) => !query.state.isInvalidated
    },
    (data) => {
      if (!data) return;
      let changed = false;
      const pages = data.pages.map((page) => {
        const index = page.items.findIndex((game) => game.id === gameId);
        if (index < 0) return page;
        const current = page.items[index];
        const next = patchGame(current, gameId, values);
        if (next === current) return page;
        changed = true;
        const items = page.items.slice();
        items[index] = next;
        return { ...page, items };
      });
      return changed ? { ...data, pages } : undefined;
    }
  );
  queryClient.setQueryData<GameDetail>(queryKeys.game(gameId), (game) =>
    game ? patchGame(game, gameId, values) : game
  );
}

export function applyFavorite(gameId: string, favorite: boolean) {
  patchCachedGame(gameId, { favorite });
  void queryClient.invalidateQueries({
    queryKey: queryKeys.library,
    predicate: (query) => query.queryKey[2] === 'favorite'
  });
}

export function reconcileRunningGames(games: RunningGame[]) {
  const current = useUiStore.getState().running;
  const next = Object.fromEntries(games.map((game) => [game.gameId, game]));
  const changedIds = new Set([
    ...Object.keys(current).filter((id) => !next[id]),
    ...Object.keys(next).filter((id) => !current[id])
  ]);
  if (changedIds.size === 0) return;
  useUiStore.getState().setRunningGames(games);
  for (const id of changedIds)
    patchCachedGame(id, next[id] ? { running: true } : { running: false });
  queryClient.setQueryData<BootstrapData>(queryKeys.bootstrap, (bootstrap) =>
    bootstrap ? { ...bootstrap, runningGames: games } : bootstrap
  );
}

function runningAfterEvent(
  event: Exclude<GameSessionEvent, { type: 'error' }>,
  current?: RunningGame
) {
  if (event.type === 'started') return event.running;
  if (event.type === 'stopped') return;
  return current
    ? { ...current, totalPlaytimeSeconds: event.totalPlaytimeSeconds }
    : undefined;
}

function updateSessionCaches(
  event: Exclude<GameSessionEvent, { type: 'error' }>,
  optimistic: boolean
) {
  const gameId = event.type === 'started' ? event.running.gameId : event.gameId;
  const current = useUiStore.getState().running[gameId];
  const nextRunning = runningAfterEvent(event, current);
  const previousTotal =
    current?.totalPlaytimeSeconds ??
    (event.type === 'started' ? event.running.totalPlaytimeSeconds : 0);
  const nextTotal =
    event.type === 'started'
      ? event.running.totalPlaytimeSeconds
      : event.totalPlaytimeSeconds;
  const delta = nextTotal > previousTotal ? nextTotal - previousTotal : 0;

  useUiStore.setState((state) => {
    const running = { ...state.running };
    if (nextRunning) running[gameId] = nextRunning;
    else delete running[gameId];
    return { running };
  });

  const values =
    event.type === 'started'
      ? { running: true }
      : optimistic
        ? {
            running: event.type !== 'stopped',
            playtimeSeconds: event.totalPlaytimeSeconds,
            lastPlayedAt: event.lastPlayedAt
          }
        : { running: false };
  patchCachedGame(gameId, values);

  queryClient.setQueryData<BootstrapData>(queryKeys.bootstrap, (bootstrap) => {
    if (!bootstrap) return bootstrap;
    const runningGames = nextRunning
      ? [
          ...bootstrap.runningGames.filter((game) => game.gameId !== gameId),
          nextRunning
        ]
      : bootstrap.runningGames.filter((game) => game.gameId !== gameId);
    return {
      ...bootstrap,
      runningGames,
      stats:
        optimistic && delta > 0
          ? {
              ...bootstrap.stats,
              totalPlaytimeSeconds: bootstrap.stats.totalPlaytimeSeconds + delta
            }
          : bootstrap.stats
    };
  });
}

function libraryQueryNeedsSessionRefresh(query: {
  queryKey: readonly unknown[];
}) {
  const filter = query.queryKey[2];
  const sort = query.queryKey[3];
  return (
    filter === 'recent' ||
    filter === 'highPlaytime' ||
    sort === 'lastPlayed' ||
    sort === 'playtime'
  );
}

async function refreshStoppedGame(
  event: Extract<GameSessionEvent, { type: 'stopped' }>
) {
  const force = event.reason === 'persist_failed';
  const filters = {
    queryKey: queryKeys.library,
    predicate: force ? undefined : libraryQueryNeedsSessionRefresh
  };
  // An in-flight page from before the session ended must not overwrite the new order.
  void queryClient.cancelQueries(filters);
  updateSessionCaches(event, !force);
  if (
    force ||
    queryClient.getQueryCache().findAll({ ...filters, type: 'active' }).length >
      0
  ) {
    useUiStore.setState((state) => ({
      scroll: { grid: 0, list: 0 },
      scrollReset: state.scrollReset + 1
    }));
  }
  queryClient.setQueriesData<InfiniteData<GamePage>>(filters, (data) =>
    data && data.pages.length > 1
      ? {
          pages: data.pages.slice(0, 1),
          pageParams: data.pageParams.slice(0, 1)
        }
      : undefined
  );
  await Promise.all([
    queryClient.invalidateQueries(filters),
    force
      ? queryClient.invalidateQueries({
          queryKey: queryKeys.game(event.gameId)
        })
      : Promise.resolve()
  ]);
}

export async function applyGameSessionEvent(event: GameSessionEvent) {
  if (event.type === 'error') {
    toast.error(event.message);
    return;
  }
  const refresh =
    event.type === 'stopped' ? refreshStoppedGame(event) : undefined;
  if (event.type !== 'stopped') updateSessionCaches(event, true);
  if (event.type !== 'started')
    void queryClient.invalidateQueries({ queryKey: queryKeys.statistics });
  await refresh;
}
