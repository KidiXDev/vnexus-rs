import { toast } from 'sonner';

import { api, errorMessage, type AppUpdate } from '@/lib/api';

export const REPOSITORY_URL = 'https://github.com/KidiXDev/vnexus-rs';
const LATEST_RELEASE_URL = `${REPOSITORY_URL}/releases/latest`;
let installing = false;

export function openExternal(url: string) {
  void api
    .openExternalUrl(url)
    .catch((error) => toast.error(errorMessage(error)));
}

export function notifyUpdate({ version, canInstall }: AppUpdate) {
  if (installing) return;
  toast.info(`VNexus ${version} is available`, {
    id: 'app-update',
    duration: canInstall ? Infinity : 15_000,
    closeButton: true,
    action: canInstall
      ? {
          label: 'Install and Restart',
          onClick: () => void installUpdate(version)
        }
      : { label: 'Download', onClick: () => openExternal(LATEST_RELEASE_URL) }
  });
}

async function installUpdate(version: string) {
  if (installing) return;
  installing = true;
  const id = toast.loading(`Downloading VNexus ${version}…`);
  try {
    await api.installUpdate(version);
    toast.dismiss(id);
  } catch (error) {
    toast.error(errorMessage(error), {
      id,
      action: {
        label: 'View Releases',
        onClick: () => openExternal(LATEST_RELEASE_URL)
      }
    });
  } finally {
    installing = false;
  }
}
