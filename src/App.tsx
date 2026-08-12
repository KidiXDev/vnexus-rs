import { QueryClientProvider, useQuery } from '@tanstack/react-query';
import { MotionConfig } from 'framer-motion';
import { lazy, Suspense, useEffect, useState } from 'react';
import { HashRouter, Navigate, Route, Routes } from 'react-router';
import { AppShell } from '@/components/AppShell';
import { MigrationDialog } from '@/components/MigrationDialog';
import { ErrorState } from '@/components/Page';
import { api, errorMessage, onGameSession } from '@/lib/api';
import { queryClient, queryKeys, refreshGameQueries } from '@/lib/query';
import { useUiStore } from '@/stores/ui-store';
import LibraryPage from '@/pages/library/LibraryPage';
import { TooltipProvider } from '@/components/ui/tooltip';

const GameEditorPage = lazy(() => import('@/pages/editor/GameEditorPage'));
const GameDetailPage = lazy(() => import('@/pages/detail/GameDetailPage'));
const SettingsPage = lazy(() => import('@/pages/settings/SettingsPage'));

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

  if (bootstrap.isPending) return <div className="h-screen bg-background" />;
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
          <Route
            path="add"
            element={
              <Suspense fallback={null}>
                <GameEditorPage />
              </Suspense>
            }
          />
          <Route
            path="game/:id"
            element={
              <Suspense fallback={null}>
                <GameDetailPage />
              </Suspense>
            }
          />
          <Route
            path="game/:id/edit"
            element={
              <Suspense fallback={null}>
                <GameEditorPage />
              </Suspense>
            }
          />
          <Route
            path="settings"
            element={
              <Suspense fallback={null}>
                <SettingsPage />
              </Suspense>
            }
          />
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
