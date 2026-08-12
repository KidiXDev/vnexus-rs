import { useQuery } from '@tanstack/react-query';
import { useCallback, useEffect, useState } from 'react';
import { useDebounce, useDebouncedCallback } from 'use-debounce';
import { Page } from '@/components/Page';
import { api, errorMessage } from '@/lib/api';
import { bootstrapQueryOptions, queryClient, queryKeys } from '@/lib/query';
import { useUiStore } from '@/stores/ui-store';
import type { BootstrapData, LibraryViewConfig } from '@/types/models';
import { LibraryBrowser } from './components/LibraryBrowser';
import { LibraryToolbar } from './components/LibraryToolbar';

// oxlint-disable-next-line max-lines-per-function -- Keyboard shortcuts persist through the page view model.
export default function LibraryPage() {
  const bootstrap = useQuery(bootstrapQueryOptions);
  const view = useUiStore((state) => state.view);
  const search = useUiStore((state) => state.search);
  const setView = useUiStore((state) => state.setView);
  const setSearch = useUiStore((state) => state.setSearch);
  const notify = useUiStore((state) => state.notify);
  const [debouncedSearch] = useDebounce(search.trim(), 250);
  const [count, setCount] = useState<number | null>(null);
  const persistView = useDebouncedCallback(
    async (nextView: LibraryViewConfig) => {
      const cachedBootstrap = queryClient.getQueryData<BootstrapData>(
        queryKeys.bootstrap
      );
      if (!cachedBootstrap) return;
      try {
        const config = await api.updateConfig({
          ...cachedBootstrap.config,
          libraryView: nextView
        });
        queryClient.setQueryData<BootstrapData>(queryKeys.bootstrap, {
          ...cachedBootstrap,
          config
        });
      } catch (error) {
        notify('error', errorMessage(error));
      }
    },
    350
  );
  const updateView = useCallback(
    (value: Partial<LibraryViewConfig>) => {
      const next = { ...useUiStore.getState().view, ...value };
      setView(value);
      void persistView(next);
    },
    [persistView, setView]
  );
  const clearSearch = useCallback(() => setSearch(''), [setSearch]);
  const clearFilter = useCallback(
    () => updateView({ filter: 'all' }),
    [updateView]
  );

  useEffect(
    () => () => {
      void persistView.flush();
    },
    [persistView]
  );

  useEffect(() => {
    const shortcut = (event: KeyboardEvent) => {
      const target = event.target as HTMLElement;
      if (target.matches("input, textarea, select, [contenteditable='true']"))
        return;
      if (event.key === 'Escape') {
        if (search) setSearch('');
        else if (view.filter !== 'all') updateView({ filter: 'all' });
        return;
      }
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'g') {
        event.preventDefault();
        updateView({ mode: 'grid' });
        return;
      }
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'l') {
        event.preventDefault();
        updateView({ mode: 'list' });
        return;
      }
      if (view.mode !== 'grid') return;
      if (event.key === '+' || event.key === '=') {
        event.preventDefault();
        updateView({ gridSize: Math.min(300, view.gridSize + 10) });
      } else if (event.key === '-') {
        event.preventDefault();
        updateView({ gridSize: Math.max(100, view.gridSize - 10) });
      } else if (event.key === '0') {
        event.preventDefault();
        updateView({ gridSize: 150 });
      }
    };
    window.addEventListener('keydown', shortcut);
    return () => window.removeEventListener('keydown', shortcut);
  }, [search, setSearch, updateView, view.filter, view.gridSize, view.mode]);

  return (
    <Page
      title="Your Visual Novel Library"
      subtitle="Discover, organize, and play your favorite visual novels"
    >
      <div className="flex h-full flex-col space-y-4">
        <LibraryToolbar
          view={view}
          search={search}
          count={count}
          total={bootstrap.data?.stats.gameCount ?? null}
          onSearch={setSearch}
          onView={updateView}
        />
        <LibraryBrowser
          view={view}
          search={debouncedSearch}
          onCount={setCount}
          onClearSearch={clearSearch}
          onClearFilter={clearFilter}
        />
      </div>
    </Page>
  );
}
