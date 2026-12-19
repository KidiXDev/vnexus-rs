// @vitest-environment jsdom

import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { cleanup, render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, it, vi } from 'vitest';

import type { GameInput, SteamCandidate } from '@/types/models';

import { SteamImportDialog } from './SteamImportDialog';

const { api, client } = vi.hoisted(() => ({
  api: {
    scanSteamLibrary: vi.fn(),
    createGame: vi.fn()
  },
  client: { current: null as unknown }
}));

vi.mock('@/lib/api', () => ({
  api,
  dialogs: { executable: vi.fn() },
  errorMessage: (error: unknown) =>
    error instanceof Error ? error.message : String(error)
}));

vi.mock('@/lib/query', () => ({
  get queryClient() {
    return client.current;
  },
  refreshGameQueries: vi.fn(() => Promise.resolve())
}));

vi.mock('sonner', () => ({ toast: { success: vi.fn() } }));

function candidate(
  appId: number,
  name: string,
  changes: Partial<SteamCandidate> = {}
): SteamCandidate {
  return {
    appId,
    name,
    installDir: `E:\\SteamLibrary\\steamapps\\common\\${name}`,
    executablePath: `E:\\SteamLibrary\\steamapps\\common\\${name}\\game.exe`,
    executableUncertain: false,
    sizeOnDisk: null,
    vns: [{ vndbId: `v${appId}`, title: name }],
    existing: null,
    ...changes
  };
}

function renderDialog() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } }
  });
  client.current = queryClient;
  const onOpenChange = vi.fn();
  render(
    <QueryClientProvider client={queryClient}>
      <SteamImportDialog open onOpenChange={onOpenChange} />
    </QueryClientProvider>
  );
  return onOpenChange;
}

const addButton = () =>
  screen.getByRole('button', { name: /^Add/u }) as HTMLButtonElement;

afterEach(() => {
  cleanup();
  vi.clearAllMocks();
});

describe('SteamImportDialog', () => {
  it('locks rows already in the library or without an executable', async () => {
    api.scanSteamLibrary.mockResolvedValue([
      candidate(1, 'Owned', { existing: { id: 'g1', title: 'Owned' } }),
      candidate(2, 'No Exe', { executablePath: null }),
      candidate(3, 'Dracu-Riot')
    ]);
    renderDialog();
    const owned = await screen.findByRole('checkbox', { name: 'Owned' });
    expect(screen.getByText('In Library')).toBeTruthy();
    expect(owned.getAttribute('aria-disabled')).toBe('true');
    expect(
      screen
        .getByRole('checkbox', { name: 'No Exe' })
        .getAttribute('aria-disabled')
    ).toBe('true');
    expect(addButton().disabled).toBe(true);

    await userEvent.click(owned);
    expect(addButton().disabled).toBe(true);
    await userEvent.click(screen.getByRole('checkbox', { name: 'Dracu-Riot' }));
    expect(addButton().disabled).toBe(false);
  });

  it('keeps adding after one game fails and shows its error', async () => {
    api.scanSteamLibrary.mockResolvedValue([
      candidate(1, 'First'),
      candidate(2, 'Second'),
      candidate(3, 'Third')
    ]);
    api.createGame.mockImplementation((input: GameInput) =>
      input.steamAppId === 2
        ? Promise.reject(new Error('VNDB is unavailable'))
        : Promise.resolve({ id: `g${input.steamAppId}`, title: input.title })
    );
    const onOpenChange = renderDialog();
    for (const name of ['First', 'Second', 'Third'])
      await userEvent.click(await screen.findByRole('checkbox', { name }));
    await userEvent.click(addButton());

    await waitFor(() => expect(api.createGame).toHaveBeenCalledTimes(3));
    expect(await screen.findByText('VNDB is unavailable')).toBeTruthy();
    expect(
      api.createGame.mock.calls.map(([input]) => input.steamAppId)
    ).toEqual([1, 2, 3]);
    expect(api.createGame.mock.calls[0][0]).toMatchObject({
      vndbId: 'v1',
      executablePath: 'E:\\SteamLibrary\\steamapps\\common\\First\\game.exe'
    });
    expect(onOpenChange).not.toHaveBeenCalledWith(false);
  });
});
