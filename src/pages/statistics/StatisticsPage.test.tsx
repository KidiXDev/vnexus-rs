// @vitest-environment jsdom
import '@testing-library/jest-dom/vitest';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { cleanup, render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter, Route, Routes } from 'react-router';
import { afterEach, describe, expect, it, vi } from 'vitest';

import { api } from '@/lib/api';
import type { Statistics } from '@/types/models';

import StatisticsPage from './StatisticsPage';

class MockResizeObserver {
  private readonly callback: ResizeObserverCallback;

  constructor(callback: ResizeObserverCallback) {
    this.callback = callback;
  }

  observe(target: Element) {
    this.callback(
      [
        {
          target,
          contentRect: {
            width: 480,
            height: 240,
            top: 0,
            left: 0,
            bottom: 240,
            right: 480,
            x: 0,
            y: 0,
            toJSON: () => ({})
          }
        } as ResizeObserverEntry
      ],
      this
    );
  }

  unobserve() {}
  disconnect() {}
}

globalThis.ResizeObserver = MockResizeObserver;
vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect').mockReturnValue({
  width: 480,
  height: 240,
  top: 0,
  left: 0,
  bottom: 240,
  right: 480,
  x: 0,
  y: 0,
  toJSON: () => ({})
});

const sampleStatistics: Statistics = {
  gameCount: 10,
  playedCount: 6,
  totalPlaytimeSeconds: 36_000,
  sessionCount: 12,
  trackedSeconds: 30_000,
  longestSessionSeconds: 7200,
  daily: [
    { date: '2026-11-26', seconds: 3600 },
    { date: '2026-11-27', seconds: 7200 }
  ],
  byWeekday: [1800, 3600, 0, 1800, 0, 3600, 7200],
  byHour: Array.from({ length: 24 }, (_, hour) => (hour === 22 ? 7200 : 600)),
  topGames: [
    {
      gameId: 'g1',
      title: 'Clannad',
      cover320: null,
      playtimeSeconds: 18_000
    },
    {
      gameId: 'g2',
      title: 'Steins;Gate',
      cover320: null,
      playtimeSeconds: 10_800
    }
  ],
  topTags: [
    { tag: 'Nakige', gameCount: 3, playtimeSeconds: 21_600 },
    { tag: 'Sci-Fi', gameCount: 2, playtimeSeconds: 10_800 }
  ],
  recentSessions: [
    {
      gameId: 'g1',
      title: 'Clannad',
      cover320: null,
      startedAt: 1_764_200_000,
      seconds: 3600
    }
  ]
};

function renderPage(data: Statistics) {
  vi.spyOn(api, 'getStatistics').mockResolvedValue(data);
  const client = new QueryClient({
    defaultOptions: { queries: { retry: false } }
  });
  return render(
    <QueryClientProvider client={client}>
      <MemoryRouter initialEntries={['/stats']}>
        <Routes>
          <Route path="/stats" element={<StatisticsPage />} />
          <Route path="/game/:id" element={<div>Game detail route</div>} />
        </Routes>
      </MemoryRouter>
    </QueryClientProvider>
  );
}

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});

describe('StatisticsPage', () => {
  it('renders charts, toggles time-of-day periods pie view, and navigates from playtime share', async () => {
    const user = userEvent.setup();
    renderPage(sampleStatistics);

    expect(await screen.findByText('Playtime Share')).toBeInTheDocument();
    expect(screen.getByText('By Day of Week')).toBeInTheDocument();
    expect(screen.getByText('By Time of Day')).toBeInTheDocument();
    expect(screen.getByText('Favorite Tags')).toBeInTheDocument();
    expect(screen.getByText('Other games')).toBeInTheDocument();
    expect(screen.getByText('60% of library · 4 unplayed')).toBeInTheDocument();

    await user.click(screen.getByRole('button', { name: '12 months' }));
    expect(screen.getByRole('button', { name: '12 months' })).toHaveAttribute(
      'aria-pressed',
      'true'
    );

    await user.click(screen.getByRole('button', { name: 'Periods' }));
    expect(screen.getByText('18:00–23:59')).toBeInTheDocument();

    const clannadButtons = screen.getAllByRole('button', { name: /Clannad/iu });
    await user.click(clannadButtons[0]);
    expect(screen.getByText('Game detail route')).toBeInTheDocument();
  });

  it('shows empty states cleanly when no sessions exist', async () => {
    renderPage({
      gameCount: 0,
      playedCount: 0,
      totalPlaytimeSeconds: 0,
      sessionCount: 0,
      trackedSeconds: 0,
      longestSessionSeconds: 0,
      daily: [],
      byWeekday: Array.from({ length: 7 }, () => 0),
      byHour: Array.from({ length: 24 }, () => 0),
      topGames: [],
      topTags: [],
      recentSessions: []
    });

    expect(await screen.findByText('No games in library')).toBeInTheDocument();
    expect(screen.getAllByText('No playtime yet.')).toHaveLength(2);
    expect(
      screen.getByText('Play tagged games to see your favorite tags.')
    ).toBeInTheDocument();
  });
});
