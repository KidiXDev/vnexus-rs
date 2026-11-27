import { describe, expect, it } from 'vitest';

import { dailyBuckets, monthlyBuckets, playStreaks } from '@/lib/statistics';

const today = new Date(2026, 2, 10, 15);
const daily = [
  { date: '2026-01-31', seconds: 3600 },
  { date: '2026-03-01', seconds: 60 },
  { date: '2026-03-02', seconds: 60 },
  { date: '2026-03-03', seconds: 60 },
  { date: '2026-03-08', seconds: 1800 },
  { date: '2026-03-09', seconds: 1800 }
];

describe('statistics buckets', () => {
  it('fills missing days up to today', () => {
    const buckets = dailyBuckets(daily, 3, today);
    expect(buckets.map((day) => [day.key, day.seconds])).toEqual([
      ['2026-03-08', 1800],
      ['2026-03-09', 1800],
      ['2026-03-10', 0]
    ]);
    expect(buckets[0].hours).toBe(0.5);
  });

  it('sums days into months', () => {
    expect(
      monthlyBuckets(daily, 3, today).map((month) => [month.key, month.seconds])
    ).toEqual([
      ['2026-01', 3600],
      ['2026-02', 0],
      ['2026-03', 3780]
    ]);
  });

  it('keeps the current streak alive until the day is over', () => {
    expect(playStreaks(daily, today)).toEqual({ current: 2, best: 3 });
    expect(playStreaks(daily, new Date(2026, 2, 11))).toEqual({
      current: 0,
      best: 3
    });
  });
});
