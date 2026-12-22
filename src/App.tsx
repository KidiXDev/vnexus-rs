import { QueryClientProvider, useQuery } from '@tanstack/react-query';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { Loader2 } from 'lucide-react';
import { lazy, Suspense, useEffect } from 'react';
import { HashRouter, Navigate, Route, Routes } from 'react-router';
import { toast } from 'sonner';

import { AppShell } from '@/components/AppShell';
import { ConfirmProvider } from '@/components/ConfirmProvider';
import { ErrorState } from '@/components/Page';
import { TooltipProvider } from '@/components/ui/tooltip';
import { useRemotePlayNotifications } from '@/hooks/use-remote-play-notifications';
import { useScreenshotNotifications } from '@/hooks/use-screenshot-notifications';
import { useTauriEvent } from '@/hooks/use-tauri-event';
import { api, errorMessage, onCoversChanged, onGameSession } from '@/lib/api';
import { appIcon } from '@/lib/app-icon';
import {
  applyGameSessionEvent,
  bootstrapQueryOptions,
  queryClient,
  reconcileRunningGames,
  refreshCovers
} from '@/lib/query';
import {
  loadGameDetailPage,
  loadGameEditorPage,
  loadSettingsPage,
  loadStatisticsPage,
  loadTranslatorPage
} from '@/lib/routes';
import { notifyUpdate } from '@/lib/updates';
import LibraryPage from '@/pages/library/LibraryPage';
import { useTranslatorSync } from '@/pages/translator/use-translator-settings';
import { useUiStore } from '@/stores/ui-store';

const GameDetailPage = lazy(loadGameDetailPage);
const GameEditorPage = lazy(loadGameEditorPage);
const SettingsPage = lazy(loadSettingsPage);
const StatisticsPage = lazy(loadStatisticsPage);
const TranslatorPage = lazy(loadTranslatorPage);
const OverlayApp = lazy(() => import('@/overlay/OverlayApp'));
const loadPanels = () => import('@/translator-panel/PanelApp');
const ThreadsWindow = lazy(() =>
  loadPanels().then((module) => ({ default: module.ThreadsWindow }))
);
const ProcessWindow = lazy(() =>
  loadPanels().then((module) => ({ default: module.ProcessWindow }))
);
const HistoryWindow = lazy(() =>
  loadPanels().then((module) => ({ default: module.HistoryWindow }))
);
const SettingsWindowApp = lazy(
  () => import('@/translator-settings/SettingsWindowApp')
);

function windowLabel(): string {
  try {
    return getCurrentWindow().label;
  } catch {
    return 'main';
  }
}

function StartupLoading() {
  return (
    <output
      aria-label="Starting VNexus"
      className="grid h-full place-items-center bg-background"
    >
      <img src={appIcon} width={64} height={64} alt="" />
    </output>
  );
}

function WindowLoading() {
  return (
    <output className="flex h-full items-center justify-center bg-background">
      <Loader2 className="size-6 animate-spin text-primary motion-reduce:animate-none" />
    </output>
  );
}

function RoutedApp() {
  const bootstrap = useQuery(bootstrapQueryOptions);
  useRemotePlayNotifications();
  useScreenshotNotifications();
  useTauriEvent(onCoversChanged, refreshCovers);
  const setView = useUiStore((state) => state.setView);
  const setRunningGames = useUiStore((state) => state.setRunningGames);
  const runningCount = useUiStore((state) => Object.keys(state.running).length);
  useTranslatorSync();

  useEffect(() => {
    if (bootstrap.data?.config) setView(bootstrap.data.config.libraryView);
  }, [bootstrap.data?.config, setView]);
  useEffect(() => {
    if (bootstrap.data?.runningGames)
      setRunningGames(bootstrap.data.runningGames);
  }, [bootstrap.data?.runningGames, setRunningGames]);
  useEffect(() => {
    if (bootstrap.data?.configWarning) toast.info(bootstrap.data.configWarning);
  }, [bootstrap.data?.configWarning]);
  const checkUpdates = bootstrap.data?.config.checkUpdates;
  useEffect(() => {
    if (!checkUpdates) return;
    let disposed = false;
    void api
      .checkForUpdate()
      .then((update) => {
        if (!disposed && update) notifyUpdate(update);
      })
      .catch(() => {});
    return () => {
      disposed = true;
    };
  }, [checkUpdates]);

  useEffect(() => {
    let disposed = false;
    let unsubscribe: (() => void) | undefined;
    void onGameSession((event) => {
      void applyGameSessionEvent(event);
    }).then((value) => {
      if (disposed) value();
      else unsubscribe = value;
    });
    return () => {
      disposed = true;
      unsubscribe?.();
    };
  }, []);

  useEffect(() => {
    if (runningCount === 0) return;
    const reconcile = () => {
      void api
        .listRunningGames()
        .then(reconcileRunningGames)
        .catch(() => {});
    };
    const interval = window.setInterval(reconcile, 2_000);
    reconcile();
    return () => window.clearInterval(interval);
  }, [runningCount]);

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
    <ConfirmProvider>
      <HashRouter>
        <Routes>
          <Route element={<AppShell />}>
            <Route index element={<LibraryPage />} />
            <Route path="add" element={<GameEditorPage key="add" />} />
            <Route path="game/:id" element={<GameDetailPage />} />
            <Route path="game/:id/edit" element={<GameEditorPage />} />
            <Route path="stats" element={<StatisticsPage />} />
            <Route path="settings" element={<SettingsPage />} />
            <Route path="translator" element={<TranslatorPage />} />
            <Route path="*" element={<Navigate to="/" replace />} />
          </Route>
        </Routes>
      </HashRouter>
    </ConfirmProvider>
  );
}

export default function App() {
  const label = windowLabel();
  if (label === 'overlay') {
    return (
      <Suspense fallback={null}>
        <OverlayApp />
      </Suspense>
    );
  }
  if (label === 'translator-settings') {
    return (
      <Suspense fallback={<WindowLoading />}>
        <SettingsWindowApp />
      </Suspense>
    );
  }
  const PanelWindow =
    label === 'translator-threads'
      ? ThreadsWindow
      : label === 'translator-process'
        ? ProcessWindow
        : label === 'translator-history'
          ? HistoryWindow
          : null;
  if (PanelWindow) {
    return (
      <Suspense fallback={<WindowLoading />}>
        <PanelWindow />
      </Suspense>
    );
  }
  return (
    <QueryClientProvider client={queryClient}>
      <TooltipProvider>
        <RoutedApp />
      </TooltipProvider>
    </QueryClientProvider>
  );
}
