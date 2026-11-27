import { useQuery } from '@tanstack/react-query';
import {
  CalendarCheck,
  Clock,
  Flame,
  Gamepad2,
  History,
  Timer,
  type LucideIcon
} from 'lucide-react';

import { ErrorState, LoadingState, Page } from '@/components/Page';
import { api, errorMessage } from '@/lib/api';
import { queryKeys } from '@/lib/query';
import { formatDuration, formatPercent, playStreaks } from '@/lib/statistics';

import {
  FavoriteTagsChart,
  PlaytimeShareChart
} from './components/DistributionCharts';
import {
  ActivityChart,
  HourChart,
  WeekdayChart
} from './components/PlaytimeCharts';
import { RecentSessionsList, TopGamesList } from './components/RankedLists';

const title = 'Statistics';
const subtitle = 'Your reading habits at a glance';

function days(count: number) {
  return `${count} ${count === 1 ? 'day' : 'days'}`;
}

function StatTile({
  icon: Icon,
  label,
  value,
  detail,
  progress
}: {
  icon: LucideIcon;
  label: string;
  value: string;
  detail: string;
  progress?: number;
}) {
  return (
    <div className="glassmorphism rounded-xl border-border/30 p-4">
      <span className="flex items-center gap-2 text-sm text-muted-foreground">
        <Icon className="size-4" aria-hidden="true" /> {label}
      </span>
      <strong className="mt-2 block text-2xl font-semibold tabular-nums">
        {value}
      </strong>
      <span className="mt-0.5 block text-xs text-muted-foreground">
        {detail}
      </span>
      {typeof progress === 'number' ? (
        <span
          className="mt-2 block h-1.5 overflow-hidden rounded-full bg-muted"
          aria-hidden="true"
        >
          <span
            className="block h-full rounded-full bg-chart-1"
            style={{ width: `${Math.min(100, Math.max(0, progress * 100))}%` }}
          />
        </span>
      ) : null}
    </div>
  );
}

export default function StatisticsPage() {
  const statistics = useQuery({
    queryKey: queryKeys.statistics,
    queryFn: api.getStatistics,
    staleTime: 0
  });

  if (statistics.isPending)
    return (
      <Page title={title} subtitle={subtitle}>
        <LoadingState label="Loading statistics…" />
      </Page>
    );
  if (statistics.isError)
    return (
      <Page title={title} subtitle={subtitle}>
        <ErrorState
          message={errorMessage(statistics.error)}
          retry={() => void statistics.refetch()}
        />
      </Page>
    );

  const data = statistics.data;
  const hasHistory = data.sessionCount > 0;
  const streaks = playStreaks(data.daily);
  const playedRatio =
    data.gameCount > 0 ? data.playedCount / data.gameCount : 0;

  return (
    <Page title={title} subtitle={subtitle}>
      <div className="space-y-6 pb-8">
        <div className="grid grid-cols-2 gap-4 lg:grid-cols-3 2xl:grid-cols-6">
          <StatTile
            icon={Clock}
            label="Total Playtime"
            value={formatDuration(data.totalPlaytimeSeconds)}
            detail="Across your whole library"
          />
          <StatTile
            icon={Gamepad2}
            label="Games Played"
            value={`${data.playedCount} / ${data.gameCount}`}
            detail={
              data.gameCount > 0
                ? `${formatPercent(playedRatio)} of library · ${data.gameCount - data.playedCount} unplayed`
                : 'No games in library'
            }
            progress={data.gameCount > 0 ? playedRatio : undefined}
          />
          <StatTile
            icon={History}
            label="Sessions"
            value={String(data.sessionCount)}
            detail={`${formatDuration(data.trackedSeconds)} recorded`}
          />
          <StatTile
            icon={Timer}
            label="Average Session"
            value={formatDuration(
              hasHistory ? data.trackedSeconds / data.sessionCount : 0
            )}
            detail={`Longest ${formatDuration(data.longestSessionSeconds)}`}
          />
          <StatTile
            icon={Flame}
            label="Current Streak"
            value={days(streaks.current)}
            detail={`Best ${days(streaks.best)} this year`}
          />
          <StatTile
            icon={CalendarCheck}
            label="Days Played"
            value={String(data.daily.length)}
            detail="In the last 12 months"
          />
        </div>

        <div className="grid gap-6 xl:grid-cols-3">
          <ActivityChart
            daily={data.daily}
            hasHistory={hasHistory}
            className="xl:col-span-2"
          />
          <PlaytimeShareChart
            games={data.topGames}
            totalPlaytimeSeconds={data.totalPlaytimeSeconds}
          />
        </div>

        <div className="grid gap-6 xl:grid-cols-2">
          <WeekdayChart byWeekday={data.byWeekday} hasHistory={hasHistory} />
          <HourChart byHour={data.byHour} hasHistory={hasHistory} />
        </div>

        <div className="grid gap-6 xl:grid-cols-3">
          <TopGamesList games={data.topGames} />
          <FavoriteTagsChart tags={data.topTags} />
          <RecentSessionsList sessions={data.recentSessions} />
        </div>
      </div>
    </Page>
  );
}
