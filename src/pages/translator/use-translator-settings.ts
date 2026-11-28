import { useQuery } from '@tanstack/react-query';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { useEffect } from 'react';
import { toast } from 'sonner';
import { useDebouncedCallback } from 'use-debounce';

import {
  api,
  disposeListeners,
  errorMessage,
  onGameTranslator,
  onTranslatorConfig
} from '@/lib/api';
import { queryClient } from '@/lib/query';
import type {
  GameTranslatorSettings,
  TranslatorConfig
} from '@/types/translator';

const translatorConfigKey = ['translator-config'] as const;
export const translatorStatusKey = ['translator-status'];
export const gameTranslatorKey = (gameId: string) =>
  ['game-translator', gameId] as const;

const SAVE_DELAY_MS = 400;

function currentLabel(): string {
  try {
    return getCurrentWindow().label;
  } catch {
    return 'main';
  }
}

export function useTranslatorSync() {
  useEffect(() => {
    const label = currentLabel();
    return disposeListeners(
      onTranslatorConfig(({ source, config }) => {
        if (source !== label)
          queryClient.setQueryData(translatorConfigKey, config);
      }),
      onGameTranslator(({ source, gameId, settings }) => {
        if (source !== label)
          queryClient.setQueryData(gameTranslatorKey(gameId), settings);
      })
    );
  }, []);
}

function useTranslatorSave<T>(
  key: readonly unknown[],
  save: (next: T) => Promise<unknown>
) {
  const persist = useDebouncedCallback((next: T) => {
    void save(next).catch((error) => toast.error(errorMessage(error)));
  }, SAVE_DELAY_MS);

  useEffect(() => () => void persist.flush(), [persist]);

  return (next: T) => {
    queryClient.setQueryData(key, next);
    persist(next);
  };
}

export function useTranslatorConfig() {
  const query = useQuery({
    queryKey: translatorConfigKey,
    queryFn: api.getTranslatorConfig,
    staleTime: Infinity
  });
  const commit = useTranslatorSave(
    translatorConfigKey,
    (next: TranslatorConfig) =>
      api
        .updateTranslatorConfig(next)
        .then(() =>
          queryClient.invalidateQueries({ queryKey: translatorStatusKey })
        )
  );

  return { query, config: query.data, commit };
}

export function useGameTranslator(gameId: string) {
  const key = gameTranslatorKey(gameId);
  const query = useQuery({
    queryKey: key,
    queryFn: () => api.getGameTranslator(gameId),
    staleTime: Infinity
  });
  const commit = useTranslatorSave(key, (next: GameTranslatorSettings) =>
    api.updateGameTranslator(gameId, next)
  );

  const clearHooks = async () => {
    try {
      queryClient.setQueryData(key, await api.clearGameHooks(gameId));
    } catch (error) {
      toast.error(errorMessage(error));
    }
  };

  return { query, settings: query.data, commit, clearHooks };
}
