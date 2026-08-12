import { useMutation, useQuery } from '@tanstack/react-query';
import { AnimatePresence, motion } from 'framer-motion';
import {
  ArrowLeft,
  Edit,
  FolderOpen,
  Heart,
  Languages,
  Loader2,
  MoreVertical,
  Play,
  Settings,
  Square,
  Star,
  Trash2
} from 'lucide-react';
import { useState } from 'react';
import { useNavigate, useParams } from 'react-router';
import { CoverImage } from '@/components/CoverImage';
import { RemoteImage } from '@/components/RemoteImage';
import { ConfirmDialog } from '@/components/Modal';
import { ErrorState } from '@/components/Page';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import {
  DropdownMenu,
  DropdownMenuCheckboxItem,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger
} from '@/components/ui/dropdown-menu';
import { Separator } from '@/components/ui/separator';
import { Skeleton } from '@/components/ui/skeleton';
import { Tabs, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { api, dialogs, errorMessage } from '@/lib/api';
import { coverSources } from '@/lib/covers';
import { formatReleaseDate } from '@/lib/format';
import { queryClient, queryKeys, refreshGameQueries } from '@/lib/query';
import { useUiStore } from '@/stores/ui-store';
import { useModal } from '@/hooks/use-modal';
import type { BootstrapData, GameDetail, GameInput } from '@/types/models';
import { CharactersTab } from './components/CharactersTab';
import { OverviewTab } from './components/OverviewTab';
import { ScreenshotsTab } from './components/ScreenshotsTab';

type DetailTab = 'overview' | 'screenshots' | 'characters';
const MIN_LAUNCHING_MS = 800;

function editableInput(
  game: GameDetail,
  changes: Partial<GameInput> = {}
): GameInput {
  return {
    title: game.title,
    alternateTitle: game.alternateTitle,
    developer: game.developer,
    description: game.description,
    releaseDate: game.releaseDate,
    executablePath: game.executablePath,
    launchArguments: game.launchArguments,
    launchInJapanese: game.launchInJapanese,
    customTags: game.customTags,
    coverSource: game.coverSource,
    vndbId: game.vndbId,
    discordDisabled: game.discordDisabled,
    discordHideCover: game.discordHideCover,
    ...changes
  };
}

function DetailLoading() {
  return (
    <div className="h-full overflow-hidden">
      <div className="relative h-[60vh] min-h-96 bg-muted/20">
        <div className="absolute right-6 top-4 flex gap-2">
          <Skeleton className="h-8 w-8" />
          <Skeleton className="h-8 w-8" />
        </div>
        <div className="absolute inset-x-6 bottom-6 mx-auto flex max-w-7xl items-end gap-6">
          <Skeleton className="aspect-2/3 w-48 rounded-xl" />
          <div className="flex-1 space-y-4 pb-2">
            <Skeleton className="h-10 w-2/3" />
            <Skeleton className="h-5 w-1/2" />
            <Skeleton className="h-10 w-40" />
          </div>
        </div>
      </div>
      <div className="mx-auto max-w-7xl space-y-6 px-6 pt-8">
        <Skeleton className="h-12 w-full" />
        <Skeleton className="h-72 w-full" />
      </div>
    </div>
  );
}

export default function GameDetailPage() {
  const { id = '' } = useParams<{ id: string }>();
  const navigate = useNavigate();
  const notify = useUiStore((state) => state.notify);
  const running = useUiStore((state) => state.running);
  const setRunningGames = useUiStore((state) => state.setRunningGames);
  const [tab, setTab] = useState<DetailTab>('overview');
  const [scrolled, setScrolled] = useState(false);
  const confirmModal = useModal<'delete' | 'stop'>();
  const confirm = confirmModal.data;
  const game = useQuery({
    queryKey: queryKeys.game(id),
    queryFn: () => api.getGame(id)
  });
  const bootstrap = queryClient.getQueryData<BootstrapData>(
    queryKeys.bootstrap
  );

  const favorite = useMutation({
    mutationFn: () => api.setFavorite(id, !game.data?.favorite),
    onSuccess: () => void refreshGameQueries(id),
    onError: (error) => notify('error', errorMessage(error))
  });
  const launch = useMutation({
    mutationFn: async () => {
      const [started] = await Promise.all([
        api.launchGame(id),
        new Promise((resolve) => {
          window.setTimeout(resolve, MIN_LAUNCHING_MS);
        })
      ]);
      return started;
    },
    onSuccess: (started) => {
      const others = Object.values(useUiStore.getState().running).filter(
        (item) => item.gameId !== id
      );
      setRunningGames([...others, started]);
      notify('success', `${started.title} started.`);
    },
    onError: (error) => notify('error', errorMessage(error))
  });
  const stop = useMutation({
    mutationFn: () => api.stopGame(id),
    onSuccess: confirmModal.close,
    onError: (error) => notify('error', errorMessage(error))
  });
  const remove = useMutation({
    mutationFn: () => api.deleteGame(id),
    onSuccess: async () => {
      await refreshGameQueries();
      notify('success', `${game.data?.title ?? 'Game'} was removed.`);
      navigate('/', { replace: true });
    },
    onError: (error) => notify('error', errorMessage(error))
  });
  const update = useMutation({
    mutationFn: (input: GameInput) => api.updateGame(id, input),
    onSuccess: (updated) => {
      queryClient.setQueryData(queryKeys.game(id), updated);
      void refreshGameQueries(id);
    },
    onError: (error) => notify('error', errorMessage(error))
  });
  const size = useMutation({
    mutationFn: () => api.refreshInstallSize(id),
    onSuccess: () => void refreshGameQueries(id),
    onError: (error) => notify('error', errorMessage(error))
  });

  if (game.isPending) return <DetailLoading />;
  if (game.isError)
    return (
      <ErrorState
        message={errorMessage(game.error)}
        retry={() => void game.refetch()}
      />
    );

  const data = game.data;
  const isRunning = Boolean(running[id]);
  const hero = coverSources(data.cover320, data.cover640).large;
  const tags = [...data.customTags, ...data.remoteTags];
  const navStyle = scrolled
    ? 'shadow-none'
    : 'bg-background/50 text-white shadow-none backdrop-blur-sm hover:bg-background/40';
  const content = bootstrap?.config.vndbContent ?? {
    explicit: 'explicit' as const,
    violence: 'mild' as const,
    filtered: 'show' as const,
    spoiler: 'none' as const
  };

  async function locateExecutable() {
    const path = await dialogs.executable();
    if (typeof path === 'string')
      update.mutate(editableInput(data, { executablePath: path }));
  }

  return (
    <article
      className="relative h-full overflow-y-auto pb-8"
      onScroll={(event) => setScrolled(event.currentTarget.scrollTop > 30)}
    >
      <nav
        className={`sticky top-0 z-50 flex items-center justify-between px-6 py-4 transition-colors duration-300 ${
          scrolled
            ? 'border-b border-border/50 bg-background/80 shadow-sm backdrop-blur-md'
            : 'bg-transparent'
        }`}
      >
        <Button
          variant={scrolled ? 'ghost' : 'default'}
          size="sm"
          className={navStyle}
          onClick={() => navigate('/')}
        >
          <ArrowLeft />
          <span className="font-medium">Back to Library</span>
        </Button>
        <div className="flex gap-2">
          <DropdownMenu>
            <DropdownMenuTrigger
              render={
                <Button
                  variant={scrolled ? 'ghost' : 'default'}
                  size="icon-sm"
                  className={navStyle}
                  aria-label="Game actions"
                />
              }
            >
              <Settings />
            </DropdownMenuTrigger>
            <DropdownMenuContent
              align="end"
              className="glassmorphism w-52 border-border/30"
            >
              <DropdownMenuItem onClick={() => navigate(`/game/${id}/edit`)}>
                <Edit /> Edit Game
              </DropdownMenuItem>
              <DropdownMenuItem
                disabled={!data.executablePath}
                onClick={() =>
                  void api
                    .openGameFolder(id)
                    .catch((error) => notify('error', errorMessage(error)))
                }
              >
                <FolderOpen /> Open Game Folder
              </DropdownMenuItem>
              <DropdownMenuItem
                variant="destructive"
                onClick={() => confirmModal.show('delete')}
              >
                <Trash2 /> Remove from Library
              </DropdownMenuItem>
            </DropdownMenuContent>
          </DropdownMenu>
          <Button
            variant={scrolled ? 'ghost' : 'default'}
            size="icon-sm"
            className={navStyle}
            aria-label={
              data.favorite ? 'Remove from favorites' : 'Add to favorites'
            }
            disabled={favorite.isPending}
            onClick={() => favorite.mutate()}
          >
            <Heart
              className={data.favorite ? 'fill-red-500 text-red-500' : ''}
            />
          </Button>
        </div>
      </nav>

      <section className="relative -mt-17 h-[60vh] min-h-96 overflow-hidden">
        {hero && (
          <div className="absolute inset-0">
            <RemoteImage
              src={hero}
              alt=""
              className="h-full w-full"
              imageClassName="h-full w-full scale-105 object-cover blur-md"
              aria-hidden="true"
            />
            <div className="absolute inset-0 bg-linear-to-t from-background via-background/60 to-transparent" />
          </div>
        )}
        <div className="container absolute inset-x-0 bottom-0 mx-auto p-6">
          <div className="flex items-end gap-6">
            <div className="w-32 shrink-0 sm:w-48">
              <div className="relative aspect-2/3 overflow-hidden rounded-xl border border-border/20 shadow-2xl">
                <CoverImage
                  title={data.title}
                  cover320={data.cover320}
                  cover640={data.cover640}
                  eager
                  displayWidth={192}
                />
                {isRunning && (
                  <span className="absolute right-2 top-2 flex items-center gap-1.5 rounded-full bg-black/70 px-2 py-1 text-xs font-medium text-white backdrop-blur-sm">
                    <i className="size-2 animate-pulse rounded-full bg-green-500" />{' '}
                    Running
                  </span>
                )}
              </div>
            </div>
            <div className="min-w-0 flex-1">
              <h1 className="mb-2 text-3xl font-bold text-white drop-shadow-lg sm:text-4xl">
                {data.title}
              </h1>
              {data.alternateTitle && (
                <p className="mb-3 text-sm text-white/70">
                  {data.alternateTitle}
                </p>
              )}
              <div className="mb-4 flex flex-wrap items-center gap-4 text-white/90">
                <span>{data.developer || 'Unknown developer'}</span>
                <Separator orientation="vertical" className="h-4 bg-white/30" />
                <span>{formatReleaseDate(data.releaseDate)}</span>
                {data.rating !== null && (
                  <>
                    <Separator
                      orientation="vertical"
                      className="h-4 bg-white/30"
                    />
                    <span className="flex items-center gap-1">
                      <Star className="fill-yellow-400 text-yellow-400" />{' '}
                      {data.rating.toFixed(2)}/10
                    </span>
                  </>
                )}
              </div>
              <div className="mb-6 flex flex-wrap gap-2">
                {tags.slice(0, 4).map((tag) => (
                  <Badge
                    key={tag}
                    variant="secondary"
                    className="border-white/20 bg-background/20 text-white"
                  >
                    {tag}
                  </Badge>
                ))}
                {tags.length > 4 && (
                  <Badge
                    variant="outline"
                    className="border-white/20 bg-background/20 text-white"
                  >
                    +{tags.length - 4}
                  </Badge>
                )}
              </div>
              <div className="flex flex-wrap gap-3">
                {launch.isPending ? (
                  <Button size="lg" disabled className="shadow-lg">
                    <Loader2 className="animate-spin" /> Launching…
                  </Button>
                ) : isRunning ? (
                  <>
                    <Button
                      size="lg"
                      className="bg-green-600 text-white shadow-lg hover:bg-green-600/90"
                      disabled
                    >
                      <i className="size-2 animate-pulse rounded-full bg-green-300" />{' '}
                      Playing
                    </Button>
                    <Button
                      size="lg"
                      variant="destructive"
                      className="shadow-lg"
                      disabled={stop.isPending}
                      onClick={() => confirmModal.show('stop')}
                    >
                      <Square /> {stop.isPending ? 'Stopping…' : 'Stop'}
                    </Button>
                  </>
                ) : data.executablePath ? (
                  <div className="flex overflow-hidden rounded-md shadow-lg">
                    <Button
                      size="lg"
                      className="rounded-r-none border-r border-primary-foreground/20 shadow-none"
                      onClick={() => launch.mutate()}
                    >
                      <Play /> Play Game
                    </Button>
                    <DropdownMenu>
                      <DropdownMenuTrigger
                        render={
                          <Button
                            size="lg"
                            className="rounded-l-none px-2 shadow-none"
                            aria-label="Launch options"
                          />
                        }
                      >
                        <MoreVertical />
                      </DropdownMenuTrigger>
                      <DropdownMenuContent
                        align="end"
                        className="glassmorphism w-56 border-border/30"
                      >
                        <DropdownMenuCheckboxItem
                          checked={data.launchInJapanese}
                          onCheckedChange={(checked) =>
                            update.mutate(
                              editableInput(data, { launchInJapanese: checked })
                            )
                          }
                        >
                          <Languages /> Use Japanese Locale
                        </DropdownMenuCheckboxItem>
                      </DropdownMenuContent>
                    </DropdownMenu>
                  </div>
                ) : (
                  <Button
                    size="lg"
                    variant="outline"
                    className="border-white/20 bg-background/20 text-white hover:bg-background/40"
                    disabled={update.isPending}
                    onClick={() => void locateExecutable()}
                  >
                    <FolderOpen /> Locate Executable
                  </Button>
                )}
              </div>
            </div>
          </div>
        </div>
      </section>

      <div className="container mx-auto mt-8 px-6">
        <Tabs value={tab} onValueChange={(value) => setTab(value as DetailTab)}>
          <TabsList className="glassmorphism relative grid w-full grid-cols-3 overflow-hidden border-border/30 p-1 group-data-horizontal/tabs:h-12">
            {(['overview', 'screenshots', 'characters'] as const).map(
              (value) => (
                <TabsTrigger
                  key={value}
                  value={value}
                  className="relative z-10 transition-colors duration-300 data-active:bg-transparent data-active:border-transparent data-active:shadow-none dark:data-active:bg-transparent dark:data-active:border-transparent"
                >
                  <span className="relative z-20 capitalize">{value}</span>
                  {tab === value && (
                    <motion.span
                      layoutId="active-detail-tab"
                      className="absolute inset-0 z-10 rounded-md border border-border/40 bg-background/90 shadow-xs dark:border-white/10 dark:bg-secondary/60"
                      transition={{ type: 'tween', duration: 0.2 }}
                    />
                  )}
                </TabsTrigger>
              )
            )}
          </TabsList>
        </Tabs>
        <AnimatePresence mode="wait">
          <motion.div
            key={tab}
            initial={{ opacity: 0, y: 10 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: -10 }}
            transition={{ duration: 0.2 }}
            className="mt-8"
          >
            {tab === 'overview' && (
              <OverviewTab
                game={data}
                refreshingSize={size.isPending}
                onRefreshSize={() => size.mutate()}
              />
            )}
            {tab === 'screenshots' && (
              <ScreenshotsTab vndbId={data.vndbId} config={content} />
            )}
            {tab === 'characters' && (
              <CharactersTab vndbId={data.vndbId} config={content} />
            )}
          </motion.div>
        </AnimatePresence>
      </div>

      <ConfirmDialog
        open={confirmModal.open}
        title={confirm === 'stop' ? 'Force stop game' : 'Delete game'}
        description={
          confirm === 'stop'
            ? 'This terminates the game and its child processes. Unsaved progress inside the game may be lost.'
            : `Remove “${data.title}” and its managed cover files? The installed game will not be deleted.`
        }
        confirmLabel={confirm === 'stop' ? 'Force stop' : 'Delete'}
        destructive
        busy={confirm === 'stop' ? stop.isPending : remove.isPending}
        onClose={confirmModal.close}
        onOpenChangeComplete={confirmModal.dialogProps.onOpenChangeComplete}
        onConfirm={() => (confirm === 'stop' ? stop.mutate() : remove.mutate())}
      />
    </article>
  );
}
