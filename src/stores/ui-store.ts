import { create } from 'zustand';
import type { LibraryViewConfig, RunningGame, ViewMode } from '@/types/models';

interface Notice {
  id: number;
  kind: 'success' | 'error' | 'info';
  message: string;
}

interface UiState {
  view: LibraryViewConfig;
  search: string;
  scroll: Record<ViewMode, number>;
  running: Record<string, RunningGame>;
  notices: Notice[];
  setView: (view: Partial<LibraryViewConfig>) => void;
  setSearch: (search: string) => void;
  setScroll: (mode: ViewMode, position: number) => void;
  setRunningGames: (games: RunningGame[]) => void;
  removeRunningGame: (gameId: string) => void;
  notify: (kind: Notice['kind'], message: string) => void;
  dismissNotice: (id: number) => void;
}

const defaultView: LibraryViewConfig = {
  mode: 'grid',
  gridSize: 150,
  sort: 'lastPlayed',
  direction: 'desc',
  filter: 'all'
};

let noticeId = 0;

export const useUiStore = create<UiState>((set) => ({
  view: defaultView,
  search: '',
  scroll: { grid: 0, list: 0 },
  running: {},
  notices: [],
  setView: (value) => set((state) => ({ view: { ...state.view, ...value } })),
  setSearch: (search) => set({ search }),
  setScroll: (mode, position) =>
    set((state) => ({ scroll: { ...state.scroll, [mode]: position } })),
  setRunningGames: (games) =>
    set({
      running: Object.fromEntries(games.map((game) => [game.gameId, game]))
    }),
  removeRunningGame: (gameId) =>
    set((state) => {
      const running = { ...state.running };
      delete running[gameId];
      return { running };
    }),
  notify: (kind, message) => {
    const id = ++noticeId;
    set((state) => ({
      notices: [...state.notices, { id, kind, message }].slice(-4)
    }));
    window.setTimeout(
      () =>
        set((state) => ({
          notices: state.notices.filter((item) => item.id !== id)
        })),
      4500
    );
  },
  dismissNotice: (id) =>
    set((state) => ({
      notices: state.notices.filter((item) => item.id !== id)
    }))
}));
