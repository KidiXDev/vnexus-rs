// @vitest-environment jsdom
import '@testing-library/jest-dom/vitest';
import { QueryClientProvider } from '@tanstack/react-query';
import { cleanup, render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, it, vi } from 'vitest';

vi.mock('@tauri-apps/api/event', () => ({
  listen: vi.fn(() => Promise.resolve(() => {}))
}));

import { ConfirmProvider } from '@/components/ConfirmProvider';
import { TooltipProvider } from '@/components/ui/tooltip';
import { api } from '@/lib/api';
import { queryClient, queryKeys } from '@/lib/query';
import type { AppConfig, BootstrapData } from '@/types/models';

import { RemotePlayPairingDialog } from './components/RemotePlayPairingDialog';
import { RemotePlayStatusCard } from './components/RemotePlayStatusCard';
import SettingsPage from './SettingsPage';

const defaultVndbContent: AppConfig['vndbContent'] = {
  explicit: 'safe',
  violence: 'safe',
  filtered: 'hide',
  spoiler: 'none'
};

const defaultLibraryView: AppConfig['libraryView'] = {
  mode: 'grid',
  gridSize: 150,
  sort: 'title',
  direction: 'asc',
  filter: 'all'
};

function sampleBootstrap(): BootstrapData {
  return {
    appVersion: '1.4.2',
    stats: { gameCount: 12, totalPlaytimeSeconds: 7_260 },
    runningGames: [],
    configWarning: null,
    config: {
      schemaVersion: 1,
      startup: 'off',
      closeToTray: true,
      onGameLaunch: 'none',
      checkUpdates: true,
      idleDetection: false,
      remotePlay: { enabled: false, audio: true, quality: 'medium' },
      discordRpc: true,
      discordButtons: true,
      showFpsCounter: false,
      vndbContent: { ...defaultVndbContent },
      libraryView: { ...defaultLibraryView },
      window: { x: null, y: null, width: 1280, height: 720, maximized: false },
      translator: {} as AppConfig['translator']
    }
  };
}

function renderSettings(data = sampleBootstrap()) {
  queryClient.clear();
  queryClient.setQueryData(queryKeys.bootstrap, data);
  return render(
    <QueryClientProvider client={queryClient}>
      <TooltipProvider>
        <ConfirmProvider>
          <SettingsPage />
        </ConfirmProvider>
      </TooltipProvider>
    </QueryClientProvider>
  );
}

afterEach(() => {
  cleanup();
  queryClient.clear();
  vi.restoreAllMocks();
});

describe('SettingsPage', () => {
  it('renders grouped settings sections and the info rail', () => {
    renderSettings();

    expect(screen.getByText('General')).toBeInTheDocument();
    expect(screen.getByText('Gameplay & Display')).toBeInTheDocument();
    expect(screen.getByText('VNDB Content')).toBeInTheDocument();
    expect(screen.getByText('Danger Zone')).toBeInTheDocument();
    expect(screen.getByText('Library Backup')).toBeInTheDocument();
    expect(screen.getByText('v1.4.2')).toBeInTheDocument();
    expect(screen.getByText('12')).toBeInTheDocument();
    expect(screen.getByText('2h 1m')).toBeInTheDocument();
  });

  it('updates VNDB content filters via segmented choices and toggles switches', async () => {
    const user = userEvent.setup();
    const data = sampleBootstrap();
    const updateSpy = vi
      .spyOn(api, 'updateConfig')
      .mockResolvedValue(data.config);
    renderSettings(data);

    const explicitGroup = screen.getByRole('radiogroup', {
      name: 'Explicit Content'
    });
    await user.click(
      within(explicitGroup).getByRole('radio', { name: 'Explicit' })
    );

    expect(updateSpy).toHaveBeenCalledWith(
      {
        vndbContent: {
          ...data.config.vndbContent,
          explicit: 'explicit'
        }
      },
      expect.anything()
    );

    const fpsSwitch = screen.getByRole('switch', { name: 'FPS Counter' });
    await user.click(fpsSwitch);

    expect(updateSpy).toHaveBeenCalledWith(
      { showFpsCounter: true },
      expect.anything()
    );
  });

  it('requires confirmation before enabling idle detection', async () => {
    const user = userEvent.setup();
    const data = sampleBootstrap();
    const updateSpy = vi
      .spyOn(api, 'updateConfig')
      .mockResolvedValue({ ...data.config, idleDetection: true });
    renderSettings(data);

    const idleSwitch = screen.getByRole('switch', { name: 'Idle Detection' });
    await user.click(idleSwitch);

    expect(
      await screen.findByText('Enable Idle Detection?')
    ).toBeInTheDocument();
    await user.click(screen.getByRole('button', { name: 'Cancel' }));
    expect(updateSpy).not.toHaveBeenCalled();

    await user.click(idleSwitch);
    await user.click(
      await screen.findByRole('button', { name: 'Enable Anyway' })
    );

    expect(updateSpy).toHaveBeenCalledWith(
      { idleDetection: true },
      expect.anything()
    );
  });

  it('confirms destructive actions in the danger zone', async () => {
    const user = userEvent.setup();
    const data = sampleBootstrap();
    const resetSpy = vi
      .spyOn(api, 'resetConfig')
      .mockResolvedValue(data.config);
    renderSettings(data);

    await user.click(screen.getByRole('button', { name: 'Reset Settings' }));
    await user.click(await screen.findByRole('button', { name: 'Reset' }));

    expect(resetSpy).toHaveBeenCalledTimes(1);
  });
});

describe('RemotePlayPairingDialog', () => {
  const code = {
    pin: '482913',
    secondsLeft: 120,
    fingerprint: 'ab'.repeat(32),
    serverName: 'DESKTOP-1',
    port: 48010
  };
  const handlers = { onCancel: vi.fn(), onClose: vi.fn(), onRestart: vi.fn() };

  it('shows a pairing QR code when the address is known', async () => {
    render(
      <RemotePlayPairingDialog
        code={code}
        address="192.168.1.20"
        {...handlers}
      />
    );
    const image = await screen.findByRole('img', { name: 'Pairing QR code' });
    expect(image.getAttribute('src')).toMatch(/^data:image\/svg\+xml/u);
    expect(screen.getByLabelText('PIN')).toHaveTextContent('482913');
  });

  it('shows only the PIN when the address is unknown', () => {
    render(
      <RemotePlayPairingDialog code={code} address={null} {...handlers} />
    );
    expect(screen.getByLabelText('PIN')).toHaveTextContent('482913');
    expect(
      screen.queryByRole('img', { name: 'Pairing QR code' })
    ).not.toBeInTheDocument();
  });
});

describe('RemotePlayStatusCard', () => {
  const status = {
    state: 'listening' as const,
    hosting: null,
    pairing: { active: false },
    address: '192.168.1.20',
    port: 48010,
    width: null,
    height: null,
    fps: null,
    client: null,
    failure: null
  };

  it('shows the local address while the host is listening', () => {
    render(<RemotePlayStatusCard status={status} />);
    expect(screen.getByText('Ready')).toBeInTheDocument();
    expect(screen.getByText('192.168.1.20')).toBeInTheDocument();
  });

  it('shows a phone connected with no game running', () => {
    render(
      <RemotePlayStatusCard
        status={{
          ...status,
          client: { deviceName: 'Pixel 8', fingerprint: 'ab' }
        }}
      />
    );
    expect(screen.getByText('Connected to Pixel 8')).toBeInTheDocument();
    expect(screen.getByText('192.168.1.20')).toBeInTheDocument();
  });
});
