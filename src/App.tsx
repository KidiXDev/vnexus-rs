import { QueryClientProvider, useQuery } from '@tanstack/react-query';
import { MotionConfig } from 'framer-motion';
import { Loader2 } from 'lucide-react';
import { useEffect, useState } from 'react';
import { HashRouter, Navigate, Route, Routes } from 'react-router';
import { AppShell } from '@/components/AppShell';
import { MigrationDialog } from '@/components/MigrationDialog';
import { ErrorState } from '@/components/Page';
import { api, errorMessage, onGameSession } from '@/lib/api';
import { queryClient, queryKeys, refreshGameQueries } from '@/lib/query';
import { useUiStore } from '@/stores/ui-store';
import GameDetailPage from '@/pages/detail/GameDetailPage';
import GameEditorPage from '@/pages/editor/GameEditorPage';
import LibraryPage from '@/pages/library/LibraryPage';
import SettingsPage from '@/pages/settings/SettingsPage';
import { TooltipProvider } from '@/components/ui/tooltip';

function StartupLoading() {
  return (
    <output className="flex h-full flex-col items-center justify-center gap-4 bg-background text-sm text-muted-foreground">
      <Loader2 className="size-7 animate-spin text-primary motion-reduce:animate-none" />
      <span>Starting VNexus…</span>
    </output>
  );
}

function RoutedApp() {
  const bootstrap = useQuery({
    queryKey: queryKeys.bootstrap,
    queryFn: api.bootstrap,
    staleTime: Infinity
  });
  const setView = useUiStore((state) => state.setView);
  const setRunningGames = useUiStore((state) => state.setRunningGames);
  const removeRunningGame = useUiStore((state) => state.removeRunningGame);
  const notify = useUiStore((state) => state.notify);
  const [migrationDismissed, setMigrationDismissed] = useState(false);

  useEffect(() => {
    if (!bootstrap.data) return;
    setView(bootstrap.data.config.libraryView);
    setRunningGames(bootstrap.data.runningGames);
    if (bootstrap.data.configWarning)
      notify('info', bootstrap.data.configWarning);
  }, [bootstrap.data, notify, setRunningGames, setView]);

  useEffect(() => {
    let disposed = false;
    let unsubscribe: (() => void) | undefined;
    void onGameSession((event) => {
      if (event.type === 'started') {
        const current = Object.values(useUiStore.getState().running).filter(
          (game) => game.gameId !== event.running.gameId
        );
        setRunningGames([...current, event.running]);
      } else if (event.type === 'stopped') {
        removeRunningGame(event.gameId);
      } else if (event.type === 'error') {
        notify('error', event.message);
      }
      if (event.type !== 'error')
        void refreshGameQueries(
          event.type === 'started' ? event.running.gameId : event.gameId
        );
    }).then((value) => {
      if (disposed) value();
      else unsubscribe = value;
    });
    return () => {
      disposed = true;
      unsubscribe?.();
    };
  }, [notify, removeRunningGame, setRunningGames]);

  if (bootstrap.isPending) return <StartupLoading />;
  if (bootstrap.isError)
    return (
      <div className="h-screen bg-background">
        <ErrorState
          message={errorMessage(bootstrap.error)}
          retry={() => void bootstrap.refetch()}
        />
      </div>
    );

  return (
    <HashRouter>
      <Routes>
        <Route element={<AppShell />}>
          <Route index element={<LibraryPage />} />
          <Route path="add" element={<GameEditorPage />} />
          <Route path="game/:id" element={<GameDetailPage />} />
          <Route path="game/:id/edit" element={<GameEditorPage />} />
          <Route path="settings" element={<SettingsPage />} />
          <Route path="*" element={<Navigate to="/" replace />} />
        </Route>
      </Routes>
      {!migrationDismissed && (
        <MigrationDialog
          preview={bootstrap.data.legacyMigration}
          onDone={() => setMigrationDismissed(true)}
        />
      )}
    </HashRouter>
  );
}

export default function App() {
  return (
    <QueryClientProvider client={queryClient}>
      <MotionConfig reducedMotion="user">
        <TooltipProvider>
          <RoutedApp />
        </TooltipProvider>
      </MotionConfig>
    </QueryClientProvider>
  );
}
