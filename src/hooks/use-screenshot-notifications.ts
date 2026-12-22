import { toast } from 'sonner';

import { useTauriEvent } from '@/hooks/use-tauri-event';
import { onScreenshotFailed } from '@/lib/api';

export function useScreenshotNotifications() {
  useTauriEvent(onScreenshotFailed, (error) => toast.error(error.message));
}
