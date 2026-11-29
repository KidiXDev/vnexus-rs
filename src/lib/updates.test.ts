import { beforeEach, expect, it, vi } from 'vitest';

import {
  dismissUpdate,
  installUpdate,
  notifyUpdate,
  useUpdateStore
} from '@/lib/updates';
import type { TransferProgress } from '@/types/models';

const { apiInstall } = vi.hoisted(() => ({
  apiInstall:
    vi.fn<
      (
        version: string,
        onProgress?: (progress: TransferProgress) => void
      ) => Promise<void>
    >()
}));

vi.mock('sonner', () => ({ toast: { error: vi.fn() } }));

vi.mock('@/lib/api', () => ({
  api: { installUpdate: apiInstall, openExternalUrl: vi.fn() },
  errorMessage: (failure: Error) => failure.message
}));

beforeEach(() => {
  vi.clearAllMocks();
  useUpdateStore.setState({
    open: false,
    update: null,
    progress: null,
    error: null
  });
});

it('streams download progress and reports a failed install', async () => {
  let report: ((progress: TransferProgress) => void) | undefined;
  let fail: ((error: Error) => void) | undefined;
  apiInstall.mockImplementationOnce((_version, onProgress) => {
    report = onProgress;
    return new Promise((_resolve, reject) => {
      fail = reject;
    });
  });
  notifyUpdate({ version: '1.2.0', canInstall: true });

  const install = installUpdate('1.2.0');
  void installUpdate('1.2.0');
  expect(apiInstall).toHaveBeenCalledOnce();

  const progress = { phase: 'download', completed: 512, total: 1024 };
  report?.(progress);
  expect(useUpdateStore.getState().progress).toEqual(progress);

  dismissUpdate();
  expect(useUpdateStore.getState().open).toBe(true);

  fail?.(new Error('Signature verification failed'));
  await install;
  expect(useUpdateStore.getState()).toMatchObject({
    progress: null,
    error: 'Signature verification failed'
  });
});

it('shows and dismisses an available update', () => {
  const update = { version: '1.2.0', canInstall: false };
  notifyUpdate(update);
  expect(useUpdateStore.getState()).toMatchObject({ open: true, update });

  dismissUpdate();
  expect(useUpdateStore.getState()).toMatchObject({ open: false, update });
});
