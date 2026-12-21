import {
  Check,
  Copy,
  Cpu,
  Fingerprint,
  Gauge,
  Monitor,
  Network,
  Radio,
  RefreshCw,
  Smartphone,
  TriangleAlert,
  type LucideIcon
} from 'lucide-react';

import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger
} from '@/components/ui/tooltip';
import { shortFingerprint } from '@/lib/remote-play';
import { cn } from '@/lib/utils';
import type { RemotePlayStatus } from '@/types/models';

import { useCopyFeedback } from './use-copy-feedback';

const DEFAULT_PORT = 48010;

type Tone = 'idle' | 'busy' | 'live' | 'error';

const toneDot: Record<Tone, string> = {
  idle: 'bg-muted-foreground/60',
  busy: 'bg-amber-400',
  live: 'bg-emerald-400',
  error: 'bg-destructive'
};

const toneBadge: Record<Tone, { label: string; className: string }> = {
  idle: {
    label: 'Listening',
    className: 'border-border/50 bg-muted/60 text-muted-foreground'
  },
  busy: {
    label: 'Waiting',
    className:
      'border-amber-500/30 bg-amber-500/10 text-amber-500 dark:text-amber-400'
  },
  live: {
    label: 'Live',
    className:
      'border-emerald-500/30 bg-emerald-500/15 text-emerald-600 dark:text-emerald-400'
  },
  error: {
    label: 'Error',
    className: 'border-destructive/30 bg-destructive/15 text-destructive'
  }
};

function describe(status: RemotePlayStatus | undefined): {
  tone: Tone;
  title: string;
  detail: string | null;
  badgeLabel: string;
} {
  if (!status?.hosting) {
    return status?.client
      ? {
          tone: 'live',
          title: `Connected to ${status.client.deviceName}`,
          detail: 'Companion session active. Launch a game to begin streaming.',
          badgeLabel: 'Connected'
        }
      : {
          tone: 'idle',
          title: 'Ready',
          detail: 'Launch a game from VNexus to stream it.',
          badgeLabel: 'Listening'
        };
  }
  if (status.state === 'failed') {
    return {
      tone: 'error',
      title: 'Stream Failed',
      detail: status.failure ?? status.lastError ?? 'Unable to stream window.',
      badgeLabel: 'Error'
    };
  }
  if (status.state === 'streaming' && status.client) {
    const size =
      status.width && status.height
        ? `${status.width}×${status.height}${status.fps ? ` · ${status.fps} fps` : ''}`
        : null;
    return {
      tone: 'live',
      title: `Streaming to ${status.client.deviceName}`,
      detail: size,
      badgeLabel: 'Streaming'
    };
  }
  return {
    tone: 'busy',
    title: 'Waiting for a Device',
    detail: 'Game is ready to stream once your phone connects.',
    badgeLabel: 'Waiting'
  };
}

export function remotePlayAddress(status: RemotePlayStatus | undefined) {
  if (!status?.address) return null;
  return status.port && status.port !== DEFAULT_PORT
    ? `${status.address}:${status.port}`
    : status.address;
}

function formatBitrate(kbps: number | null | undefined): string {
  if (!kbps) return 'Auto';
  return kbps >= 1000
    ? `${(kbps / 1000).toFixed(kbps % 1000 === 0 ? 0 : 1)} Mbps`
    : `${kbps} kbps`;
}

function CopyPill({
  value,
  display,
  label
}: {
  value: string;
  display?: string;
  label: string;
}) {
  const { copied, copy } = useCopyFeedback();

  return (
    <div className="flex items-center gap-1 rounded-lg border border-border/50 bg-muted/40 py-0.5 pr-0.5 pl-2.5">
      <span className="font-mono text-xs sm:text-sm">{display ?? value}</span>
      <Tooltip>
        <TooltipTrigger
          render={
            <Button
              variant="ghost"
              size="icon-xs"
              aria-label={label}
              onClick={() => copy(value)}
            />
          }
        >
          {copied ? <Check className="text-emerald-400" /> : <Copy />}
        </TooltipTrigger>
        <TooltipContent>{copied ? 'Copied' : label}</TooltipContent>
      </Tooltip>
    </div>
  );
}

function TelemetryTile({
  icon: Icon,
  label,
  value,
  mono = false,
  copyValue
}: {
  icon: LucideIcon;
  label: string;
  value: string;
  mono?: boolean;
  copyValue?: string;
}) {
  const { copied, copy } = useCopyFeedback();

  return (
    <div className="flex flex-col justify-between gap-1 rounded-lg border border-border/40 bg-background/50 px-3 py-2">
      <span className="flex items-center gap-1.5 text-xs text-muted-foreground">
        <Icon className="size-3.5 shrink-0" aria-hidden="true" />
        <span className="truncate">{label}</span>
      </span>
      <div className="flex items-center justify-between gap-1">
        <span
          className={cn(
            'truncate text-xs font-medium text-foreground sm:text-sm',
            mono && 'font-mono tabular-nums'
          )}
          title={copyValue ?? value}
        >
          {value}
        </span>
        {copyValue && (
          <Button
            variant="ghost"
            size="icon-xs"
            className="size-5 shrink-0"
            aria-label={`Copy ${label}`}
            onClick={() => copy(copyValue)}
          >
            {copied ? (
              <Check className="size-3 text-emerald-400" />
            ) : (
              <Copy className="size-3" />
            )}
          </Button>
        )}
      </div>
    </div>
  );
}

export function RemotePlayStatusCard({
  status,
  onRefresh,
  isRefreshing = false
}: {
  status: RemotePlayStatus | undefined;
  onRefresh?: () => void;
  isRefreshing?: boolean;
}) {
  const { tone, title, detail, badgeLabel } = describe(status);
  const address = remotePlayAddress(status);
  const isStreaming =
    status?.hosting === 'game' && status.state === 'streaming';
  const errorText =
    tone === 'error' ? detail : status?.lastError?.trim() || null;

  return (
    <output className="block py-4">
      <div
        className={cn(
          'rounded-xl border p-4 transition-colors',
          tone === 'live' && 'border-emerald-500/30 bg-emerald-500/5',
          tone === 'busy' && 'border-amber-500/30 bg-amber-500/5',
          tone === 'error' && 'border-destructive/35 bg-destructive/5',
          tone === 'idle' && 'border-border/50 bg-muted/20'
        )}
      >
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="flex min-w-0 items-center gap-3">
            <span className="relative grid size-9 shrink-0 place-items-center rounded-lg border border-border/40 bg-background/70">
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
              <div className="flex flex-wrap items-center gap-2">
                <span className="truncate text-sm font-semibold">{title}</span>
                <Badge
                  variant="outline"
                  className={cn('font-medium', toneBadge[tone].className)}
                >
                  {badgeLabel}
                </Badge>
              </div>
              {detail && tone !== 'error' && (
                <span className="text-xs text-muted-foreground sm:text-sm">
                  {detail}
                </span>
              )}
            </div>
          </div>

          <div className="flex items-center gap-1.5">
            {address && <CopyPill value={address} label="Copy Address" />}
            {onRefresh && (
              <Tooltip>
                <TooltipTrigger
                  render={
                    <Button
                      variant="outline"
                      size="icon-sm"
                      aria-label="Refresh Remote Play Status"
                      disabled={isRefreshing}
                      onClick={onRefresh}
                    />
                  }
                >
                  <RefreshCw className={cn(isRefreshing && 'animate-spin')} />
                </TooltipTrigger>
                <TooltipContent>Refresh host status</TooltipContent>
              </Tooltip>
            )}
          </div>
        </div>

        {errorText && (
          <div
            role="alert"
            className="mt-3 flex items-start gap-2 rounded-lg border border-destructive/30 bg-destructive/10 px-3 py-2 text-xs text-destructive sm:text-sm"
          >
            <TriangleAlert
              className="mt-0.5 size-4 shrink-0"
              aria-hidden="true"
            />
            <span>{errorText}</span>
          </div>
        )}

        {status && (
          <div className="mt-3.5 grid grid-cols-2 gap-2 sm:grid-cols-4">
            {isStreaming ? (
              <>
                <TelemetryTile
                  icon={Monitor}
                  label="Video"
                  value={
                    status.width && status.height
                      ? `${status.width}×${status.height}${status.fps ? ` · ${status.fps} fps` : ''}`
                      : 'Negotiating…'
                  }
                  mono
                />
                <TelemetryTile
                  icon={Gauge}
                  label="Bitrate"
                  value={formatBitrate(status.bitrateKbps)}
                  mono
                />
                <TelemetryTile
                  icon={Cpu}
                  label="Encoder"
                  value={status.encoder?.trim() || 'H.264'}
                />
                <TelemetryTile
                  icon={Smartphone}
                  label="Client Screen"
                  value={
                    status.client?.screenWidth && status.client?.screenHeight
                      ? `${status.client.screenWidth}×${status.client.screenHeight}`
                      : (status.client?.deviceName ?? 'Connected')
                  }
                  mono={Boolean(
                    status.client?.screenWidth && status.client?.screenHeight
                  )}
                />
              </>
            ) : (
              <>
                <TelemetryTile
                  icon={Monitor}
                  label="Host Name"
                  value={status.serverName?.trim() || 'This PC'}
                />
                <TelemetryTile
                  icon={Network}
                  label="Stream Port"
                  value={`TCP ${status.port ?? DEFAULT_PORT}`}
                  mono
                />
                <TelemetryTile
                  icon={Radio}
                  label="LAN Discovery"
                  value={
                    status.discoveryPort
                      ? `UDP ${status.discoveryPort}`
                      : 'Disabled'
                  }
                  mono={Boolean(status.discoveryPort)}
                />
                <TelemetryTile
                  icon={Fingerprint}
                  label="Host Identity"
                  value={
                    status.fingerprint
                      ? shortFingerprint(status.fingerprint)
                      : 'Pending'
                  }
                  mono
                  copyValue={status.fingerprint ?? undefined}
                />
              </>
            )}
          </div>
        )}
      </div>
    </output>
  );
}
