import { Check, Copy } from 'lucide-react';
import { useEffect, useState } from 'react';

import { Button } from '@/components/ui/button';
import { cn } from '@/lib/utils';
import type { RemotePlayStatus } from '@/types/models';

const DEFAULT_PORT = 48010;
const COPIED_MS = 1_500;

type Tone = 'idle' | 'busy' | 'live' | 'error';

const toneDot: Record<Tone, string> = {
  idle: 'bg-muted-foreground/60',
  busy: 'bg-amber-400',
  live: 'bg-emerald-400',
  error: 'bg-destructive'
};

function describe(status: RemotePlayStatus | undefined): {
  tone: Tone;
  title: string;
  detail: string | null;
} {
  if (!status?.hosting) {
    return status?.client
      ? {
          tone: 'live',
          title: `Connected to ${status.client.deviceName}`,
          detail: null
        }
      : {
          tone: 'idle',
          title: 'Ready',
          detail: 'Launch a game from VNexus to stream it.'
        };
  }
  if (status.state === 'failed') {
    return { tone: 'error', title: 'Stream Failed', detail: status.failure };
  }
  if (status.state === 'streaming' && status.client) {
    const size =
      status.width && status.height
        ? `${status.width}×${status.height}${status.fps ? ` · ${status.fps} fps` : ''}`
        : null;
    return {
      tone: 'live',
      title: `Streaming to ${status.client.deviceName}`,
      detail: size
    };
  }
  return { tone: 'busy', title: 'Waiting for a Device', detail: null };
}

export function remotePlayAddress(status: RemotePlayStatus | undefined) {
  if (!status?.address) return null;
  return status.port && status.port !== DEFAULT_PORT
    ? `${status.address}:${status.port}`
    : status.address;
}

function CopyAddress({ address }: { address: string }) {
  const [copied, setCopied] = useState(false);
  useEffect(() => {
    if (!copied) return;
    const timer = setTimeout(() => setCopied(false), COPIED_MS);
    return () => clearTimeout(timer);
  }, [copied]);
  return (
    <div className="flex items-center gap-1 rounded-lg border border-border/40 bg-muted/30 py-0.5 pr-0.5 pl-3">
      <span className="font-mono text-sm">{address}</span>
      <Button
        variant="ghost"
        size="icon-sm"
        aria-label="Copy Address"
        onClick={() =>
          void navigator.clipboard
            .writeText(address)
            .then(() => setCopied(true))
        }
      >
        {copied ? <Check className="text-emerald-400" /> : <Copy />}
      </Button>
    </div>
  );
}

export function RemotePlayStatusCard({
  status
}: {
  status: RemotePlayStatus | undefined;
}) {
  const { tone, title, detail } = describe(status);
  const address = remotePlayAddress(status);
  return (
    <output className="flex flex-wrap items-center justify-between gap-x-4 gap-y-3 py-4">
      <div className="flex min-w-0 items-center gap-3">
        <span className="relative grid size-8 shrink-0 place-items-center">
          {(tone === 'busy' || tone === 'live') && (
            <span
              className={cn(
                'absolute size-3 animate-ping rounded-full opacity-60',
                toneDot[tone]
              )}
            />
          )}
          <span
            className={cn('relative size-2.5 rounded-full', toneDot[tone])}
          />
        </span>
        <div className="flex min-w-0 flex-col gap-0.5">
          <span className="truncate text-sm font-medium">{title}</span>
          {detail && (
            <span
              className={cn(
                'text-sm',
                tone === 'error' ? 'text-destructive' : 'text-muted-foreground'
              )}
            >
              {detail}
            </span>
          )}
        </div>
      </div>
      {address && <CopyAddress address={address} />}
    </output>
  );
}
