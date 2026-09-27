import { useState } from 'react';
import { QueryClientProvider, useQuery } from '@tanstack/react-query';
import { Gamepad2, Globe } from 'lucide-react';
import { Page } from '@/components/Page';
import { SegmentedTabs, type SegmentedTab } from '@/components/SegmentedTabs';
import {
  ToolWindow,
  readWindowView,
  useWindowViewEvents
} from '@/components/ToolWindow';
import { api } from '@/lib/api';
import { queryClient, queryKeys } from '@/lib/query';
import TranslatorPage from '@/pages/translator/TranslatorPage';
import { GameTranslatorForm } from '@/pages/translator/components/GameTranslatorForm';
import { useTranslatorSync } from '@/pages/translator/use-translator-settings';

interface SettingsView {
  gameId: string | null;
}

type Scope = 'global' | 'game';

const SCOPE_TABS: SegmentedTab<Scope>[] = [
  { value: 'global', label: 'All Games', icon: Globe },
  { value: 'game', label: 'This Game', icon: Gamepad2 }
];

function GameSettings({ gameId }: { gameId: string }) {
  const game = useQuery({
    queryKey: queryKeys.game(gameId),
    queryFn: () => api.getGame(gameId)
  });
  return (
    <Page
      title={game.data?.title ?? 'Game Translator'}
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
  const initial = readWindowView<SettingsView>({ gameId: null });
  const [gameId, setGameId] = useState(initial.gameId);
  const [scope, setScope] = useState<Scope>(initial.gameId ? 'game' : 'global');
  useTranslatorSync();
  useWindowViewEvents<SettingsView>((view) => {
    if (view.gameId) setGameId(view.gameId);
    setScope(view.gameId ? 'game' : 'global');
  });

  return (
    <ToolWindow
      title="Translator Settings"
      header={
        gameId && (
          <div className="max-w-sm">
            <SegmentedTabs
              tabs={SCOPE_TABS}
              value={scope}
              onChange={setScope}
            />
          </div>
        )
      }
    >
      {scope === 'game' && gameId ? (
        <GameSettings gameId={gameId} />
      ) : (
        <TranslatorPage />
      )}
    </ToolWindow>
  );
}

export default function SettingsWindowApp() {
  return (
    <QueryClientProvider client={queryClient}>
      <SettingsWindow />
    </QueryClientProvider>
  );
}
