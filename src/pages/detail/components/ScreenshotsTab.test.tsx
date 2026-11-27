// @vitest-environment jsdom

import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';

import type { VndbContentConfig, VndbScreenshot } from '@/types/models';

import { ScreenshotsTab } from './ScreenshotsTab';

const { api } = vi.hoisted(() => ({
  api: {
    getVndbScreenshots: vi.fn(),
    getScreenshotThumbnail: vi.fn()
  }
}));

vi.mock('@/lib/api', () => ({ api, errorMessage: String }));
vi.mock('@/lib/image-cache', () => ({
  isImageReady: () => false,
  markImageReady: () => {},
  preloadImage: () => Promise.resolve()
}));

const config: VndbContentConfig = {
  explicit: 'explicit',
  violence: 'graphic',
  filtered: 'show',
  spoiler: 'none'
};

const screenshots: VndbScreenshot[] = [1, 2, 3].map((index) => ({
  image: {
    url: `https://t.vndb.org/sf/00/${index}.jpg`,
    thumbnailUrl: null,
    width: 1280,
    height: 720,
    sexual: 0,
    violence: 0
  }
}));

afterEach(cleanup);

describe('ScreenshotsTab viewer', () => {
  it('moves between screenshots with the arrow keys, wrapping around', async () => {
    api.getVndbScreenshots.mockResolvedValue(screenshots);
    api.getScreenshotThumbnail.mockRejectedValue(new Error('offline'));
    const client = new QueryClient({
      defaultOptions: { queries: { retry: false } }
    });
    render(
      <QueryClientProvider client={client}>
        <ScreenshotsTab vndbId="v1" config={config} />
      </QueryClientProvider>
    );

    fireEvent.click(
      await screen.findByRole('button', { name: 'Open screenshot 1' })
    );
    const dialog = await screen.findByRole('dialog');
    const shown = () =>
      dialog.querySelector('img')?.getAttribute('src') ?? null;
    expect(shown()).toBe(screenshots[0].image.url);

    fireEvent.keyDown(dialog, { key: 'ArrowRight' });
    expect(shown()).toBe(screenshots[1].image.url);

    fireEvent.keyDown(dialog, { key: 'ArrowLeft' });
    fireEvent.keyDown(dialog, { key: 'ArrowLeft' });
    expect(shown()).toBe(screenshots[2].image.url);
  });
});
