// @vitest-environment jsdom
import '@testing-library/jest-dom/vitest';
import { QueryClientProvider } from '@tanstack/react-query';
import {
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
  within
} from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { toast } from 'sonner';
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
      screenshotHotkey: 'Shift+F11',
      remotePlay: {
        enabled: false,
        audio: true,
        quality: 'medium',
        fps: 60,
        hardwareEncoder: true,
        inputMode: 'sendInput',
        discovery: true,
        allowKeyboard: true,
        allowSystemKeys: false,
        port: 48010,
        serverName: null
      },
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

  it('changes and clears the screenshot shortcut', async () => {
    const user = userEvent.setup();
    const data = sampleBootstrap();
    const updateSpy = vi
      .spyOn(api, 'updateConfig')
      .mockResolvedValue(data.config);
    renderSettings(data);

    const shortcut = screen.getByRole('textbox', { name: 'Shortcut' });
    expect(shortcut).toHaveValue('Shift+F11');
    fireEvent.keyDown(shortcut, { key: 'F9', code: 'F9', shiftKey: true });
    await waitFor(() =>
      expect(updateSpy).toHaveBeenLastCalledWith(
        { screenshotHotkey: 'Shift+F9' },
        expect.anything()
      )
    );

    await user.click(
      screen.getByRole('button', { name: 'Clear Screenshot shortcut' })
    );
    expect(updateSpy).toHaveBeenLastCalledWith(
      { screenshotHotkey: '' },
      expect.anything()
    );
    expect(shortcut).toHaveValue('');
  });

  it('reports a rejected screenshot shortcut', async () => {
    const message = 'The translator already uses this shortcut';
    vi.spyOn(api, 'updateConfig').mockRejectedValue(new Error(message));
    const toastSpy = vi.spyOn(toast, 'error').mockReturnValue('');
    renderSettings();

    fireEvent.keyDown(screen.getByRole('textbox', { name: 'Shortcut' }), {
      key: 'F9',
      code: 'F9'
    });
    await waitFor(() => expect(toastSpy).toHaveBeenCalledWith(message));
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
    await waitFor(
      () =>
        expect(
          screen.queryByText(
            /Reset all settings, including translator settings/u
          )
        ).not.toBeInTheDocument(),
      { timeout: 2000 }
    );
  });
  it('renders enhanced remote play settings, quality presets, diagnostics, and paired devices', async () => {
    const user = userEvent.setup();
    const data = sampleBootstrap();
    data.config.remotePlay.enabled = true;
    const updateSpy = vi
      .spyOn(api, 'updateConfig')
      .mockResolvedValue(data.config);
    vi.spyOn(api, 'remotePlayStatus').mockResolvedValue({
      state: 'listening',
      hosting: null,
      pairing: { active: false },
      address: '192.168.1.20',
      port: 48010,
      discoveryPort: 48011,
      serverName: 'DESKTOP-VN',
      fingerprint: 'a1b2c3d4e5f6a1b2c3d4',
      encoder: null,
      width: null,
      height: null,
      fps: null,
      bitrateKbps: null,
      framesSent: null,
      client: null,
      failure: null,
      lastError: null
    });
    vi.spyOn(api, 'remotePlayDevices').mockResolvedValue([]);
    vi.spyOn(api, 'remotePlayDiagnostics').mockResolvedValue({
      verdict: 'attention',
      summary:
        'Host is reachable, with optional items to finish before streaming.',
      checkedAtUnix: 1_700_000_000,
      localRttMs: 0.7,
      checks: [
        {
          id: 'host',
          label: 'Host Engine',
          status: 'pass',
          detail: 'Xenon host is online and listening for connections.'
        },
        {
          id: 'devices',
          label: 'Paired Devices',
          status: 'warn',
          detail: 'No Android devices paired yet.'
        }
      ]
    });

    renderSettings(data);

    expect(await screen.findByText('DESKTOP-VN')).toBeInTheDocument();
    expect(screen.getByText('No paired devices yet')).toBeInTheDocument();

    const qualityGroup = screen.getByRole('radiogroup', {
      name: 'Default Stream Quality'
    });
    await user.click(
      within(qualityGroup).getByRole('radio', { name: /Ultra/iu })
    );
    expect(updateSpy).toHaveBeenCalledWith(
      {
        remotePlay: {
          ...data.config.remotePlay,
          quality: 'ultra'
        }
      },
      expect.anything()
    );

    await user.click(screen.getByRole('button', { name: 'Test Host' }));
    expect(
      await screen.findByText(
        'Host is reachable, with optional items to finish before streaming.',
        undefined,
        { timeout: 3000 }
      )
    ).toBeInTheDocument();
    expect(screen.getByText('< 1 ms')).toBeInTheDocument();

    const openExternalSpy = vi
      .spyOn(api, 'openExternalUrl')
      .mockResolvedValue();
    await user.click(
      screen.getByRole('button', { name: /Powered by Xenon/iu })
    );
    expect(openExternalSpy).toHaveBeenCalledWith(
      'https://github.com/KidiXDev/xenon'
    );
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

  it('shows live streaming telemetry when streaming to a device', () => {
    render(
      <RemotePlayStatusCard
        status={{
          ...status,
          state: 'streaming',
          hosting: 'game',
          width: 1920,
          height: 1080,
          fps: 60,
          bitrateKbps: 20_000,
          encoder: 'NVIDIA NVENC',
          client: {
            deviceName: 'Pixel 8',
            fingerprint: 'ab',
            screenWidth: 2400,
            screenHeight: 1080
          }
        }}
      />
    );
    expect(screen.getByText('Streaming to Pixel 8')).toBeInTheDocument();
    expect(screen.getByText('20 Mbps')).toBeInTheDocument();
    expect(screen.getByText('NVIDIA NVENC')).toBeInTheDocument();
    expect(screen.getByText('2400×1080')).toBeInTheDocument();
  });
});
