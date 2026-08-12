import { useMutation, useQuery } from '@tanstack/react-query';
import { useEffect, useState } from 'react';
import { useNavigate, useParams } from 'react-router';
import { Page, ErrorState, LoadingState } from '@/components/Page';
import { api, errorMessage } from '@/lib/api';
import { queryClient, queryKeys, refreshGameQueries } from '@/lib/query';
import { useUiStore } from '@/stores/ui-store';
import { useModal } from '@/hooks/use-modal';
import type { GameDetail, GameInput, VndbOverview } from '@/types/models';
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
  discordHideCover: false
};

function inputFromGame(game: GameDetail): GameInput {
  return {
    title: game.title,
    alternateTitle: game.alternateTitle,
    developer: game.developer,
    description: game.description,
    releaseDate: game.releaseDate,
    executablePath: game.executablePath,
    launchArguments: game.launchArguments,
    launchInJapanese: game.launchInJapanese,
    customTags: game.customTags,
    coverSource: game.coverSource,
    vndbId: game.vndbId,
    discordDisabled: game.discordDisabled,
    discordHideCover: game.discordHideCover
  };
}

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

// oxlint-disable-next-line max-lines-per-function -- One page owns the shared add/edit transaction.
export default function GameEditorPage() {
  const { id } = useParams<{ id: string }>();
  const editMode = Boolean(id);
  const navigate = useNavigate();
  const notify = useUiStore((state) => state.notify);
  const [input, setInput] = useState<GameInput>(emptyGame);
  const searchModal = useModal();
  const [initializedId, setInitializedId] = useState<string | null>(null);
  const game = useQuery({
    queryKey: queryKeys.game(id ?? ''),
    queryFn: () => api.getGame(id as string),
    enabled: editMode
  });

  useEffect(() => {
    if (game.data && initializedId !== game.data.id) {
      setInput(inputFromGame(game.data));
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
        customTags: input.customTags.map((tag) => tag.trim()).filter(Boolean),
        launchArguments: input.launchArguments
          .map((argument) => argument.trim())
          .filter(Boolean)
      };
      return id ? api.updateGame(id, clean) : api.createGame(clean);
    },
    onSuccess: async (saved) => {
      queryClient.setQueryData(queryKeys.game(saved.id), saved);
      await refreshGameQueries(saved.id);
      notify(
        'success',
        `${saved.title} was ${editMode ? 'updated' : 'added'}.`
      );
      navigate(`/game/${saved.id}`, { replace: true });
    },
    onError: (error) => notify('error', errorMessage(error))
  });
  const refresh = useMutation({
    mutationFn: () => api.refreshGameFromVndb(id as string),
    onSuccess: (updated) => {
      queryClient.setQueryData(queryKeys.game(updated.id), updated);
      void queryClient.invalidateQueries({ queryKey: ['vndb'] });
      setInput(inputFromGame(updated));
      notify('success', 'VNDB metadata refreshed.');
    },
    onError: (error) => notify('error', errorMessage(error))
  });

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
        busy={save.isPending || refresh.isPending}
        editMode={editMode}
        onChange={setInput}
        onVndb={() => searchModal.show()}
        onRefreshVndb={() => (id ? refresh.mutate() : searchModal.show())}
        onSubmit={() => save.mutate()}
        onCancel={() =>
          editMode
            ? navigate(`/game/${id}`)
            : setInput({ ...emptyGame, launchArguments: [], customTags: [] })
        }
      />
      <VndbSearchDialog
        {...searchModal.dialogProps}
        onSelect={(overview) =>
          setInput((current) => inputFromVndb(current, overview))
        }
      />
    </Page>
  );
}
