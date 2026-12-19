import { useMutation, useQuery } from '@tanstack/react-query';
import { Download, PencilLine, WandSparkles } from 'lucide-react';
import { useEffect, useState } from 'react';
import { useNavigate, useParams } from 'react-router';
import { toast } from 'sonner';

import { useConfirm } from '@/components/ConfirmProvider';
import { Page, ErrorState, LoadingState } from '@/components/Page';
import { Button } from '@/components/ui/button';
import { Tabs, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { useModal } from '@/hooks/use-modal';
import { api, BackendError, errorMessage } from '@/lib/api';
import { gameInputFromDetail } from '@/lib/games';
import { queryClient, queryKeys, refreshGameQueries } from '@/lib/query';
import { withMinimumDuration } from '@/lib/utils';
import type { GameInput, VndbOverview } from '@/types/models';

import { GameForm } from './components/GameForm';
import { GameWizard } from './components/GameWizard';
import { SteamImportDialog } from './components/SteamImportDialog';
import { VndbSearchDialog } from './components/VndbSearchDialog';

const emptyGame: GameInput = {
  title: '',
  alternateTitle: null,
  developer: '',
  description: '',
  releaseDate: null,
  executablePath: null,
  launchArguments: [],
  launchInJapanese: false,
  customTags: [],
  coverSource: null,
  vndbId: null,
  discordDisabled: false,
  discordHideCover: false,
  walkthroughUrl: null
};

function inputFromVndb(current: GameInput, overview: VndbOverview): GameInput {
  return {
    ...current,
    title: overview.title,
    alternateTitle: overview.alternateTitle,
    developer: overview.developers.join(', '),
    description: overview.description,
    releaseDate: overview.released,
    coverSource: overview.image?.url ?? current.coverSource,
    vndbId: overview.vndbId
  };
}

type AddMode = 'wizard' | 'manual';

function ModeSwitch({
  mode,
  onChange
}: {
  mode: AddMode;
  onChange: (mode: AddMode) => void;
}) {
  return (
    <Tabs value={mode} onValueChange={(next) => onChange(next as AddMode)}>
      <TabsList className="h-10 p-1">
        <TabsTrigger value="wizard" className="px-3">
          <WandSparkles />
          Wizard
        </TabsTrigger>
        <TabsTrigger value="manual" className="px-3">
          <PencilLine />
          Manual
        </TabsTrigger>
      </TabsList>
    </Tabs>
  );
}

export default function GameEditorPage() {
  const { id } = useParams<{ id: string }>();
  const editMode = Boolean(id);
  const navigate = useNavigate();
  const [input, setInput] = useState<GameInput>(emptyGame);
  const [mode, setMode] = useState<AddMode>('wizard');
  const searchModal = useModal<string>();
  const steamModal = useModal();
  const confirm = useConfirm();
  const [initializedId, setInitializedId] = useState<string | null>(null);
  const game = useQuery({
    queryKey: queryKeys.game(id ?? ''),
    queryFn: () => api.getGame(id as string),
    enabled: editMode
  });

  useEffect(() => {
    if (game.data && initializedId !== game.data.id) {
      setInput(gameInputFromDetail(game.data));
      setInitializedId(game.data.id);
    }
  }, [game.data, initializedId]);

  const save = useMutation({
    mutationFn: () => {
      const clean: GameInput = {
        ...input,
        title: input.title.trim(),
        alternateTitle: input.alternateTitle?.trim() || null,
        developer: input.developer.trim(),
        description: input.description.trim(),
        executablePath: input.executablePath?.trim() || null,
        coverSource: input.coverSource?.trim() || null,
        walkthroughUrl: input.walkthroughUrl?.trim() || null,
        customTags: input.customTags.map((tag) => tag.trim()).filter(Boolean),
        launchArguments: input.launchArguments
          .map((argument) => argument.trim())
          .filter(Boolean)
      };
      return withMinimumDuration(
        id ? api.updateGame(id, clean) : api.createGame(clean)
      );
    },
    onSuccess: async (saved) => {
      queryClient.setQueryData(queryKeys.game(saved.id), saved);
      await refreshGameQueries(saved.id);
      toast.success(`${saved.title} was ${editMode ? 'updated' : 'added'}.`);
      navigate(`/game/${saved.id}`, { replace: true });
    },
    onError: (error) => void reportSaveError(error)
  });
  async function reportSaveError(error: unknown) {
    const existing =
      error instanceof BackendError &&
      error.code === 'duplicate_game' &&
      input.vndbId
        ? await api.findGameByVndbId(input.vndbId).catch(() => null)
        : null;
    if (!existing) {
      toast.error(errorMessage(error));
      return;
    }
    if (
      await confirm({
        title: 'Game Already Exists',
        description: `“${existing.title}” is already in your library. Each VNDB entry can only be added once.`,
        confirmLabel: 'View Game',
        destructive: false
      })
    )
      navigate(`/game/${existing.id}`);
  }
  const refresh = useMutation({
    mutationFn: () =>
      withMinimumDuration(api.refreshGameFromVndb(id as string)),
    onSuccess: (updated) => {
      queryClient.setQueryData(queryKeys.game(updated.id), updated);
      void queryClient.invalidateQueries({ queryKey: ['vndb'] });
      setInput(gameInputFromDetail(updated));
      toast.success('VNDB metadata refreshed.');
    },
    onError: (error) => toast.error(errorMessage(error))
  });
  const link = useMutation({
    mutationFn: (vndbId: string) =>
      withMinimumDuration(api.getVndbOverview(vndbId)),
    onSuccess: (overview) =>
      setInput((current) => inputFromVndb(current, overview)),
    onError: (error) => toast.error(errorMessage(error))
  });

  const baseline =
    editMode && game.data ? gameInputFromDetail(game.data) : emptyGame;
  const dirty = JSON.stringify(input) !== JSON.stringify(baseline);

  const discard = async () => {
    if (
      dirty &&
      !(await confirm({
        title: editMode ? 'Discard Changes' : 'Reset Form',
        description: editMode
          ? 'Discard your unsaved changes to this game?'
          : 'Clear everything entered for this new game?',
        confirmLabel: editMode ? 'Discard' : 'Reset'
      }))
    )
      return false;
    if (editMode) navigate(`/game/${id}`);
    else setInput({ ...emptyGame, launchArguments: [], customTags: [] });
    return true;
  };

  if (editMode && game.isPending) return <LoadingState label="Loading game…" />;
  if (editMode && game.isError)
    return (
      <ErrorState
        message={errorMessage(game.error)}
        retry={() => void game.refetch()}
      />
    );

  return (
    <Page
      title={editMode ? 'Edit Game' : 'Add New Game'}
      subtitle={
        editMode
          ? 'Update local details and VNDB metadata'
          : 'Add a new visual novel to your library'
      }
      actions={
        !editMode && (
          <>
            <Button variant="outline" onClick={() => steamModal.show()}>
              <Download />
              Import from Steam
            </Button>
            <ModeSwitch mode={mode} onChange={setMode} />
          </>
        )
      }
    >
      {!editMode && mode === 'wizard' ? (
        <GameWizard
          value={input}
          linkingId={link.isPending ? link.variables : null}
          saving={save.isPending}
          onChange={setInput}
          onLink={(vndbId) =>
            link.mutateAsync(vndbId).then(
              () => true,
              () => false
            )
          }
          onSubmit={() => save.mutate()}
          onReset={discard}
          onManual={() => setMode('manual')}
        />
      ) : (
        <GameForm
          value={input}
          savedCover={
            game.data
              ? {
                  source: game.data.coverSource,
                  cover320: game.data.cover320,
                  cover640: game.data.cover640
                }
              : null
          }
          dirty={dirty}
          saving={save.isPending}
          fetchingVndb={refresh.isPending || link.isPending}
          editMode={editMode}
          onChange={setInput}
          onVndb={(query) => searchModal.show(query)}
          onRefreshVndb={() => refresh.mutate()}
          onSubmit={() => save.mutate()}
          onCancel={() => void discard()}
        />
      )}
      {!editMode && (
        <SteamImportDialog
          open={steamModal.dialogProps.open}
          onOpenChange={steamModal.dialogProps.onOpenChange}
        />
      )}
      <VndbSearchDialog
        {...searchModal.dialogProps}
        initialQuery={searchModal.data}
        onSelect={(item) => link.mutate(item.vndbId)}
      />
    </Page>
  );
}
