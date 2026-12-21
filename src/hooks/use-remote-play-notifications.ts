import { useRef } from 'react';
import { toast } from 'sonner';

import { useTauriEvent } from '@/hooks/use-tauri-event';
import { onRemotePlay } from '@/lib/api';
import { queryClient, queryKeys } from '@/lib/query';
import type { RemotePlayClient, RemotePlayStatus } from '@/types/models';

function streamingClient(status: RemotePlayStatus) {
  return status.hosting === 'game' && status.state === 'streaming'
    ? status.client
    : null;
}

export function useRemotePlayNotifications() {
  const connected = useRef<RemotePlayClient | null>(null);
  useTauriEvent(onRemotePlay, (status) => {
    queryClient.setQueryData(queryKeys.remotePlayStatus, status);
    const client = streamingClient(status);
    const previous = connected.current;
    if (client?.fingerprint === previous?.fingerprint) return;
    connected.current = client;
    if (client) toast.success(`${client.deviceName} connected`);
    else if (previous) toast(`${previous.deviceName} disconnected`);
  });
}
