import { toast } from 'sonner';

import { api, errorMessage } from '@/lib/api';

export const REPOSITORY_URL = 'https://github.com/KidiXDev/vnexus-rs';
const LATEST_RELEASE_URL = `${REPOSITORY_URL}/releases/latest`;

export function openExternal(url: string) {
  void api
    .openExternalUrl(url)
    .catch((error) => toast.error(errorMessage(error)));
}

export function notifyUpdate(version: string) {
  toast.info(`VNexus ${version} is available`, {
    duration: 15_000,
    action: {
      label: 'Download',
      onClick: () => openExternal(LATEST_RELEASE_URL)
    }
  });
}
