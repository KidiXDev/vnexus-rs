import type { UnlistenFn } from '@tauri-apps/api/event';
import { useEffect, useRef } from 'react';

import { disposeListeners } from '@/lib/api';

export function useTauriEvent<T>(
  subscribe: (handler: (payload: T) => void) => Promise<UnlistenFn>,
  handler: (payload: T) => void
) {
  const latest = useRef(handler);
  useEffect(() => {
    latest.current = handler;
  });
  useEffect(
    () => disposeListeners(subscribe((payload) => latest.current(payload))),
    [subscribe]
  );
}
