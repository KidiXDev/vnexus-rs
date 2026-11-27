import { formatPlaytime } from '@/lib/format';
import type { DailyPlaytime, GamePlaytime, TagPlaytime } from '@/types/models';

export interface PlaytimeBucket {
  key: string;
  label: string;
  hours: number;
  seconds: number;
}

export interface WeekdayBucket extends PlaytimeBucket {
  share: number;
}

export type DayPeriodId = 'night' | 'morning' | 'afternoon' | 'evening';

export interface DayPeriodMeta {
  id: DayPeriodId;
  label: string;
  range: string;
  fill: string;
}

export interface HourBucket extends PlaytimeBucket {
  hour: number;
  period: DayPeriodId;
  fill: string;
}

export interface DayPeriodSlice extends DayPeriodMeta {
  seconds: number;
  hours: number;
  share: number;
}

export interface PlaytimeShareSlice {
  key: string;
  gameId: string | null;
  label: string;
  seconds: number;
  hours: number;
  share: number;
  fill: string;
}

export interface TagChartItem {
  key: string;
  tag: string;
  shortLabel: string;
  gameCount: number;
  seconds: number;
  hours: number;
  fill: string;
}

export const CHART_COLORS = [
  'var(--chart-1)',
  'var(--chart-2)',
  'var(--chart-3)',
  'var(--chart-4)',
  'var(--chart-5)',
  'var(--chart-6)'
] as const;

export const DAY_PERIODS: readonly DayPeriodMeta[] = [
  {
    id: 'night',
    label: 'Night',
    range: '00:00–05:59',
    fill: 'var(--chart-3)'
  },
  {
    id: 'morning',
    label: 'Morning',
    range: '06:00–11:59',
    fill: 'var(--chart-5)'
  },
  {
    id: 'afternoon',
    label: 'Afternoon',
    range: '12:00–17:59',
    fill: 'var(--chart-2)'
  },
  {
    id: 'evening',
    label: 'Evening',
    range: '18:00–23:59',
    fill: 'var(--chart-1)'
  }
];

const DAY_MS = 24 * 60 * 60 * 1000;
const WEEKDAY_ORDER = [1, 2, 3, 4, 5, 6, 0] as const;
const shortMonth = new Intl.DateTimeFormat(undefined, { month: 'short' });
const shortDay = new Intl.DateTimeFormat(undefined, {
  day: 'numeric',
  month: 'short'
});
const weekdayName = new Intl.DateTimeFormat(undefined, { weekday: 'short' });

export function formatDuration(seconds: number): string {
  return seconds > 0 ? formatPlaytime(seconds) : '0m';
}

export function formatPercent(share: number): string {
  if (!Number.isFinite(share) || share <= 0) return '0%';
  const pct = share * 100;
  if (pct < 1) return '<1%';
  return `${Math.round(pct)}%`;
}

export function localDateKey(date: Date): string {
  const month = String(date.getMonth() + 1).padStart(2, '0');
  const day = String(date.getDate()).padStart(2, '0');
  return `${date.getFullYear()}-${month}-${day}`;
}

function bucket(key: string, label: string, seconds: number): PlaytimeBucket {
  return { key, label, seconds, hours: seconds / 3600 };
}

function secondsByDay(daily: DailyPlaytime[]) {
  return new Map(daily.map((day) => [day.date, day.seconds]));
}

export function dailyBuckets(
  daily: DailyPlaytime[],
  days: number,
  today = new Date()
): PlaytimeBucket[] {
  const totals = secondsByDay(daily);
  return Array.from({ length: days }, (_, index) => {
    const date = new Date(
      today.getFullYear(),
      today.getMonth(),
      today.getDate() - (days - 1 - index)
    );
    const key = localDateKey(date);
    return bucket(key, shortDay.format(date), totals.get(key) ?? 0);
  });
}

export function monthlyBuckets(
  daily: DailyPlaytime[],
  months: number,
  today = new Date()
): PlaytimeBucket[] {
  const totals = new Map<string, number>();
  for (const day of daily) {
    const key = day.date.slice(0, 7);
    totals.set(key, (totals.get(key) ?? 0) + day.seconds);
  }
  return Array.from({ length: months }, (_, index) => {
    const date = new Date(
      today.getFullYear(),
      today.getMonth() - (months - 1 - index),
      1
    );
    const key = localDateKey(date).slice(0, 7);
    return bucket(key, shortMonth.format(date), totals.get(key) ?? 0);
  });
}

export function weekdayBuckets(byWeekday: number[]): WeekdayBucket[] {
  let total = 0;
  for (const day of WEEKDAY_ORDER) {
    total += byWeekday[day] ?? 0;
  }
  return WEEKDAY_ORDER.map((day) => {
    const seconds = byWeekday[day] ?? 0;
    return {
      key: String(day),
      label: weekdayName.format(new Date(2023, 0, 1 + day)),
      seconds,
      hours: seconds / 3600,
      share: total > 0 ? seconds / total : 0
    };
  });
}

export function periodForHour(hour: number): DayPeriodMeta {
  if (hour < 6) return DAY_PERIODS[0];
  if (hour < 12) return DAY_PERIODS[1];
  if (hour < 18) return DAY_PERIODS[2];
  return DAY_PERIODS[3];
}

export function hourBuckets(byHour: number[]): HourBucket[] {
  return Array.from({ length: 24 }, (_, hour) => {
    const seconds = byHour[hour] ?? 0;
    const period = periodForHour(hour);
    return {
      key: String(hour),
      hour,
      label: `${String(hour).padStart(2, '0')}:00`,
      seconds,
      hours: seconds / 3600,
      period: period.id,
      fill: period.fill
    };
  });
}

export function dayPeriodSlices(byHour: number[]): DayPeriodSlice[] {
  const totals: Record<DayPeriodId, number> = {
    night: 0,
    morning: 0,
    afternoon: 0,
    evening: 0
  };
  let grandTotal = 0;
  for (let hour = 0; hour < 24; hour += 1) {
    const seconds = byHour[hour] ?? 0;
    totals[periodForHour(hour).id] += seconds;
    grandTotal += seconds;
  }
  return DAY_PERIODS.map((period) => {
    const seconds = totals[period.id];
    return {
      ...period,
      seconds,
      hours: seconds / 3600,
      share: grandTotal > 0 ? seconds / grandTotal : 0
    };
  });
}

export function playtimeShareSlices(
  topGames: GamePlaytime[],
  totalPlaytimeSeconds: number,
  maxGames = 5
): PlaytimeShareSlice[] {
  const featured = topGames
    .filter((game) => game.playtimeSeconds > 0)
    .slice(0, maxGames);
  if (featured.length === 0) return [];

  const featuredSeconds = featured.reduce(
    (sum, game) => sum + game.playtimeSeconds,
    0
  );
  const total = Math.max(totalPlaytimeSeconds, featuredSeconds);
  const otherSeconds = Math.max(0, total - featuredSeconds);

  const slices: PlaytimeShareSlice[] = featured.map((game, index) => ({
    key: game.gameId,
    gameId: game.gameId,
    label: game.title,
    seconds: game.playtimeSeconds,
    hours: game.playtimeSeconds / 3600,
    share: total > 0 ? game.playtimeSeconds / total : 0,
    fill: CHART_COLORS[index % CHART_COLORS.length]
  }));

  if (otherSeconds > 0) {
    slices.push({
      key: 'other',
      gameId: null,
      label: 'Other games',
      seconds: otherSeconds,
      hours: otherSeconds / 3600,
      share: total > 0 ? otherSeconds / total : 0,
      fill: 'var(--chart-other)'
    });
  }

  return slices;
}

function truncateLabel(value: string, maxLength: number): string {
  if (value.length <= maxLength) return value;
  return `${value.slice(0, maxLength - 1).trimEnd()}…`;
}

export function tagChartItems(
  tags: TagPlaytime[],
  maxTags = 8
): TagChartItem[] {
  return tags
    .filter((item) => item.playtimeSeconds > 0)
    .slice(0, maxTags)
    .map((item, index) => ({
      key: item.tag,
      tag: item.tag,
      shortLabel: truncateLabel(item.tag, 18),
      gameCount: item.gameCount,
      seconds: item.playtimeSeconds,
      hours: item.playtimeSeconds / 3600,
      fill: CHART_COLORS[index % CHART_COLORS.length]
    }));
}

export function playStreaks(daily: DailyPlaytime[], today = new Date()) {
  const played = new Set(
    daily.filter((day) => day.seconds > 0).map((day) => day.date)
  );
  let best = 0;
  let run = 0;
  let previous: number | null = null;
  for (const key of [...played].toSorted()) {
    const time = new Date(`${key}T00:00:00`).getTime();
    run =
      previous !== null && Math.round((time - previous) / DAY_MS) === 1
        ? run + 1
        : 1;
    best = Math.max(best, run);
    previous = time;
  }
  const cursor = new Date(
    today.getFullYear(),
    today.getMonth(),
    today.getDate()
  );
  if (!played.has(localDateKey(cursor))) cursor.setDate(cursor.getDate() - 1);
  let current = 0;
  while (played.has(localDateKey(cursor))) {
    current += 1;
    cursor.setDate(cursor.getDate() - 1);
  }
  return { current, best };
}
