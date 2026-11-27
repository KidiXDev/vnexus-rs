import { describe, expect, it } from 'vitest';

import {
  dailyBuckets,
  dayPeriodSlices,
  formatPercent,
  hourBuckets,
  monthlyBuckets,
  playStreaks,
  playtimeShareSlices,
  tagChartItems,
  weekdayBuckets
} from '@/lib/statistics';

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

  it('computes playtime share slices with an Other remainder when needed', () => {
    const topGames = [
      { gameId: 'g1', title: 'Alpha', cover320: null, playtimeSeconds: 7200 },
      { gameId: 'g2', title: 'Beta', cover320: null, playtimeSeconds: 1800 }
    ];
    const withOther = playtimeShareSlices(topGames, 10_000, 5);
    expect(withOther.map((slice) => [slice.key, slice.seconds])).toEqual([
      ['g1', 7200],
      ['g2', 1800],
      ['other', 1000]
    ]);
    expect(withOther[0].share).toBeCloseTo(0.72);
    expect(withOther[2].gameId).toBeNull();

    const exact = playtimeShareSlices(topGames, 9000, 5);
    expect(exact).toHaveLength(2);
    expect(playtimeShareSlices([], 0)).toEqual([]);
  });

  it('groups hourly playtime into four day periods and annotates hours', () => {
    const byHour = Array.from({ length: 24 }, () => 0);
    byHour[2] = 1800;
    byHour[9] = 900;
    byHour[14] = 2700;
    byHour[22] = 3600;

    const periods = dayPeriodSlices(byHour);
    expect(periods.map((period) => [period.id, period.seconds])).toEqual([
      ['night', 1800],
      ['morning', 900],
      ['afternoon', 2700],
      ['evening', 3600]
    ]);
    expect(periods[3].share).toBeCloseTo(0.4);

    const hours = hourBuckets(byHour);
    expect(hours).toHaveLength(24);
    expect(hours[2].period).toBe('night');
    expect(hours[22].period).toBe('evening');
  });

  it('orders weekdays Mon–Sun with relative shares', () => {
    const buckets = weekdayBuckets([1800, 3600, 0, 0, 0, 0, 1800]);
    expect(buckets.map((day) => day.key)).toEqual([
      '1',
      '2',
      '3',
      '4',
      '5',
      '6',
      '0'
    ]);
    expect(buckets[0].share).toBeCloseTo(0.5);
    expect(buckets[6].share).toBeCloseTo(0.25);
  });

  it('truncates long tag labels and formats percentages', () => {
    const items = tagChartItems([
      {
        tag: 'Very Long Visual Novel Tag Name',
        gameCount: 3,
        playtimeSeconds: 5400
      }
    ]);
    expect(items[0].shortLabel.endsWith('…')).toBe(true);
    expect(items[0].shortLabel.length).toBeLessThanOrEqual(18);
    expect(formatPercent(0)).toBe('0%');
    expect(formatPercent(0.004)).toBe('<1%');
    expect(formatPercent(0.426)).toBe('43%');
  });
});
