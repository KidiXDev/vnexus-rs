import { withMinimumDuration } from '@/lib/utils';
import { useMutation, useQuery } from '@tanstack/react-query';
import { toast } from 'sonner';
import { useEffect, useState } from 'react';
import { useNavigate, useParams } from 'react-router';
import { useConfirm } from '@/components/ConfirmProvider';
import { Page, ErrorState, LoadingState } from '@/components/Page';
import { api, errorMessage } from '@/lib/api';
import { gameInputFromDetail } from '@/lib/games';
import { queryClient, queryKeys, refreshGameQueries } from '@/lib/query';
import { useModal } from '@/hooks/use-modal';
import type { GameInput, VndbOverview } from '@/types/models';
import { GameForm } from './components/GameForm';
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

export default function GameEditorPage() {
  const { id } = useParams<{ id: string }>();
  const editMode = Boolean(id);
  const navigate = useNavigate();
  const [input, setInput] = useState<GameInput>(emptyGame);
  const searchModal = useModal();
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
    onError: (error) => toast.error(errorMessage(error))
  });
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
      return;
    if (editMode) navigate(`/game/${id}`);
    else setInput({ ...emptyGame, launchArguments: [], customTags: [] });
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
    >
      <GameForm
        value={input}
        preview320={game.data?.cover320 ?? null}
        preview640={game.data?.cover640 ?? null}
        linked={Boolean(input.vndbId)}
        saving={save.isPending}
        fetchingVndb={refresh.isPending || link.isPending}
        editMode={editMode}
        onChange={setInput}
        onVndb={() => searchModal.show()}
        onRefreshVndb={() => (id ? refresh.mutate() : searchModal.show())}
        onSubmit={() => save.mutate()}
        onCancel={() => void discard()}
      />
      <VndbSearchDialog
        {...searchModal.dialogProps}
        onSelect={(item) => link.mutate(item.vndbId)}
      />
    </Page>
  );
}
