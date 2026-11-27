import { useNavigate } from 'react-router';

import { CoverImage } from '@/components/CoverImage';
import { formatDuration } from '@/lib/statistics';
import type { GamePlaytime, PlaySession, TagPlaytime } from '@/types/models';

import { EmptyHistory, StatisticsPanel } from './StatisticsPanel';

const sessionDate = new Intl.DateTimeFormat(undefined, {
  day: 'numeric',
  month: 'short',
  hour: '2-digit',
  minute: '2-digit'
});

function Thumbnail({
  title,
  cover320
}: {
  title: string;
  cover320: string | null;
}) {
  return (
    <span className="block aspect-2/3 w-9 shrink-0 overflow-hidden rounded-sm">
      <CoverImage
        title={title}
        cover320={cover320}
        cover640={null}
        displayWidth={36}
      />
    </span>
  );
}

function ShareBar({ value, max }: { value: number; max: number }) {
  return (
    <span className="mt-1.5 block h-1.5 overflow-hidden rounded-full bg-muted">
      <span
        className="block h-full rounded-full bg-primary"
        style={{ width: `${max > 0 ? Math.max(2, (value / max) * 100) : 0}%` }}
      />
    </span>
  );
}

function EmptyList({ label }: { label: string }) {
  return (
    <p className="flex h-48 items-center justify-center text-sm text-muted-foreground">
      {label}
    </p>
  );
}

export function TopGamesList({ games }: { games: GamePlaytime[] }) {
  const navigate = useNavigate();
  const max = games[0]?.playtimeSeconds ?? 0;
  return (
    <StatisticsPanel
      title="Most Played"
      description="Games with the most total playtime"
    >
      {games.length === 0 ? (
        <EmptyList label="No playtime yet." />
      ) : (
        <ol className="space-y-1">
          {games.map((game, index) => (
            <li key={game.gameId}>
              <button
                type="button"
                className="flex w-full items-center gap-3 rounded-lg p-2 text-left transition-colors hover:bg-muted/60 focus-visible:outline-2 focus-visible:outline-primary"
                onClick={() => navigate(`/game/${game.gameId}`)}
              >
                <span className="w-5 shrink-0 text-center text-sm text-muted-foreground tabular-nums">
                  {index + 1}
                </span>
                <Thumbnail title={game.title} cover320={game.cover320} />
                <span className="min-w-0 flex-1">
                  <span className="flex items-baseline justify-between gap-3">
                    <span className="truncate text-sm font-medium">
                      {game.title}
                    </span>
                    <span className="shrink-0 text-sm text-muted-foreground tabular-nums">
                      {formatDuration(game.playtimeSeconds)}
                    </span>
                  </span>
                  <ShareBar value={game.playtimeSeconds} max={max} />
                </span>
              </button>
            </li>
          ))}
        </ol>
      )}
    </StatisticsPanel>
  );
}

export function TopTagsList({ tags }: { tags: TagPlaytime[] }) {
  const max = tags[0]?.playtimeSeconds ?? 0;
  return (
    <StatisticsPanel
      title="Favorite Tags"
      description="Tags weighted by the playtime of their games"
    >
      {tags.length === 0 ? (
        <EmptyList label="Play tagged games to see your favorite tags." />
      ) : (
        <ul className="space-y-3">
          {tags.map((tag) => (
            <li key={tag.tag}>
              <span className="flex items-baseline justify-between gap-3 text-sm">
                <span className="truncate font-medium">{tag.tag}</span>
                <span className="shrink-0 text-muted-foreground tabular-nums">
                  {formatDuration(tag.playtimeSeconds)} · {tag.gameCount}{' '}
                  {tag.gameCount === 1 ? 'game' : 'games'}
                </span>
              </span>
              <ShareBar value={tag.playtimeSeconds} max={max} />
            </li>
          ))}
        </ul>
      )}
    </StatisticsPanel>
  );
}

export function RecentSessionsList({ sessions }: { sessions: PlaySession[] }) {
  const navigate = useNavigate();
  return (
    <StatisticsPanel
      title="Recent Sessions"
      description="Your latest play sessions"
    >
      {sessions.length === 0 ? (
        <EmptyHistory />
      ) : (
        <ul className="space-y-1">
          {sessions.map((session) => (
            <li key={`${session.gameId}-${session.startedAt}`}>
              <button
                type="button"
                className="flex w-full items-center gap-3 rounded-lg p-2 text-left transition-colors hover:bg-muted/60 focus-visible:outline-2 focus-visible:outline-primary"
                onClick={() => navigate(`/game/${session.gameId}`)}
              >
                <Thumbnail title={session.title} cover320={session.cover320} />
                <span className="min-w-0 flex-1">
                  <span className="block truncate text-sm font-medium">
                    {session.title}
                  </span>
                  <span className="block text-xs text-muted-foreground">
                    {sessionDate.format(session.startedAt * 1000)}
                  </span>
                </span>
                <span className="shrink-0 text-sm text-muted-foreground tabular-nums">
                  {formatDuration(session.seconds)}
                </span>
              </button>
            </li>
          ))}
        </ul>
      )}
    </StatisticsPanel>
  );
}
