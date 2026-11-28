// @vitest-environment jsdom

import { cleanup, render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, expect, it, vi } from 'vitest';

import { LibraryToolbar } from './LibraryToolbar';

afterEach(cleanup);

it('clears search and filters without changing the grid size', async () => {
  const onSearch = vi.fn();
  const onView = vi.fn();
  const user = userEvent.setup();
  render(
    <LibraryToolbar
      view={{
        mode: 'grid',
        gridSize: 220,
        filter: 'favorite',
        sort: 'title',
        direction: 'asc'
      }}
      search="visual novel"
      count={1}
      total={5}
      onSearch={onSearch}
      onView={onView}
    />
  );

  await user.click(screen.getByRole('button', { name: 'Clear all' }));

  expect(onSearch).toHaveBeenCalledExactlyOnceWith('');
  expect(onView).toHaveBeenCalledExactlyOnceWith({
    filter: 'all',
    sort: 'lastPlayed',
    direction: 'desc'
  });
});
