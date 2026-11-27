import { useId, useState } from 'react';
import {
  Area,
  AreaChart,
  Bar,
  BarChart,
  CartesianGrid,
  Pie,
  PieChart,
  PolarAngleAxis,
  PolarGrid,
  Radar,
  RadarChart,
  Rectangle,
  XAxis,
  YAxis,
  type BarShapeProps
} from 'recharts';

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
  dayPeriodSlices,
  formatDuration,
  formatPercent,
  hourBuckets,
  monthlyBuckets,
  weekdayBuckets,
  type PlaytimeBucket
} from '@/lib/statistics';
import type { DailyPlaytime } from '@/types/models';

import { EmptyHistory, StatisticsPanel } from './StatisticsPanel';

const activityConfig = {
  hours: { label: 'Playtime', color: 'var(--chart-1)' }
} satisfies ChartConfig;

const weekdayConfig = {
  hours: { label: 'Playtime', color: 'var(--chart-3)' }
} satisfies ChartConfig;

const hourConfig = {
  hours: { label: 'Playtime', color: 'var(--chart-1)' },
  night: { label: 'Night', color: 'var(--chart-3)' },
  morning: { label: 'Morning', color: 'var(--chart-5)' },
  afternoon: { label: 'Afternoon', color: 'var(--chart-2)' },
  evening: { label: 'Evening', color: 'var(--chart-1)' }
} satisfies ChartConfig;

const ranges = [
  {
    id: '30d',
    label: '30 days',
    kind: 'area',
    buckets: (daily: DailyPlaytime[]) => dailyBuckets(daily, 30)
  },
  {
    id: '90d',
    label: '90 days',
    kind: 'area',
    buckets: (daily: DailyPlaytime[]) => dailyBuckets(daily, 90)
  },
  {
    id: '12m',
    label: '12 months',
    kind: 'bar',
    buckets: (daily: DailyPlaytime[]) => monthlyBuckets(daily, 12)
  }
] as const;

const hourViews = [
  { id: 'hourly', label: 'Hourly' },
  { id: 'periods', label: 'Periods' }
] as const;

type ColoredBarProps = BarShapeProps & {
  payload?: { fill?: string };
};

function renderColoredBar(props: ColoredBarProps) {
  return (
    <Rectangle
      x={props.x}
      y={props.y}
      width={props.width}
      height={props.height}
      radius={props.radius}
      fill={props.payload?.fill ?? props.fill}
    />
  );
}

function playtimeTooltipRow(
  _value: unknown,
  _name: unknown,
  item: { payload?: { seconds?: number; share?: number } }
) {
  const seconds = item.payload?.seconds ?? 0;
  const share = item.payload?.share;
  return (
    <span className="flex w-full items-center justify-between gap-4">
      <span className="text-muted-foreground">Playtime</span>
      <span className="font-mono font-medium text-foreground tabular-nums">
        {share === undefined
          ? formatDuration(seconds)
          : `${formatDuration(seconds)} (${formatPercent(share)})`}
      </span>
    </span>
  );
}

function periodTooltipRow(
  _value: unknown,
  _name: unknown,
  item: {
    payload?: {
      label?: string;
      range?: string;
      seconds?: number;
      share?: number;
      fill?: string;
    };
  }
) {
  const payload = item.payload;
  return (
    <span className="flex w-full items-center justify-between gap-4">
      <span className="flex items-center gap-2">
        <span
          className="size-2.5 shrink-0 rounded-xs"
          style={{ backgroundColor: payload?.fill }}
          aria-hidden="true"
        />
        <span className="text-muted-foreground">
          {payload?.label}{' '}
          {payload?.range ? (
            <span className="text-xs opacity-75">({payload.range})</span>
          ) : null}
        </span>
      </span>
      <span className="font-mono font-medium text-foreground tabular-nums">
        {formatDuration(payload?.seconds ?? 0)} (
        {formatPercent(payload?.share ?? 0)})
      </span>
    </span>
  );
}

function ActivityAreaChart({ data }: { data: PlaytimeBucket[] }) {
  const gradientId = `activity-fill-${useId().replaceAll(':', '')}`;
  return (
    <ChartContainer
      config={activityConfig}
      className="aspect-auto h-64 min-h-64 w-full flex-1"
    >
      <AreaChart data={data} margin={{ top: 8, right: 16, left: 0, bottom: 0 }}>
        <defs>
          <linearGradient id={gradientId} x1="0" y1="0" x2="0" y2="1">
            <stop
              offset="5%"
              stopColor="var(--color-hours)"
              stopOpacity={0.35}
            />
            <stop
              offset="95%"
              stopColor="var(--color-hours)"
              stopOpacity={0.02}
            />
          </linearGradient>
        </defs>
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
          cursor={{ stroke: 'var(--border)', strokeDasharray: '4 4' }}
          content={<ChartTooltipContent formatter={playtimeTooltipRow} />}
        />
        <Area
          type="monotone"
          dataKey="hours"
          stroke="var(--color-hours)"
          strokeWidth={2}
          fill={`url(#${gradientId})`}
          activeDot={{ r: 4, fill: 'var(--color-hours)' }}
        />
      </AreaChart>
    </ChartContainer>
  );
}

function ActivityBarChart({ data }: { data: PlaytimeBucket[] }) {
  return (
    <ChartContainer
      config={activityConfig}
      className="aspect-auto h-64 min-h-64 w-full flex-1"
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
  hasHistory,
  className
}: {
  daily: DailyPlaytime[];
  hasHistory: boolean;
  className?: string;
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
          : 'Playtime over time'
      }
      className={className}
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
      {hasHistory ? (
        range.kind === 'area' ? (
          <ActivityAreaChart data={buckets} />
        ) : (
          <ActivityBarChart data={buckets} />
        )
      ) : (
        <EmptyHistory />
      )}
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
  const data = weekdayBuckets(byWeekday);
  const peak = data.reduce(
    (best, day) => (day.seconds > best.seconds ? day : best),
    data[0]
  );
  const description =
    hasHistory && peak && peak.seconds > 0
      ? `Most active on ${peak.label} · ${formatDuration(peak.seconds)}`
      : 'When you usually play';

  return (
    <StatisticsPanel title="By Day of Week" description={description}>
      {hasHistory ? (
        <ChartContainer
          config={weekdayConfig}
          className="mx-auto aspect-auto h-60 w-full max-w-md"
        >
          <RadarChart data={data} outerRadius="76%">
            <PolarGrid stroke="var(--border)" />
            <PolarAngleAxis
              dataKey="label"
              tick={{ fill: 'var(--muted-foreground)', fontSize: 12 }}
            />
            <ChartTooltip
              content={<ChartTooltipContent formatter={playtimeTooltipRow} />}
            />
            <Radar
              dataKey="hours"
              stroke="var(--color-hours)"
              strokeWidth={2}
              fill="var(--color-hours)"
              fillOpacity={0.28}
              dot={{ r: 3.5, fill: 'var(--color-hours)', fillOpacity: 1 }}
            />
          </RadarChart>
        </ChartContainer>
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
  const [view, setView] = useState<(typeof hourViews)[number]['id']>('hourly');
  const hours = hourBuckets(byHour);
  const periods = dayPeriodSlices(byHour);
  const activePeriods = periods.filter((period) => period.seconds > 0);
  const peakHour = hours.reduce(
    (best, item) => (item.seconds > best.seconds ? item : best),
    hours[0]
  );
  const peakPeriod = periods.reduce(
    (best, item) => (item.seconds > best.seconds ? item : best),
    periods[0]
  );

  let description = 'Session start times';
  if (hasHistory) {
    if (view === 'hourly' && peakHour && peakHour.seconds > 0) {
      description = `Peak around ${peakHour.label} · ${formatDuration(peakHour.seconds)}`;
    } else if (view === 'periods' && peakPeriod && peakPeriod.seconds > 0) {
      description = `Most sessions in ${peakPeriod.label} (${formatPercent(peakPeriod.share)})`;
    }
  }

  return (
    <StatisticsPanel
      title="By Time of Day"
      description={description}
      action={
        <ButtonGroup aria-label="Time of day view">
          {hourViews.map((option) => (
            <Button
              key={option.id}
              size="sm"
              variant={option.id === view ? 'secondary' : 'outline'}
              aria-pressed={option.id === view}
              onClick={() => setView(option.id)}
            >
              {option.label}
            </Button>
          ))}
        </ButtonGroup>
      }
    >
      {hasHistory ? (
        view === 'hourly' ? (
          <div className="space-y-3">
            <ChartContainer
              config={hourConfig}
              className="aspect-auto h-48 w-full"
            >
              <BarChart
                data={hours}
                margin={{ top: 8, right: 12, left: 0, bottom: 0 }}
              >
                <CartesianGrid vertical={false} />
                <XAxis
                  dataKey="label"
                  tickLine={false}
                  axisLine={false}
                  tickMargin={8}
                  minTickGap={20}
                />
                <YAxis
                  tickLine={false}
                  axisLine={false}
                  width={40}
                  allowDecimals={false}
                  tickFormatter={(value: number) => `${value}h`}
                />
                <ChartTooltip
                  cursor={{ fill: 'var(--muted)' }}
                  content={
                    <ChartTooltipContent formatter={playtimeTooltipRow} />
                  }
                />
                <Bar
                  dataKey="hours"
                  fill="var(--color-hours)"
                  radius={[4, 4, 0, 0]}
                  maxBarSize={24}
                  shape={renderColoredBar}
                />
              </BarChart>
            </ChartContainer>
            <div className="grid grid-cols-2 gap-2 sm:grid-cols-4">
              {periods.map((period) => (
                <div
                  key={period.id}
                  className="flex items-center justify-between gap-2 rounded-lg bg-muted/40 px-2.5 py-1.5 text-xs"
                >
                  <span className="flex items-center gap-1.5 truncate text-muted-foreground">
                    <span
                      className="size-2 shrink-0 rounded-full"
                      style={{ backgroundColor: period.fill }}
                      aria-hidden="true"
                    />
                    {period.label}
                  </span>
                  <span className="font-medium tabular-nums">
                    {formatPercent(period.share)}
                  </span>
                </div>
              ))}
            </div>
          </div>
        ) : (
          <div className="grid items-center gap-4 sm:grid-cols-2">
            <ChartContainer
              config={hourConfig}
              className="mx-auto aspect-square h-52 w-full max-w-52"
            >
              <PieChart>
                <ChartTooltip
                  content={
                    <ChartTooltipContent
                      hideLabel
                      formatter={periodTooltipRow}
                    />
                  }
                />
                <Pie
                  data={activePeriods}
                  dataKey="seconds"
                  nameKey="label"
                  innerRadius="54%"
                  outerRadius="86%"
                  paddingAngle={3}
                  cornerRadius={4}
                  strokeWidth={0}
                />
              </PieChart>
            </ChartContainer>
            <ul className="space-y-2">
              {periods.map((period) => (
                <li
                  key={period.id}
                  className="flex items-center justify-between gap-3 rounded-lg bg-muted/40 px-3 py-2 text-sm"
                >
                  <span className="min-w-0">
                    <span className="flex items-center gap-2 font-medium">
                      <span
                        className="size-2.5 shrink-0 rounded-full"
                        style={{ backgroundColor: period.fill }}
                        aria-hidden="true"
                      />
                      {period.label}
                    </span>
                    <span className="block pl-4.5 text-xs text-muted-foreground">
                      {period.range}
                    </span>
                  </span>
                  <span className="shrink-0 text-right tabular-nums">
                    <span className="block font-medium">
                      {formatPercent(period.share)}
                    </span>
                    <span className="block text-xs text-muted-foreground">
                      {formatDuration(period.seconds)}
                    </span>
                  </span>
                </li>
              ))}
            </ul>
          </div>
        )
      ) : (
        <EmptyHistory />
      )}
    </StatisticsPanel>
  );
}
