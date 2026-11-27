// @vitest-environment jsdom

import { act, cleanup, render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, it } from 'vitest';

import { ConfirmProvider, useConfirm } from './ConfirmProvider';

function Trigger({ onResult }: { onResult: (confirmed: boolean) => void }) {
  const confirm = useConfirm();
  return (
    <button
      type="button"
      onClick={() =>
        void confirm({ title: 'Delete Rule', description: 'Delete it?' }).then(
          onResult
        )
      }
    >
      Open
    </button>
  );
}

async function openConfirm() {
  const results: boolean[] = [];
  render(
    <ConfirmProvider>
      <Trigger onResult={(confirmed) => results.push(confirmed)} />
    </ConfirmProvider>
  );
  await userEvent.click(screen.getByRole('button', { name: 'Open' }));
  expect(await screen.findByText('Delete Rule')).toBeTruthy();
  return results;
}

describe('ConfirmProvider', () => {
  afterEach(cleanup);

  it('resolves true when the action is confirmed', async () => {
    const results = await openConfirm();
    await userEvent.click(screen.getByRole('button', { name: 'Delete' }));
    await act(async () => {});
    expect(results).toEqual([true]);
  });

  it('resolves false when cancelled', async () => {
    const results = await openConfirm();
    await userEvent.click(screen.getByRole('button', { name: 'Cancel' }));
    await act(async () => {});
    expect(results).toEqual([false]);
  });
});
