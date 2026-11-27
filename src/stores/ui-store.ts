import { create } from 'zustand';

import type { LibraryViewConfig, RunningGame, ViewMode } from '@/types/models';

interface UiState {
  view: LibraryViewConfig;
  search: string;
  scroll: Record<ViewMode, number>;
  scrollReset: number;
  running: Record<string, RunningGame>;
  setView: (view: Partial<LibraryViewConfig>) => void;
  setSearch: (search: string) => void;
  setRunningGames: (games: RunningGame[]) => void;
}

const defaultView: LibraryViewConfig = {
  mode: 'grid',
  gridSize: 150,
  sort: 'lastPlayed',
  direction: 'desc',
  filter: 'all'
};

export const useUiStore = create<UiState>((set) => ({
  view: defaultView,
  search: '',
  scroll: { grid: 0, list: 0 },
  scrollReset: 0,
  running: {},
  setView: (value) => set((state) => ({ view: { ...state.view, ...value } })),
  setSearch: (search) => set({ search }),
  setRunningGames: (games) =>
    set({
      running: Object.fromEntries(games.map((game) => [game.gameId, game]))
    })
}));
