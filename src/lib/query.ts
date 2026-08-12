import { QueryClient } from '@tanstack/react-query';
import { api } from '@/lib/api';
import { coverSources } from '@/lib/covers';
import { preloadImage } from '@/components/RemoteImage';

export const queryClient = new QueryClient({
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
  vndbScreenshots: (id: string) => ['vndb', 'screenshots', id] as const,
  vndbCharacters: (id: string) => ['vndb', 'characters', id] as const
};

export async function prepareGamePage(id: string) {
  const [game] = await Promise.all([
    queryClient.ensureQueryData({
      queryKey: queryKeys.game(id),
      queryFn: () => api.getGame(id)
    }),
    import('@/pages/detail/GameDetailPage')
  ]);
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
  await queryClient.invalidateQueries({ queryKey: queryKeys.library });
  if (gameId)
    await queryClient.invalidateQueries({ queryKey: queryKeys.game(gameId) });
  await queryClient.invalidateQueries({ queryKey: queryKeys.bootstrap });
}
