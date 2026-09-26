import { withMinimumDuration } from '@/lib/utils';
import { toast } from 'sonner';
import {
  keepPreviousData,
  useInfiniteQuery,
  useMutation
} from '@tanstack/react-query';
import { useVirtualizer } from '@tanstack/react-virtual';
import { Filter, Search, X } from 'lucide-react';
import { memo, useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { useNavigate } from 'react-router';
import { usePageTransition } from '@/components/AppShell';
import { ConfirmDialog } from '@/components/Modal';
import { ErrorState, LoadingState } from '@/components/Page';
import { Button } from '@/components/ui/button';
import { Skeleton } from '@/components/ui/skeleton';
import { api, errorMessage } from '@/lib/api';
import { queryKeys, refreshGameQueries } from '@/lib/query';
import { prepareGamePage } from '@/lib/query';
import { useUiStore } from '@/stores/ui-store';
import { useModal } from '@/hooks/use-modal';
import type { GameListItem, LibraryViewConfig } from '@/types/models';
import { GameCard } from './GameCard';
import { GameListRow } from './GameListRow';
import { GameContextMenu, type GameActionHandlers } from './GameActions';
import { useLibraryLookahead } from './use-library-lookahead';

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

function useScrollRestoration(mode: 'grid' | 'list', signature: string) {
  const parent = useRef<HTMLDivElement>(null);
  const reset = useUiStore((state) => state.scrollReset);
  const offset = useRef(useUiStore.getState().scroll[mode]);
  const previousSignature = useRef(signature);
  const previousReset = useRef(reset);

  useEffect(() => {
    const element = parent.current;
    if (!element) return;
    const sameQuery =
      previousSignature.current === signature &&
      previousReset.current === reset;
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
  return { parent, onScroll };
}

const INTRO_MS = 1300;

function useIntro(key: string | null) {
  const [state, setState] = useState({ key, done: false });
  if (key !== null && state.key !== key) setState({ key, done: false });
  useEffect(() => {
    if (state.done) return;
    const timer = setTimeout(
      () => setState((current) => ({ ...current, done: true })),
      INTRO_MS
    );
    return () => clearTimeout(timer);
  }, [state]);
  return key !== null && state.key === key && !state.done;
}

interface BrowserProps {
  games: GameListItem[];
  total: number;
  signature: string;
  intro: boolean;
  hasNext: boolean;
  fetching: boolean;
  fetchNext: () => void;
  handlers: GameActionHandlers;
}

const GRID_GAP = 16;
const LIST_ROW_HEIGHT = 136;

function CardPlaceholder() {
  return (
    <div className="aspect-2/3 w-full overflow-hidden rounded-md border border-border/30 bg-card">
      <Skeleton className="size-full rounded-none animate-none" />
    </div>
  );
}

function RowPlaceholder() {
  return (
    <div className="flex h-32 items-center gap-4 rounded-xl border border-border/30 bg-card p-4">
      <Skeleton className="h-24 w-16 shrink-0 rounded-lg animate-none" />
      <div className="flex-1 space-y-2">
        <Skeleton className="h-5 w-1/3 animate-none" />
        <Skeleton className="h-4 w-1/5 animate-none" />
      </div>
    </div>
  );
}

function GridBrowser({
  games,
  total,
  view,
  signature,
  intro,
  hasNext,
  fetching,
  fetchNext,
  handlers
}: BrowserProps & { view: LibraryViewConfig }) {
  const { parent, onScroll } = useScrollRestoration('grid', signature);
  const width = useResizeWidth(parent);
  const columns = Math.max(
    1,
    Math.floor((width + GRID_GAP) / (view.gridSize + GRID_GAP))
  );
  const cardWidth =
    width > 0 ? (width - (columns - 1) * GRID_GAP) / columns : view.gridSize;
  const displayWidth = Math.round(cardWidth);
  const rowHeight = cardWidth * 1.5 + GRID_GAP;
  const virtualizer = useVirtualizer({
    count: Math.ceil(total / columns),
    getScrollElement: () => parent.current,
    estimateSize: () => rowHeight,
    overscan: 2,
    getItemKey: (index) => games[index * columns]?.id ?? `placeholder-${index}`,
    useCachedMeasurements: true,
    directDomUpdates: true,
    directDomUpdatesMode: 'position'
  });
  const virtualRows = virtualizer.getVirtualItems();

  useEffect(() => {
    virtualizer.measure();
  }, [rowHeight, columns, virtualizer]);

  useLibraryLookahead({
    firstRow: virtualRows[0]?.index ?? -1,
    lastRow: virtualRows.at(-1)?.index ?? -1,
    perRow: columns,
    games,
    displayWidth,
    forward: virtualizer.scrollDirection !== 'backward',
    hasNext,
    fetching,
    fetchNext
  });

  return (
    <div
      ref={parent}
      className="custom-scrollbar h-full overflow-auto"
      style={{ contain: 'strict', overflowAnchor: 'none' }}
      data-scrolling={virtualizer.isScrolling || undefined}
      onScroll={onScroll}
    >
      <div
        ref={virtualizer.containerRef}
        className="relative w-full [--stagger-max:40] [--stagger-step:20ms]"
      >
        {virtualRows.map((row) => {
          const start = row.index * columns;
          const rowGames = games.slice(start, start + columns);
          const placeholders =
            Math.min(columns, total - start) - rowGames.length;
          return (
            <div
              ref={virtualizer.measureElement}
              key={row.key}
              data-index={row.index}
              className="absolute top-0 left-0 grid w-full gap-4 pb-4"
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
                  displayWidth={displayWidth}
                  intro={
                    intro
                      ? (row.index - virtualRows[0].index) * columns + index
                      : null
                  }
                />
              ))}
              {Array.from({ length: Math.max(0, placeholders) }, (_, index) => (
                <CardPlaceholder key={index} />
              ))}
            </div>
          );
        })}
      </div>
    </div>
  );
}

function ListBrowser({
  games,
  total,
  signature,
  intro,
  hasNext,
  fetching,
  fetchNext,
  handlers
}: BrowserProps) {
  const { parent, onScroll } = useScrollRestoration('list', signature);
  const virtualizer = useVirtualizer({
    count: total,
    getScrollElement: () => parent.current,
    estimateSize: () => LIST_ROW_HEIGHT,
    overscan: 4,
    getItemKey: (index) => games[index]?.id ?? `placeholder-${index}`,
    useCachedMeasurements: true,
    directDomUpdates: true,
    directDomUpdatesMode: 'position'
  });
  const rows = virtualizer.getVirtualItems();

  useLibraryLookahead({
    firstRow: rows[0]?.index ?? -1,
    lastRow: rows.at(-1)?.index ?? -1,
    perRow: 1,
    games,
    displayWidth: 64,
    forward: virtualizer.scrollDirection !== 'backward',
    hasNext,
    fetching,
    fetchNext
  });

  return (
    <div
      ref={parent}
      className="custom-scrollbar h-full overflow-y-auto overflow-x-hidden"
      style={{ contain: 'strict', overflowAnchor: 'none' }}
      data-scrolling={virtualizer.isScrolling || undefined}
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
                intro={intro ? row.index - rows[0].index : null}
              />
            ) : (
              <RowPlaceholder />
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
        limit: 100,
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
  const hasNext = query.hasNextPage && !query.isPlaceholderData;
  const total = hasNext ? Math.max(count ?? 0, games.length) : games.length;
  const intro = useIntro(
    query.isPlaceholderData ? null : `${view.mode}:${signature}`
  );

  useEffect(() => onCount(count), [count, onCount]);

  const favorite = useMutation({
    mutationFn: (game: GameListItem) =>
      api.setFavorite(game.id, !game.favorite),
    onSuccess: (_, game) => void refreshGameQueries(game.id),
    onError: (error) => toast.error(errorMessage(error))
  });
  const remove = useMutation({
    mutationFn: (game: GameListItem) =>
      withMinimumDuration(api.deleteGame(game.id)),
    onSuccess: (_, game) => {
      deleteModal.close();
      toast.success(`${game.title} was removed.`);
      void refreshGameQueries();
    },
    onError: (error) => toast.error(errorMessage(error))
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
          .catch((error) => toast.error(errorMessage(error))),
      remove: deleteModal.show
    }),
    [coverPage, deleteModal.show, mutateFavorite, navigate]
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
    <>
      <GameContextMenu
        games={games}
        handlers={handlers}
        className="min-h-0 flex-1 overflow-hidden"
      >
        {view.mode === 'grid' ? (
          <GridBrowser
            games={games}
            total={total}
            view={view}
            signature={signature}
            intro={intro}
            hasNext={hasNext}
            fetching={query.isFetching}
            fetchNext={fetchNext}
            handlers={handlers}
          />
        ) : (
          <ListBrowser
            games={games}
            total={total}
            signature={signature}
            intro={intro}
            hasNext={hasNext}
            fetching={query.isFetching}
            fetchNext={fetchNext}
            handlers={handlers}
          />
        )}
      </GameContextMenu>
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
    </>
  );
});
