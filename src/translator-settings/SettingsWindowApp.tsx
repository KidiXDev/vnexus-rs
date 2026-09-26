import { useEffect, useState } from 'react';
import { QueryClientProvider, useQuery } from '@tanstack/react-query';
import { listen } from '@tauri-apps/api/event';
import { Gamepad2, Globe } from 'lucide-react';
import { Page } from '@/components/Page';
import { SegmentedTabs, type SegmentedTab } from '@/components/SegmentedTabs';
import { Toaster } from '@/components/ui/sonner';
import { TooltipProvider } from '@/components/ui/tooltip';
import { api } from '@/lib/api';
import { queryClient, queryKeys } from '@/lib/query';
import TranslatorPage from '@/pages/translator/TranslatorPage';
import { GameTranslatorForm } from '@/pages/translator/components/GameTranslatorForm';
import { useTranslatorSync } from '@/pages/translator/use-translator-settings';

interface SettingsView {
  gameId: string | null;
}

type Scope = 'global' | 'game';

declare global {
  interface Window {
    __VNX_SETTINGS_VIEW__?: SettingsView;
  }
}

function initialView(): SettingsView {
  return window.__VNX_SETTINGS_VIEW__ ?? { gameId: null };
}

function GameSettings({ gameId }: { gameId: string }) {
  const game = useQuery({
    queryKey: queryKeys.game(gameId),
    queryFn: () => api.getGame(gameId)
  });
  return (
    <Page
      title={game.data?.title ?? 'Game translator'}
      subtitle="Per-game overrides. Changes apply immediately, even while the game runs."
    >
      <div className="max-w-3xl pb-8">
        <GameTranslatorForm
          gameId={gameId}
          vndbLinked={Boolean(game.data?.vndbId)}
        />
      </div>
    </Page>
  );
}

function SettingsWindow() {
  const [view, setView] = useState<SettingsView>(initialView);
  const [scope, setScope] = useState<Scope>(view.gameId ? 'game' : 'global');
  useTranslatorSync();

  useEffect(() => {
    const unlisten = listen<SettingsView>(
      'translator-settings-view',
      ({ payload }) => {
        setView((current) => ({ gameId: payload.gameId ?? current.gameId }));
        setScope(payload.gameId ? 'game' : 'global');
      }
    );
    return () => void unlisten.then((fn) => fn());
  }, []);

  const tabs: SegmentedTab<Scope>[] = [
    { value: 'global', label: 'All games', icon: Globe },
    { value: 'game', label: 'This game', icon: Gamepad2 }
  ];

  return (
    <div className="flex h-screen flex-col bg-linear-to-br from-background to-secondary/20 text-foreground">
      {view.gameId && (
        <div className="shrink-0 px-8 pt-6">
          <div className="max-w-sm">
            <SegmentedTabs tabs={tabs} value={scope} onChange={setScope} />
          </div>
        </div>
      )}
      <main className="min-h-0 flex-1 overflow-auto">
        {scope === 'game' && view.gameId ? (
          <GameSettings gameId={view.gameId} />
        ) : (
          <TranslatorPage />
        )}
      </main>
      <Toaster position="top-right" />
    </div>
  );
}

export default function SettingsWindowApp() {
  return (
    <QueryClientProvider client={queryClient}>
      <TooltipProvider>
        <SettingsWindow />
      </TooltipProvider>
    </QueryClientProvider>
  );
}
