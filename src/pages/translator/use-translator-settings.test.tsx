// @vitest-environment jsdom

import { QueryClientProvider } from '@tanstack/react-query';
import { act, cleanup, renderHook } from '@testing-library/react';
import type { PropsWithChildren } from 'react';
import { afterEach, expect, it, vi } from 'vitest';

import { api } from '@/lib/api';
import { queryClient } from '@/lib/query';
import type {
  GameTranslatorSettings,
  TranslatorConfig
} from '@/types/translator';

import {
  gameTranslatorKey,
  translatorStatusKey,
  useGameTranslator,
  useTranslatorConfig
} from './use-translator-settings';

vi.mock('@/lib/api', () => ({
  api: {
    bootstrap: vi.fn(),
    getTranslatorConfig: vi.fn(),
    getGameTranslator: vi.fn(),
    updateTranslatorConfig: vi.fn(async () => {}),
    updateGameTranslator: vi.fn(async () => {})
  }
}));

afterEach(() => {
  cleanup();
  queryClient.clear();
  vi.restoreAllMocks();
  vi.useRealTimers();
});

function wrapper({ children }: PropsWithChildren) {
  return (
    <QueryClientProvider client={queryClient}>{children}</QueryClientProvider>
  );
}

it('debounces global settings and flushes pending per-game settings on unmount', async () => {
  vi.useFakeTimers();
  const configKey = ['translator-config'];
  const gameKey = gameTranslatorKey('game');
  const initialConfig = { targetLang: 'en' } as TranslatorConfig;
  const nextConfig = { ...initialConfig, targetLang: 'id' };
  const initialSettings = { enabled: false } as GameTranslatorSettings;
  const nextSettings = { ...initialSettings, enabled: true };
  queryClient.setQueryData(configKey, initialConfig);
  queryClient.setQueryData(gameKey, initialSettings);
  const invalidate = vi.spyOn(queryClient, 'invalidateQueries');
  const global = renderHook(useTranslatorConfig, { wrapper });
  const game = renderHook(() => useGameTranslator('game'), { wrapper });

  act(() => {
    global.result.current.commit(initialConfig);
    global.result.current.commit(nextConfig);
  });
  expect(queryClient.getQueryData(configKey)).toEqual(nextConfig);
  expect(api.updateTranslatorConfig).not.toHaveBeenCalled();
  await act(async () => vi.advanceTimersByTimeAsync(400));
  expect(api.updateTranslatorConfig).toHaveBeenCalledExactlyOnceWith(
    nextConfig
  );
  expect(invalidate).toHaveBeenCalledExactlyOnceWith({
    queryKey: translatorStatusKey
  });

  act(() => game.result.current.commit(nextSettings));
  expect(queryClient.getQueryData(gameKey)).toEqual(nextSettings);
  expect(api.updateGameTranslator).not.toHaveBeenCalled();
  game.unmount();
  expect(api.updateGameTranslator).toHaveBeenCalledExactlyOnceWith(
    'game',
    nextSettings
  );
});
