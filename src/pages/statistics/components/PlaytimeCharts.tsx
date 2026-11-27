import { useState } from 'react';
import { Bar, BarChart, CartesianGrid, XAxis, YAxis } from 'recharts';

import { Button } from '@/components/ui/button';
import { ButtonGroup } from '@/components/ui/button-group';
import {
  ChartContainer,
  ChartTooltip,
  ChartTooltipContent,
  type ChartConfig
} from '@/components/ui/chart';
import {
  dailyBuckets,
  formatDuration,
  monthlyBuckets,
  type PlaytimeBucket
} from '@/lib/statistics';
import type { DailyPlaytime } from '@/types/models';

import { EmptyHistory, StatisticsPanel } from './StatisticsPanel';

const chartConfig = {
  hours: { label: 'Playtime', color: 'var(--primary)' }
} satisfies ChartConfig;

const ranges = [
  {
    id: '30d',
    label: '30 days',
    buckets: (daily: DailyPlaytime[]) => dailyBuckets(daily, 30)
  },
  {
    id: '90d',
    label: '90 days',
    buckets: (daily: DailyPlaytime[]) => dailyBuckets(daily, 90)
  },
  {
    id: '12m',
    label: '12 months',
    buckets: (daily: DailyPlaytime[]) => monthlyBuckets(daily, 12)
  }
] as const;

const weekdayOrder = [1, 2, 3, 4, 5, 6, 0];
const weekdayName = new Intl.DateTimeFormat(undefined, { weekday: 'short' });

function playtimeTooltipRow(
  _value: unknown,
  _name: unknown,
  item: { payload?: { seconds?: number } }
) {
  return (
    <span className="flex w-full items-center justify-between gap-4">
      <span className="text-muted-foreground">Playtime</span>
      <span className="font-mono font-medium text-foreground tabular-nums">
        {formatDuration(item.payload?.seconds ?? 0)}
      </span>
    </span>
  );
}

function PlaytimeBarChart({
  data,
  className = 'h-64'
}: {
  data: PlaytimeBucket[];
  className?: string;
}) {
  return (
    <ChartContainer
      config={chartConfig}
      className={`aspect-auto w-full ${className}`}
    >
      <BarChart data={data} margin={{ top: 8, right: 16, left: 0, bottom: 0 }}>
        <CartesianGrid vertical={false} />
        <XAxis
          dataKey="label"
          tickLine={false}
          axisLine={false}
          tickMargin={8}
          minTickGap={16}
        />
        <YAxis
          tickLine={false}
          axisLine={false}
          width={40}
          allowDecimals={false}
          tickFormatter={(hours: number) => `${hours}h`}
        />
        <ChartTooltip
          cursor={{ fill: 'var(--muted)' }}
          content={<ChartTooltipContent formatter={playtimeTooltipRow} />}
        />
        <Bar
          dataKey="hours"
          fill="var(--color-hours)"
          radius={[4, 4, 0, 0]}
          maxBarSize={36}
        />
      </BarChart>
    </ChartContainer>
  );
}

export function ActivityChart({
  daily,
  hasHistory
}: {
  daily: DailyPlaytime[];
  hasHistory: boolean;
}) {
  const [rangeId, setRangeId] = useState<(typeof ranges)[number]['id']>('30d');
  const range =
    ranges.find((candidate) => candidate.id === rangeId) ?? ranges[0];
  const buckets = range.buckets(daily);
  const total = buckets.reduce((sum, bucket) => sum + bucket.seconds, 0);
  return (
    <StatisticsPanel
      title="Activity"
      description={
        hasHistory
          ? `${formatDuration(total)} played in the last ${range.label}`
          : 'Playtime per day'
      }
      action={
        <ButtonGroup aria-label="Activity range">
          {ranges.map((candidate) => (
            <Button
              key={candidate.id}
              size="sm"
              variant={candidate.id === rangeId ? 'secondary' : 'outline'}
              aria-pressed={candidate.id === rangeId}
              onClick={() => setRangeId(candidate.id)}
            >
              {candidate.label}
            </Button>
          ))}
        </ButtonGroup>
      }
    >
      {hasHistory ? <PlaytimeBarChart data={buckets} /> : <EmptyHistory />}
    </StatisticsPanel>
  );
}

export function WeekdayChart({
  byWeekday,
  hasHistory
}: {
  byWeekday: number[];
  hasHistory: boolean;
}) {
  const data = weekdayOrder.map((day) => {
    const seconds = byWeekday[day] ?? 0;
    return {
      key: String(day),
      label: weekdayName.format(new Date(2023, 0, 1 + day)),
      seconds,
      hours: seconds / 3600
    };
  });
  return (
    <StatisticsPanel title="By Day of Week" description="When you usually play">
      {hasHistory ? (
        <PlaytimeBarChart data={data} className="h-52" />
      ) : (
        <EmptyHistory />
      )}
    </StatisticsPanel>
  );
}

export function HourChart({
  byHour,
  hasHistory
}: {
  byHour: number[];
  hasHistory: boolean;
}) {
  const data = byHour.map((seconds, hour) => ({
    key: String(hour),
    label: `${String(hour).padStart(2, '0')}:00`,
    seconds,
    hours: seconds / 3600
  }));
  return (
    <StatisticsPanel title="By Time of Day" description="Session start times">
      {hasHistory ? (
        <PlaytimeBarChart data={data} className="h-52" />
      ) : (
        <EmptyHistory />
      )}
    </StatisticsPanel>
  );
}
