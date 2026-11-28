import { beforeEach, expect, it, vi } from 'vitest';

import { notifyUpdate } from '@/lib/updates';

const { info, installUpdate, openExternalUrl, error } = vi.hoisted(() => ({
  info: vi.fn<
    (
      message: string,
      options: {
        action: { label: string; onClick: () => void };
      }
    ) => void
  >(),
  installUpdate: vi.fn<(version: string) => Promise<void>>(),
  openExternalUrl: vi.fn<(url: string) => Promise<void>>(),
  error: vi.fn()
}));

vi.mock('sonner', () => ({
  toast: { info, error, loading: () => 'download', dismiss: vi.fn() }
}));

vi.mock('@/lib/api', () => ({
  api: { installUpdate, openExternalUrl },
  errorMessage: (failure: Error) => failure.message
}));

beforeEach(() => {
  vi.clearAllMocks();
  openExternalUrl.mockResolvedValue();
});

it('offers to install a signed update and reports a failed install', async () => {
  installUpdate.mockRejectedValueOnce(
    new Error('Signature verification failed')
  );
  notifyUpdate({ version: '1.2.0', canInstall: true });

  const action = info.mock.calls[0]?.[1].action;
  expect(action?.label).toBe('Install and Restart');
  expect(installUpdate).not.toHaveBeenCalled();
  action?.onClick();
  action?.onClick();

  expect(installUpdate).toHaveBeenCalledExactlyOnceWith('1.2.0');
  await vi.waitFor(() => {
    expect(error).toHaveBeenCalledWith(
      'Signature verification failed',
      expect.objectContaining({ id: 'download' })
    );
  });
});

it('opens GitHub for a release that requires a manual download', () => {
  notifyUpdate({ version: '1.2.0', canInstall: false });

  const action = info.mock.calls[0]?.[1].action;
  expect(action?.label).toBe('Download');
  action?.onClick();

  expect(openExternalUrl).toHaveBeenCalledWith(
    'https://github.com/KidiXDev/vnexus-rs/releases/latest'
  );
  expect(installUpdate).not.toHaveBeenCalled();
});
