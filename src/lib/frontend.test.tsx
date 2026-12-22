import {
  InfiniteQueryObserver,
  type InfiniteData
} from '@tanstack/react-query';
import { renderToStaticMarkup } from 'react-dom/server';
import { describe, expect, it, vi } from 'vitest';

import { VndbText } from '@/components/VndbText';
import { plainVndbText } from '@/components/VndbText';
import { api } from '@/lib/api';
import {
  formatBytes,
  formatDate,
  formatPlaytime,
  formatReleaseDate,
  formatSessionDuration
} from '@/lib/format';
import { describeError } from '@/lib/log';
import {
  applyFavorite,
  applyGameDeleted,
  applyGameSessionEvent,
  queryClient,
  queryKeys,
  reconcileRunningGames,
  setGameHidden
} from '@/lib/query';
import { withMinimumDuration } from '@/lib/utils';
import { useUiStore } from '@/stores/ui-store';
import type {
  AppConfig,
  BootstrapData,
  GameListItem,
  GamePage
} from '@/types/models';

function listItem(id: string): GameListItem {
  return {
    id,
    vndbId: null,
    title: id,
    alternateTitle: null,
    developer: '',
    tags: [],
    cover320: null,
    cover640: null,
    playtimeSeconds: 0,
    lastPlayedAt: null,
    favorite: false,
    hidden: false,
    executableConfigured: true,
    steam: false,
    running: false
  };
}

describe('frontend trust-boundary helpers', () => {
  it('formats persisted counters without losing units', () => {
    expect(formatPlaytime(3_661)).toBe('1h 1m');
    expect(formatBytes(1_073_741_824)).toBe('1.00 GB');
    expect(formatReleaseDate('2009-10-15')).toBe('15 Oct, 2009');
    expect(formatReleaseDate('2026-04')).toBe('Apr, 2026');
    expect(formatReleaseDate('2026')).toBe('2026');
    expect(formatSessionDuration(-5)).toBe('0:00');
    expect(formatSessionDuration(65)).toBe('1:05');
    expect(formatSessionDuration(3_661)).toBe('1:01:01');
    const now = new Date(2026, 8, 28, 0, 30);
    expect(formatDate(new Date(2026, 8, 28, 0, 5).getTime(), now)).toBe(
      'Today'
    );
    expect(formatDate(new Date(2026, 8, 27, 23, 0).getTime(), now)).toBe(
      'Yesterday'
    );
    expect(formatDate(new Date(2026, 8, 26, 12).getTime(), now)).toBe(
      '26 Sep, 2026'
    );
  });

  it('describes logged errors with their backend code when present', () => {
    const backend = Object.assign(new Error('Game was not found'), {
      code: 'not_found'
    });
    expect(describeError(backend)).toBe('[not_found] Game was not found');
    expect(describeError(new TypeError('boom'))).toContain('TypeError: boom');
    expect(describeError('plain')).toBe('plain');
    expect(describeError({ reason: 1 })).toBe('{"reason":1}');
    expect(describeError(Symbol('x'))).toBe('Symbol(x)');
  });

  it('renders supported VNDB markup without activating unsafe links', () => {
    const html = renderToStaticMarkup(
      <VndbText>[b]Title[/b] [url=javascript:alert(1)]unsafe[/url]</VndbText>
    );
    expect(html).toContain('<strong>Title</strong>');
    expect(html).not.toContain('javascript:');
    expect(plainVndbText('[b]Title[/b] [spoiler]secret[/spoiler]')).toBe(
      'Title secret'
    );
  });

  it('applies favorites in place without resetting the library scroll', () => {
    const allKey = [...queryKeys.library, '', 'all', 'title', 'asc'];
    const favoritesKey = [...queryKeys.library, '', 'favorite', 'title', 'asc'];
    queryClient.clear();
    const loaded: InfiniteData<GamePage> = {
      pages: [
        { items: [listItem('first')], nextCursor: 'next', filteredCount: 2 },
        { items: [listItem('target')], nextCursor: null, filteredCount: 2 }
      ],
      pageParams: [undefined, 'next']
    };
    queryClient.setQueryData(allKey, loaded);
    queryClient.setQueryData(favoritesKey, loaded);
    const { scrollReset } = useUiStore.getState();

    applyFavorite('target', true);

    const library = queryClient.getQueryData<InfiniteData<GamePage>>(allKey);
    expect(library?.pages).toHaveLength(2);
    expect(library?.pages[0]).toBe(loaded.pages[0]);
    expect(library?.pages[1].items[0].favorite).toBe(true);
    expect(useUiStore.getState().scrollReset).toBe(scrollReset);
    expect(queryClient.getQueryState(allKey)?.isInvalidated).toBe(false);
    expect(queryClient.getQueryState(favoritesKey)?.isInvalidated).toBe(true);
  });

  it('removes deleted games in place without resetting the library scroll', () => {
    const allKey = [...queryKeys.library, '', 'all', 'title', 'asc'];
    queryClient.clear();
    queryClient.setQueryData<InfiniteData<GamePage>>(allKey, {
      pages: [
        { items: [listItem('first')], nextCursor: 'next', filteredCount: 3 },
        {
          items: [listItem('target'), listItem('last')],
          nextCursor: null,
          filteredCount: null
        }
      ],
      pageParams: [undefined, 'next']
    });
    const { scrollReset } = useUiStore.getState();

    applyGameDeleted('target');

    const library = queryClient.getQueryData<InfiniteData<GamePage>>(allKey);
    expect(library?.pages).toHaveLength(2);
    expect(library?.pages[0].filteredCount).toBe(2);
    expect(library?.pages[1].items.map((game) => game.id)).toEqual(['last']);
    expect(useUiStore.getState().scrollReset).toBe(scrollReset);
  });

  it.each([
    [true, 'steam', 'hidden'],
    [false, 'hidden', 'all']
  ] as const)(
    'evicts the game from the source filter when hidden becomes %s',
    async (hidden, source, destination) => {
      const sourceKey = [...queryKeys.library, '', source, 'title', 'asc'];
      const destinationKey = [
        ...queryKeys.library,
        '',
        destination,
        'title',
        'asc'
      ];
      queryClient.clear();
      queryClient.setQueryData<InfiniteData<GamePage>>(sourceKey, {
        pages: [
          { items: [listItem('target')], nextCursor: null, filteredCount: 1 }
        ],
        pageParams: [undefined]
      });
      queryClient.setQueryData<InfiniteData<GamePage>>(destinationKey, {
        pages: [{ items: [], nextCursor: null, filteredCount: 0 }],
        pageParams: [undefined]
      });
      const save = vi.spyOn(api, 'setHidden').mockResolvedValue();
      try {
        await setGameHidden('target', hidden);
        expect(save).toHaveBeenCalledWith('target', hidden);
        expect(
          queryClient.getQueryData<InfiniteData<GamePage>>(sourceKey)?.pages[0]
        ).toEqual({ items: [], nextCursor: null, filteredCount: 0 });
        expect(queryClient.getQueryState(destinationKey)?.isInvalidated).toBe(
          true
        );
      } finally {
        save.mockRestore();
      }
    }
  );

  it('patches checkpoint caches without rebuilding unaffected games', async () => {
    const target = listItem('target');
    const untouched = listItem('untouched');
    const libraryKey = [...queryKeys.library, '', 'all', 'title', 'asc'];
    queryClient.clear();
    useUiStore.setState({ running: {} });
    queryClient.setQueryData<InfiniteData<GamePage>>(libraryKey, {
      pages: [
        {
          items: [target, untouched],
          nextCursor: null,
          filteredCount: 2
        }
      ],
      pageParams: [undefined]
    });
    queryClient.setQueryData<BootstrapData>(queryKeys.bootstrap, {
      appVersion: 'test',
      config: {
        schemaVersion: 1,
        discordRpc: false,
        discordButtons: true,
        vndbContent: {
          explicit: 'safe',
          violence: 'safe',
          filtered: 'hide',
          spoiler: 'none'
        },
        libraryView: {
          mode: 'grid',
          gridSize: 150,
          sort: 'title',
          direction: 'asc',
          filter: 'all'
        },
        window: {
          x: null,
          y: null,
          width: 1280,
          height: 720,
          maximized: false
        },
        showFpsCounter: false,
        translator: {} as AppConfig['translator'],
        startup: 'off',
        closeToTray: true,
        onGameLaunch: 'none',
        checkUpdates: true,
        idleDetection: false,
        screenshotHotkey: 'Shift+F11',
        remotePlay: {
          enabled: false,
          audio: true,
          quality: 'medium',
          fps: 60,
          hardwareEncoder: true,
          inputMode: 'sendInput',
          discovery: true,
          allowKeyboard: true,
          allowSystemKeys: false,
          port: 48010,
          serverName: null
        }
      },
      stats: { gameCount: 2, totalPlaytimeSeconds: 0 },
      runningGames: [],
      configWarning: null
    });

    await applyGameSessionEvent({
      type: 'started',
      running: {
        gameId: 'target',
        title: 'target',
        pid: 1,
        startedAt: 1,
        totalPlaytimeSeconds: 0
      }
    });
    await applyGameSessionEvent({
      type: 'checkpoint',
      gameId: 'target',
      sessionSeconds: 60,
      totalPlaytimeSeconds: 60,
      lastPlayedAt: 2
    });

    const cached = queryClient.getQueryData<InfiniteData<GamePage>>(libraryKey);
    expect(cached?.pages[0].items[0]).toMatchObject({
      running: true,
      playtimeSeconds: 60,
      lastPlayedAt: 2
    });
    expect(cached?.pages[0].items[1]).toBe(untouched);
    expect(
      queryClient.getQueryData<BootstrapData>(queryKeys.bootstrap)?.stats
        .totalPlaytimeSeconds
    ).toBe(60);

    reconcileRunningGames([]);
    expect(useUiStore.getState().running).toEqual({});
    expect(
      queryClient.getQueryData<InfiniteData<GamePage>>(libraryKey)?.pages[0]
        .items[0].running
    ).toBe(false);
  });

  it.each(['active', 'inactive'])(
    'refreshes the %s Last Played order after the game exits',
    async (state) => {
      const earlier = { ...listItem('earlier'), lastPlayedAt: 10 };
      const played = {
        ...listItem('played'),
        lastPlayedAt: 20,
        playtimeSeconds: 5
      };
      const libraryKey = [
        ...queryKeys.library,
        '',
        'all',
        'lastPlayed',
        'desc'
      ];
      const titleKey = [...queryKeys.library, '', 'all', 'title', 'asc'];
      const fetchPage = vi.fn(async (): Promise<GamePage> => ({
        items: [played, earlier],
        nextCursor: 'fresh',
        filteredCount: 2
      }));
      queryClient.clear();
      useUiStore.setState({ running: {} });
      queryClient.setQueryData<InfiniteData<GamePage>>(libraryKey, {
        pages: [
          { items: [earlier], nextCursor: 'old', filteredCount: 2 },
          { items: [listItem('played')], nextCursor: null, filteredCount: null }
        ],
        pageParams: [undefined, 'old']
      });
      queryClient.setQueryData<InfiniteData<GamePage>>(titleKey, {
        pages: [
          { items: [earlier, played], nextCursor: null, filteredCount: 2 }
        ],
        pageParams: [undefined]
      });
      const observer = new InfiniteQueryObserver(queryClient, {
        queryKey: libraryKey,
        queryFn: fetchPage,
        initialPageParam: undefined as string | undefined,
        getNextPageParam: (page: GamePage) => page.nextCursor ?? undefined
      });
      const unsubscribe =
        state === 'active' ? observer.subscribe(() => {}) : undefined;

      try {
        await applyGameSessionEvent({
          type: 'stopped',
          gameId: played.id,
          sessionSeconds: 5,
          totalPlaytimeSeconds: 5,
          lastPlayedAt: 20,
          reason: 'exited'
        });
        if (state === 'inactive') {
          expect(fetchPage).not.toHaveBeenCalled();
          expect(queryClient.getQueryState(libraryKey)?.isInvalidated).toBe(
            true
          );
          applyFavorite(played.id, true);
          expect(queryClient.getQueryState(libraryKey)?.isInvalidated).toBe(
            true
          );
          const remount = observer.subscribe(() => {});
          try {
            await vi.waitFor(() =>
              expect(
                observer.getCurrentResult().data?.pages[0].items[0].id
              ).toBe(played.id)
            );
          } finally {
            remount();
          }
        }
        expect(fetchPage).toHaveBeenCalledTimes(1);
        const data =
          queryClient.getQueryData<InfiniteData<GamePage>>(libraryKey);
        expect(data?.pages).toHaveLength(1);
        expect(data?.pages[0].items.map((game) => game.id)).toEqual([
          played.id,
          earlier.id
        ]);
        expect(queryClient.getQueryState(titleKey)?.isInvalidated).toBe(false);
      } finally {
        unsubscribe?.();
        queryClient.clear();
      }
    }
  );
});

describe('withMinimumDuration', () => {
  it('holds both results and failures until the minimum elapses', async () => {
    vi.useFakeTimers();
    let settled = false;
    const done = withMinimumDuration(Promise.reject(new Error('boom')), 500)
      .catch((error: Error) => error.message)
      .finally(() => {
        settled = true;
      });
    await vi.advanceTimersByTimeAsync(499);
    expect(settled).toBe(false);
    await vi.advanceTimersByTimeAsync(1);
    expect(await done).toBe('boom');
    vi.useRealTimers();
  });
});
