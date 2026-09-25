import {
  keepPreviousData,
  useInfiniteQuery,
  useMutation
} from '@tanstack/react-query';
import { useVirtualizer } from '@tanstack/react-virtual';
import { Filter, Loader2, Search, X } from 'lucide-react';
import { memo, useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { useNavigate } from 'react-router';
import { usePageTransition } from '@/components/AppShell';
import { ConfirmDialog } from '@/components/Modal';
import { ErrorState, LoadingState } from '@/components/Page';
import { Button } from '@/components/ui/button';
import { api, errorMessage } from '@/lib/api';
import { queryKeys, refreshGameQueries } from '@/lib/query';
import { prepareGamePage } from '@/lib/query';
import { useUiStore } from '@/stores/ui-store';
import { useModal } from '@/hooks/use-modal';
import type { GameListItem, LibraryViewConfig } from '@/types/models';
import { GameCard } from './GameCard';
import { GameListRow } from './GameListRow';
import type { GameActionHandlers } from './GameActions';

function useResizeWidth(ref: React.RefObject<HTMLDivElement | null>) {
  const [width, setWidth] = useState(0);
  useEffect(() => {
    const element = ref.current;
    if (!element) return;
    const observer = new ResizeObserver(([entry]) =>
      setWidth(entry.contentRect.width)
    );
    observer.observe(element);
    setWidth(element.clientWidth);
    return () => observer.disconnect();
  }, [ref]);
  return width;
}

function useScrollRestoration(
  mode: 'grid' | 'list',
  signature: string
) {
  const parent = useRef<HTMLDivElement>(null);
  const reset = useUiStore((state) => state.scrollReset);
  const offset = useRef(useUiStore.getState().scroll[mode]);
  const previousSignature = useRef(signature);
  const previousReset = useRef(reset);

  useEffect(() => {
    const element = parent.current;
    if (!element) return;
    const sameQuery =
      previousSignature.current === signature && previousReset.current === reset;
    element.scrollTop = sameQuery ? offset.current : 0;
    if (!sameQuery) offset.current = 0;
    previousSignature.current = signature;
    previousReset.current = reset;
  }, [mode, reset, signature]);

  useEffect(
    () => () => {
      useUiStore.setState((state) => ({
        scroll: { ...state.scroll, [mode]: offset.current }
      }));
    },
    [mode]
  );

  const onScroll = useCallback((event: React.UIEvent<HTMLDivElement>) => {
    offset.current = event.currentTarget.scrollTop;
  }, []);
  return { parent, onScroll, reset };
}

// oxlint-disable-next-line max-lines-per-function -- Virtualizer measurement and paging are one lifecycle.
function GridBrowser({
  games,
  view,
  signature,
  hasNext,
  fetchingNext,
  fetchNext,
  handlers
}: {
  games: GameListItem[];
  view: LibraryViewConfig;
  signature: string;
  hasNext: boolean;
  fetchingNext: boolean;
  fetchNext: () => void;
  handlers: GameActionHandlers;
}) {
  const { parent, onScroll, reset } = useScrollRestoration('grid', signature);
  const pagingReset = useRef(reset);
  const width = useResizeWidth(parent);
  const columns = Math.max(1, Math.floor((width + 16) / (view.gridSize + 16)));
  const cardWidth =
    columns > 0 ? (width - (columns - 1) * 16) / columns : view.gridSize;
  const gameRows = Math.ceil(games.length / columns);
  const count = gameRows + (hasNext ? 1 : 0);
  const virtualizer = useVirtualizer({
    count,
    getScrollElement: () => parent.current,
    estimateSize: () => cardWidth * 1.5 + 16,
    overscan: 3,
    getItemKey: (index) => games[index * columns]?.id ?? `loader-${index}`,
    directDomUpdates: true
  });
  const virtualRows = virtualizer.getVirtualItems();

  useEffect(() => {
    virtualizer.measure();
  }, [cardWidth, columns, virtualizer]);

  useEffect(() => {
    if (pagingReset.current !== reset) {
      pagingReset.current = reset;
      return;
    }
    const last = virtualRows.at(-1);
    if (last && last.index >= gameRows - 2 && hasNext && !fetchingNext)
      fetchNext();
  }, [fetchNext, fetchingNext, gameRows, hasNext, reset, virtualRows]);

  return (
    <div
      ref={parent}
      className="custom-scrollbar h-full overflow-auto"
      style={{ contain: 'strict', overflowAnchor: 'none' }}
      onScroll={onScroll}
    >
      <div ref={virtualizer.containerRef} className="relative w-full">
        {virtualRows.map((row) => {
          const start = row.index * columns;
          const rowGames = games.slice(start, start + columns);
          return (
            <div
              ref={virtualizer.measureElement}
              key={row.key}
              data-index={row.index}
              className="absolute top-0 left-0 grid w-full gap-3 pb-4 md:gap-4"
              style={{
                gridTemplateColumns: `repeat(${columns}, minmax(0, 1fr))`
              }}
            >
              {rowGames.map((game, index) => (
                <GameCard
                  key={game.id}
                  game={game}
                  handlers={handlers}
                  eager={start + index < columns}
                  displayWidth={Math.round(cardWidth)}
                />
              ))}
              {rowGames.length === 0 && fetchingNext && (
                <div
                  className="flex min-h-24 items-center justify-center gap-2 text-sm text-muted-foreground"
                  style={{ gridColumn: `span ${columns}` }}
                >
                  <Loader2 className="size-4 animate-spin" />
                  Loading more…
                </div>
              )}
            </div>
          );
        })}
      </div>
    </div>
  );
}

function ListBrowser({
  games,
  signature,
  hasNext,
  fetchingNext,
  fetchNext,
  handlers
}: {
  games: GameListItem[];
  signature: string;
  hasNext: boolean;
  fetchingNext: boolean;
  fetchNext: () => void;
  handlers: GameActionHandlers;
}) {
  const { parent, onScroll, reset } = useScrollRestoration('list', signature);
  const pagingReset = useRef(reset);
  const count = games.length + (hasNext ? 1 : 0);
  const virtualizer = useVirtualizer({
    count,
    getScrollElement: () => parent.current,
    estimateSize: () => 136,
    overscan: 3,
    getItemKey: (index) => games[index]?.id ?? 'loader',
    directDomUpdates: true
  });
  const rows = virtualizer.getVirtualItems();

  useEffect(() => {
    if (pagingReset.current !== reset) {
      pagingReset.current = reset;
      return;
    }
    const last = rows.at(-1);
    if (last && last.index >= games.length - 2 && hasNext && !fetchingNext)
      fetchNext();
  }, [fetchNext, fetchingNext, games.length, hasNext, reset, rows]);

  return (
    <div
      ref={parent}
      className="custom-scrollbar h-full overflow-y-auto overflow-x-hidden"
      style={{ contain: 'strict', overflowAnchor: 'none' }}
      onScroll={onScroll}
    >
      <div ref={virtualizer.containerRef} className="relative w-full">
        {rows.map((row) => (
          <div
            ref={virtualizer.measureElement}
            key={row.key}
            data-index={row.index}
            className="absolute top-0 left-0 w-full pb-2"
          >
            {games[row.index] ? (
              <GameListRow
                game={games[row.index]}
                handlers={handlers}
                eager={row.index < 5}
              />
            ) : (
              <div className="flex min-h-24 items-center justify-center gap-2 text-sm text-muted-foreground">
                <Loader2 className="size-4 animate-spin" />
                Loading more…
              </div>
            )}
          </div>
        ))}
      </div>
    </div>
  );
}

export const LibraryBrowser = memo(function LibraryBrowser({
  view,
  search,
  onCount,
  onClearSearch,
  onClearFilter
}: {
  view: LibraryViewConfig;
  search: string;
  onCount: (count: number | null) => void;
  onClearSearch: () => void;
  onClearFilter: () => void;
}) {
  const navigate = useNavigate();
  const coverPage = usePageTransition();
  const notify = useUiStore((state) => state.notify);
  const deleteModal = useModal<GameListItem>();
  const pendingDelete = deleteModal.data;
  const signature = JSON.stringify([
    search,
    view.filter,
    view.sort,
    view.direction
  ]);
  const query = useInfiniteQuery({
    queryKey: [
      ...queryKeys.library,
      search,
      view.filter,
      view.sort,
      view.direction
    ],
    initialPageParam: undefined as string | undefined,
    queryFn: ({ pageParam }) =>
      api.listGames({
        cursor: pageParam,
        limit: 60,
        search,
        filter: view.filter,
        sort: view.sort,
        direction: view.direction
      }),
    getNextPageParam: (page) => page.nextCursor ?? undefined,
    placeholderData: keepPreviousData
  });
  const games = useMemo(
    () => query.data?.pages.flatMap((page) => page.items) ?? [],
    [query.data]
  );
  const count = query.data?.pages[0]?.filteredCount ?? null;

  useEffect(() => onCount(count), [count, onCount]);

  const favorite = useMutation({
    mutationFn: (game: GameListItem) =>
      api.setFavorite(game.id, !game.favorite),
    onSuccess: (_, game) => void refreshGameQueries(game.id),
    onError: (error) => notify('error', errorMessage(error))
  });
  const remove = useMutation({
    mutationFn: (game: GameListItem) => api.deleteGame(game.id),
    onSuccess: (_, game) => {
      deleteModal.close();
      notify('success', `${game.title} was removed.`);
      void refreshGameQueries();
    },
    onError: (error) => notify('error', errorMessage(error))
  });
  const mutateFavorite = favorite.mutate;
  const fetchNextPage = query.fetchNextPage;
  const fetchNext = useCallback(() => void fetchNextPage(), [fetchNextPage]);
  const handlers = useMemo<GameActionHandlers>(
    () => ({
      open: (game) => {
        void coverPage()
          .then(() => prepareGamePage(game.id))
          .catch(() => {})
          .then(() => navigate(`/game/${game.id}`));
      },
      edit: (game) => navigate(`/game/${game.id}/edit`),
      favorite: mutateFavorite,
      openFolder: (game) =>
        void api
          .openGameFolder(game.id)
          .catch((error) => notify('error', errorMessage(error))),
      remove: deleteModal.show
    }),
    [coverPage, deleteModal.show, mutateFavorite, navigate, notify]
  );

  if (query.isPending) return <LoadingState label="Loading your library…" />;
  if (query.isError)
    return (
      <ErrorState
        message={errorMessage(query.error)}
        retry={() => void query.refetch()}
      />
    );
  if (games.length === 0) {
    return (
      <div className="flex h-full items-center justify-center">
        <div className="glassmorphism mx-auto max-w-md rounded-2xl border-border/20 p-8 text-center">
          <div className="mx-auto mb-4 flex size-16 items-center justify-center rounded-full bg-muted/30">
            <Search className="size-8 text-muted-foreground" />
          </div>
          <h3 className="mb-2 text-lg font-semibold">
            {search ? 'No games found' : 'No games to display'}
          </h3>
          <p className="mb-6 text-sm text-muted-foreground">
            {search ? (
              <>
                No games match &quot;
                <span className="font-medium">
                  {search.length > 32 ? `${search.slice(0, 32)}...` : search}
                </span>
                &quot;.
                <br />
                Try a different search term or clear your filters.
              </>
            ) : view.filter === 'all' ? (
              'Your visual novel library is empty. Add some games to get started!'
            ) : (
              'No games match the current filter. Try changing your filter settings.'
            )}
          </p>
          <div className="flex flex-col justify-center gap-2 sm:flex-row">
            {search && (
              <Button
                variant="outline"
                size="sm"
                className="gap-2"
                onClick={onClearSearch}
              >
                <X />
                Clear Search
              </Button>
            )}
            {view.filter !== 'all' && (
              <Button
                variant="outline"
                size="sm"
                className="gap-2"
                onClick={onClearFilter}
              >
                <Filter />
                Clear Filters
              </Button>
            )}
            {!search && view.filter === 'all' && (
              <Button size="sm" onClick={() => navigate('/add')}>
                Add Your First Game
              </Button>
            )}
          </div>
        </div>
      </div>
    );
  }

  return (
    <div className="min-h-0 flex-1 overflow-hidden">
      {view.mode === 'grid' ? (
        <GridBrowser
          games={games}
          view={view}
          signature={signature}
          hasNext={query.hasNextPage && !query.isPlaceholderData}
          fetchingNext={query.isFetchingNextPage}
          fetchNext={fetchNext}
          handlers={handlers}
        />
      ) : (
        <ListBrowser
          games={games}
          signature={signature}
          hasNext={query.hasNextPage && !query.isPlaceholderData}
          fetchingNext={query.isFetchingNextPage}
          fetchNext={fetchNext}
          handlers={handlers}
        />
      )}
      <ConfirmDialog
        open={deleteModal.open}
        title="Delete game"
        description={`Remove “${pendingDelete?.title ?? 'this game'}” and its managed cover files? The installed game will not be deleted.`}
        confirmLabel="Delete"
        destructive
        busy={remove.isPending}
        onClose={deleteModal.close}
        onOpenChangeComplete={deleteModal.dialogProps.onOpenChangeComplete}
        onConfirm={() => pendingDelete && remove.mutate(pendingDelete)}
      />
    </div>
  );
});
