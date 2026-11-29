import { toast } from 'sonner';
import { create } from 'zustand';

import { api, errorMessage, type AppUpdate } from '@/lib/api';
import type { TransferProgress } from '@/types/models';

export const REPOSITORY_URL = 'https://github.com/KidiXDev/vnexus-rs';
export const LATEST_RELEASE_URL = `${REPOSITORY_URL}/releases/latest`;

interface UpdateState {
  open: boolean;
  update: AppUpdate | null;
  progress: TransferProgress | null;
  error: string | null;
}

export const useUpdateStore = create<UpdateState>(() => ({
  open: false,
  update: null,
  progress: null,
  error: null
}));

export function openExternal(url: string) {
  void api
    .openExternalUrl(url)
    .catch((error) => toast.error(errorMessage(error)));
}

export function notifyUpdate(update: AppUpdate) {
  if (useUpdateStore.getState().progress) return;
  useUpdateStore.setState({ open: true, update, error: null });
}

export function dismissUpdate() {
  if (useUpdateStore.getState().progress) return;
  useUpdateStore.setState({ open: false });
}

export async function installUpdate(version: string) {
  if (useUpdateStore.getState().progress) return;
  useUpdateStore.setState({
    progress: { phase: 'download', completed: 0, total: 0 },
    error: null
  });
  try {
    await api.installUpdate(version, (progress) =>
      useUpdateStore.setState({ progress })
    );
    useUpdateStore.setState({ progress: null });
  } catch (error) {
    useUpdateStore.setState({ progress: null, error: errorMessage(error) });
  }
}
