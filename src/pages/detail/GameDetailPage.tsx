import { useMutation, useQuery } from '@tanstack/react-query';
import {
  ArrowLeft,
  BookOpen,
  Captions,
  CircleSlash,
  Edit,
  Eye,
  EyeOff,
  FolderOpen,
  Heart,
  Languages,
  MoreVertical,
  Play,
  Settings,
  SlidersHorizontal,
  Star,
  Trash2
} from 'lucide-react';
import { useState } from 'react';
import { useNavigate, useParams } from 'react-router';
import { toast } from 'sonner';

import { useConfirm } from '@/components/ConfirmProvider';
import { CoverImage } from '@/components/CoverImage';
import { ErrorState } from '@/components/Page';
import { RemoteImage } from '@/components/RemoteImage';
import { SteamIcon } from '@/components/SteamBadge';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { ButtonGroup } from '@/components/ui/button-group';
import {
  DropdownMenu,
  DropdownMenuCheckboxItem,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger
} from '@/components/ui/dropdown-menu';
import { Separator } from '@/components/ui/separator';
import { Skeleton } from '@/components/ui/skeleton';
import { Spinner } from '@/components/ui/spinner';
import { Tabs, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { api, dialogs, errorMessage } from '@/lib/api';
import { deleteGameConfirmation } from '@/lib/confirmations';
import { coverSources } from '@/lib/covers';
import { formatDate, formatPlaytime, formatReleaseDate } from '@/lib/format';
import { gameInputFromDetail } from '@/lib/games';
import {
  applyFavorite,
  applyGameDeleted,
  queryClient,
  queryKeys,
  reconcileRunningGames,
  refreshGameQueries,
  setGameHidden
} from '@/lib/query';
import { withMinimumDuration } from '@/lib/utils';
import { gameTranslatorKey } from '@/pages/translator/use-translator-settings';
import { useUiStore } from '@/stores/ui-store';
import type { BootstrapData, GameInput } from '@/types/models';
import type { GameTranslatorSettings } from '@/types/translator';

import { CharactersTab } from './components/CharactersTab';
import { GameTranslatorDialog } from './components/GameTranslatorDialog';
import { OverviewTab } from './components/OverviewTab';
import { PlayingControls } from './components/PlayingControls';
import { ScreenshotsTab } from './components/ScreenshotsTab';
import { WalkthroughDialog } from './components/WalkthroughDialog';
import { useGameWalkthrough } from './use-game-walkthrough';

type DetailTab = 'overview' | 'screenshots' | 'characters';
const MIN_LAUNCHING_MS = 1200;

function HeroDivider() {
  return (
    <Separator
      orientation="vertical"
      className="h-4 bg-white/30 data-vertical:self-center"
    />
  );
}

function HeroStat({ label, value }: { label: string; value: string }) {
  return (
    <div>
      <dt className="text-xs text-white/60">{label}</dt>
      <dd className="text-sm font-medium text-white tabular-nums">{value}</dd>
    </div>
  );
}

function DetailLoading() {
  return (
    <div className="h-full overflow-hidden">
      <div className="relative h-[60vh] min-h-96 bg-muted/20">
        <div className="absolute top-4 right-6 flex gap-2">
          <Skeleton className="size-9" />
          <Skeleton className="size-9" />
        </div>
        <div className="absolute inset-x-0 bottom-0 container mx-auto flex items-end gap-6 p-6">
          <Skeleton className="aspect-2/3 w-32 rounded-xl sm:w-48" />
          <div className="flex-1 space-y-4 pb-2">
            <Skeleton className="h-10 w-2/3" />
            <Skeleton className="h-5 w-1/2" />
            <Skeleton className="h-10 w-40" />
          </div>
        </div>
      </div>
      <div className="container mx-auto space-y-6 px-6 pt-6">
        <Skeleton className="h-12 w-full" />
        <Skeleton className="h-72 w-full" />
      </div>
    </div>
  );
}

export default function GameDetailPage() {
  const { id = '' } = useParams<{ id: string }>();
  const navigate = useNavigate();
  const running = useUiStore((state) => state.running);
  const setRunningGames = useUiStore((state) => state.setRunningGames);
  const [tab, setTab] = useState<DetailTab>('overview');
  const [scrolled, setScrolled] = useState(false);
  const [translatorOpen, setTranslatorOpen] = useState(false);
  const confirm = useConfirm();
  const game = useQuery({
    queryKey: queryKeys.game(id),
    queryFn: () => api.getGame(id)
  });
  const walkthrough = useGameWalkthrough(game.data);
  const bootstrap = queryClient.getQueryData<BootstrapData>(
    queryKeys.bootstrap
  );

  const favorite = useMutation({
    mutationFn: (value: boolean) => api.setFavorite(id, value),
    onSuccess: (_, value) => applyFavorite(id, value),
    onError: (error) => toast.error(errorMessage(error))
  });
  const visibility = useMutation({
    mutationFn: (hidden: boolean) => setGameHidden(id, hidden),
    onSuccess: (_, hidden) => {
      if (hidden) navigate('/', { replace: true });
    },
    onError: (error) => toast.error(errorMessage(error))
  });
  const gameTranslator = useQuery({
    queryKey: gameTranslatorKey(id),
    queryFn: () => api.getGameTranslator(id)
  });
  const setTranslatorEnabled = useMutation({
    mutationFn: (enabled: boolean) =>
      api.updateGameTranslator(id, {
        ...(gameTranslator.data as GameTranslatorSettings),
        enabled
      }),
    onSuccess: (saved) =>
      queryClient.setQueryData(gameTranslatorKey(id), saved),
    onError: (error) => toast.error(errorMessage(error))
  });
  const launch = useMutation({
    mutationFn: () =>
      withMinimumDuration(
        api.launchGame(id).then(async (started) => {
          await api.waitForGameWindow(id).catch(() => false);
          return started;
        }),
        MIN_LAUNCHING_MS
      ),
    onSuccess: (started) => {
      const others = Object.values(useUiStore.getState().running).filter(
        (item) => item.gameId !== id
      );
      setRunningGames([...others, started]);
    },
    onError: (error) => toast.error(errorMessage(error))
  });
  const stop = useMutation({
    mutationFn: () => withMinimumDuration(api.stopGame(id)),
    onSuccess: async () => {
      reconcileRunningGames(await api.listRunningGames());
    },
    onError: (error) => toast.error(errorMessage(error))
  });
  const remove = useMutation({
    mutationFn: () => withMinimumDuration(api.deleteGame(id)),
    onSuccess: () => {
      applyGameDeleted(id);
      toast.success(`${game.data?.title ?? 'Game'} was removed.`);
      navigate('/', { replace: true });
    },
    onError: (error) => toast.error(errorMessage(error))
  });
  const update = useMutation({
    mutationFn: (input: GameInput) => api.updateGame(id, input),
    onSuccess: (updated) => {
      queryClient.setQueryData(queryKeys.game(id), updated);
      void refreshGameQueries(id);
    },
    onError: (error) => toast.error(errorMessage(error))
  });
  const size = useMutation({
    mutationFn: () => api.refreshInstallSize(id),
    onSuccess: () => void refreshGameQueries(id),
    onError: (error) => toast.error(errorMessage(error))
  });

  const confirmStop = () =>
    void confirm({
      title: 'Force Stop Game',
      description:
        'This terminates the game and its child processes. Unsaved progress inside the game may be lost.',
      confirmLabel: 'Force Stop',
      action: () => stop.mutateAsync()
    });
  const confirmDelete = () =>
    void confirm(
      deleteGameConfirmation(game.data?.title ?? 'this game', () =>
        remove.mutateAsync()
      )
    );

  if (game.isPending) return <DetailLoading />;
  if (game.isError)
    return (
      <ErrorState
        message={errorMessage(game.error)}
        retry={() => void game.refetch()}
      />
    );

  const data = game.data;
  const session = running[id];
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
      update.mutate(gameInputFromDetail(data, { executablePath: path }));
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
          {walkthrough.url && (
            <Button
              variant={scrolled ? 'ghost' : 'default'}
              size="icon"
              className={navStyle}
              aria-label="View walkthrough"
              onClick={walkthrough.show}
            >
              <BookOpen />
            </Button>
          )}
          <DropdownMenu>
            <DropdownMenuTrigger
              render={
                <Button
                  variant={scrolled ? 'ghost' : 'default'}
                  size="icon"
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
                    .catch((error) => toast.error(errorMessage(error)))
                }
              >
                <FolderOpen /> Open Game Folder
              </DropdownMenuItem>
              <DropdownMenuItem
                disabled={visibility.isPending}
                onClick={() => visibility.mutate(!data.hidden)}
              >
                {data.hidden ? <Eye /> : <EyeOff />}
                {data.hidden ? 'Unhide Game' : 'Hide Game'}
              </DropdownMenuItem>
              <DropdownMenuItem variant="destructive" onClick={confirmDelete}>
                <Trash2 /> Remove from Library
              </DropdownMenuItem>
            </DropdownMenuContent>
          </DropdownMenu>
          <Button
            variant={scrolled ? 'ghost' : 'default'}
            size="icon"
            className={navStyle}
            aria-label={
              data.favorite ? 'Remove from favorites' : 'Add to favorites'
            }
            disabled={favorite.isPending}
            onClick={() => favorite.mutate(!data.favorite)}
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
        <div className="absolute inset-x-0 bottom-0 container mx-auto p-6">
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
              </div>
            </div>
            <div className="min-w-0 flex-1">
              <h1 className="mb-2 text-3xl font-bold text-balance text-white drop-shadow-lg lg:text-4xl">
                {data.title}
              </h1>
              {data.alternateTitle && (
                <p className="mb-3 text-sm text-white/70">
                  {data.alternateTitle}
                </p>
              )}
              <div className="mb-4 flex flex-wrap items-center gap-x-4 gap-y-2 text-white/90">
                <span>{data.developer || 'Unknown developer'}</span>
                <HeroDivider />
                <span>{formatReleaseDate(data.releaseDate)}</span>
                {data.rating !== null && (
                  <>
                    <HeroDivider />
                    <span className="flex items-center gap-1.5">
                      <Star className="size-4 fill-yellow-400 text-yellow-400" />{' '}
                      {data.rating.toFixed(2)}/10
                    </span>
                  </>
                )}
                {data.steamAppId !== null && (
                  <>
                    <HeroDivider />
                    <span className="flex items-center gap-1.5">
                      <SteamIcon className="size-4" /> Steam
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
              <div className="flex flex-wrap items-center gap-3">
                {session && !launch.isPending ? (
                  <PlayingControls
                    startedAt={session.startedAt}
                    stopping={stop.isPending}
                    onStop={confirmStop}
                  />
                ) : data.executablePath && !data.executableMissing ? (
                  <ButtonGroup className="rounded-md shadow-lg">
                    <Button
                      size="lg"
                      className="border-r-primary-foreground/20 bg-clip-border"
                      disabled={launch.isPending}
                      onClick={() => launch.mutate()}
                    >
                      {launch.isPending ? (
                        <>
                          <Spinner /> Launching
                        </>
                      ) : (
                        <>
                          <Play /> Play Game
                        </>
                      )}
                    </Button>
                    <DropdownMenu>
                      <DropdownMenuTrigger
                        render={
                          <Button
                            size="lg"
                            className="bg-clip-border px-2"
                            disabled={launch.isPending}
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
                              gameInputFromDetail(data, {
                                launchInJapanese: checked
                              })
                            )
                          }
                        >
                          <Languages /> Use Japanese Locale
                        </DropdownMenuCheckboxItem>
                        <DropdownMenuCheckboxItem
                          checked={gameTranslator.data?.enabled ?? false}
                          disabled={!gameTranslator.data}
                          onCheckedChange={(checked) =>
                            setTranslatorEnabled.mutate(checked === true)
                          }
                        >
                          <Captions /> Use Translator Engine
                        </DropdownMenuCheckboxItem>
                        <DropdownMenuItem
                          onClick={() => setTranslatorOpen(true)}
                        >
                          <SlidersHorizontal /> Translator settings
                        </DropdownMenuItem>
                      </DropdownMenuContent>
                    </DropdownMenu>
                  </ButtonGroup>
                ) : (
                  <>
                    {data.executableMissing && (
                      <Button size="lg" variant="secondary" disabled>
                        <CircleSlash /> Not Installed
                      </Button>
                    )}
                    <Button
                      size="lg"
                      variant="outline"
                      className="border-white/20 bg-background/20 text-white hover:bg-background/40"
                      disabled={update.isPending}
                      onClick={() => void locateExecutable()}
                    >
                      <FolderOpen /> Locate Executable
                    </Button>
                  </>
                )}
                <dl className="flex gap-6 sm:ml-3">
                  <HeroStat
                    label="Playtime"
                    value={formatPlaytime(data.playtimeSeconds)}
                  />
                  {data.lastPlayedAt && (
                    <HeroStat
                      label="Last Played"
                      value={formatDate(data.lastPlayedAt)}
                    />
                  )}
                </dl>
              </div>
            </div>
          </div>
        </div>
      </section>

      <div className="container mx-auto mt-6 px-6">
        <Tabs value={tab} onValueChange={(value) => setTab(value as DetailTab)}>
          <TabsList className="glassmorphism relative grid w-full grid-cols-3 overflow-hidden border-border/30 p-1 group-data-horizontal/tabs:h-12">
            <span
              data-testid="tab-indicator"
              className={`pointer-events-none absolute inset-y-1 left-1 w-[calc((100%-0.5rem)/3)] rounded-md border border-border/40 bg-background/90 shadow-xs transition-transform duration-300 ease-out motion-reduce:transition-none dark:border-white/10 dark:bg-secondary/60 ${
                tab === 'overview'
                  ? 'translate-x-0'
                  : tab === 'screenshots'
                    ? 'translate-x-full'
                    : 'translate-x-[200%]'
              }`}
              aria-hidden="true"
            />
            {(['overview', 'screenshots', 'characters'] as const).map(
              (value) => (
                <TabsTrigger
                  key={value}
                  value={value}
                  className="relative z-10 transition-colors duration-300 data-active:border-transparent data-active:bg-transparent data-active:shadow-none dark:data-active:border-transparent dark:data-active:bg-transparent"
                >
                  <span className="relative z-20 capitalize">{value}</span>
                </TabsTrigger>
              )
            )}
          </TabsList>
        </Tabs>
        <div
          key={tab}
          className="mt-6 animate-in duration-200 fade-in slide-in-from-bottom-1 motion-reduce:animate-none"
        >
          {tab === 'overview' && (
            <OverviewTab
              game={data}
              walkthroughUrl={walkthrough.url}
              searchingWalkthrough={walkthrough.searching}
              onRetryWalkthrough={walkthrough.retry}
              refreshingSize={size.isPending}
              onRefreshSize={() => size.mutate()}
              onOpenWalkthrough={walkthrough.show}
            />
          )}
          {tab === 'screenshots' && (
            <ScreenshotsTab vndbId={data.vndbId} config={content} />
          )}
          {tab === 'characters' && (
            <CharactersTab vndbId={data.vndbId} config={content} />
          )}
        </div>
      </div>

      {walkthrough.reader && (
        <WalkthroughDialog
          key={walkthrough.reader.url}
          {...walkthrough.reader}
        />
      )}
      <GameTranslatorDialog
        gameId={id}
        vndbLinked={!!data.vndbId}
        open={translatorOpen}
        onOpenChange={setTranslatorOpen}
      />
    </article>
  );
}
