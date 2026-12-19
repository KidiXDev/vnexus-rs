// @vitest-environment jsdom

import {
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor
} from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, expect, it, vi } from 'vitest';

import type { GameListItem } from '@/types/models';

import { GameContextMenu } from './GameActions';
import { GameCard } from './GameCard';

afterEach(cleanup);

it.each([
  ['right-click', 2, false],
  ['keyboard', 0, true]
] as const)(
  'handles grid card focus after dismissing a %s menu',
  async (_, button, restoresFocus) => {
    const game: GameListItem = {
      id: 'game',
      title: 'Game',
      vndbId: null,
      alternateTitle: null,
      developer: '',
      tags: [],
      cover320: null,
      cover640: null,
      playtimeSeconds: 0,
      lastPlayedAt: null,
      favorite: false,
      hidden: false,
      executableConfigured: true,
      steam: false,
      running: false
    };
    const handlers = {
      open: vi.fn(),
      edit: vi.fn(),
      openFolder: vi.fn(),
      favorite: vi.fn(),
      toggleHidden: vi.fn(),
      remove: vi.fn()
    };
    const user = userEvent.setup();
    render(
      <GameContextMenu games={[game]} handlers={handlers}>
        <GameCard
          game={game}
          handlers={handlers}
          eager
          displayWidth={150}
          intro={null}
        />
      </GameContextMenu>
    );

    const card = screen.getByRole('button', { name: 'Open Game' });
    card.focus();
    fireEvent.contextMenu(card, { button });
    const menu = await screen.findByRole('menu');
    expect(screen.getByRole('menuitem', { name: 'Hide Game' })).toBeTruthy();
    await waitFor(() =>
      expect(menu.contains(document.activeElement)).toBe(true)
    );
    await user.keyboard('{Escape}');
    await waitFor(() => expect(screen.queryByRole('menu')).toBeNull());
    expect(document.activeElement === card).toBe(restoresFocus);
  }
);
