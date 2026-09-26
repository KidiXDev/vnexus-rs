import { formatPlaytime } from '@/lib/format';
import type { DailyPlaytime } from '@/types/models';

export interface PlaytimeBucket {
  key: string;
  label: string;
  hours: number;
  seconds: number;
}

const DAY_MS = 24 * 60 * 60 * 1000;
const shortMonth = new Intl.DateTimeFormat(undefined, { month: 'short' });
const shortDay = new Intl.DateTimeFormat(undefined, {
  day: 'numeric',
  month: 'short'
});

export function formatDuration(seconds: number): string {
  return seconds > 0 ? formatPlaytime(seconds) : '0m';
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
