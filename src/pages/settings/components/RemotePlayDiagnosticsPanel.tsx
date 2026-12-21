import { useMutation } from '@tanstack/react-query';
import {
  Activity,
  CheckCircle2,
  QrCode,
  ShieldAlert,
  TriangleAlert,
  XCircle
} from 'lucide-react';
import { toast } from 'sonner';

import { PendingLabel } from '@/components/PendingLabel';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { api, errorMessage } from '@/lib/api';
import { cn, withMinimumDuration } from '@/lib/utils';
import type {
  RemotePlayCheckStatus,
  RemotePlayDiagnosticVerdict
} from '@/types/models';

const verdictStyles: Record<
  RemotePlayDiagnosticVerdict,
  { label: string; badge: string; panel: string }
> = {
  ready: {
    label: 'Ready',
    badge:
      'border-emerald-500/30 bg-emerald-500/15 text-emerald-600 dark:text-emerald-400',
    panel: 'border-emerald-500/25 bg-emerald-500/5'
  },
  attention: {
    label: 'Attention',
    badge:
      'border-amber-500/30 bg-amber-500/15 text-amber-600 dark:text-amber-400',
    panel: 'border-amber-500/25 bg-amber-500/5'
  },
  issue: {
    label: 'Issue Found',
    badge: 'border-destructive/30 bg-destructive/15 text-destructive',
    panel: 'border-destructive/30 bg-destructive/5'
  }
};

function CheckIcon({ status }: { status: RemotePlayCheckStatus }) {
  if (status === 'pass') {
    return (
      <CheckCircle2
        className="mt-0.5 size-4 shrink-0 text-emerald-500 dark:text-emerald-400"
        aria-hidden="true"
      />
    );
  }
  if (status === 'warn') {
    return (
      <TriangleAlert
        className="mt-0.5 size-4 shrink-0 text-amber-500 dark:text-amber-400"
        aria-hidden="true"
      />
    );
  }
  return (
    <XCircle
      className="mt-0.5 size-4 shrink-0 text-destructive"
      aria-hidden="true"
    />
  );
}

export function RemotePlayDiagnosticsPanel({
  port,
  discovery,
  onPairDevice
}: {
  port: number;
  discovery: boolean;
  onPairDevice?: () => void;
}) {
  const diagnostics = useMutation({
    mutationFn: () => withMinimumDuration(api.remotePlayDiagnostics(), 300),
    onError: (error) => toast.error(errorMessage(error))
  });

  const result = diagnostics.data;
  const style = result ? verdictStyles[result.verdict] : null;

  return (
    <div className="py-4">
      <div className="rounded-xl border border-border/50 bg-background/40 p-4">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="flex min-w-0 items-center gap-3">
            <span className="grid size-8 shrink-0 place-items-center rounded-lg border border-border/40 bg-muted/40 text-muted-foreground">
              <Activity className="size-4" aria-hidden="true" />
            </span>
            <div className="min-w-0">
              <div className="flex flex-wrap items-center gap-2">
                <h3 className="text-sm font-medium">Host Readiness Check</h3>
                {result && style && (
                  <Badge variant="outline" className={style.badge}>
                    {style.label}
                  </Badge>
                )}
                {result && result.localRttMs !== null && (
                  <Badge variant="secondary" className="font-mono tabular-nums">
                    {result.localRttMs < 1
                      ? '< 1 ms'
                      : `${result.localRttMs.toFixed(1)} ms`}
                  </Badge>
                )}
              </div>
              <p className="mt-0.5 text-xs text-muted-foreground sm:text-sm">
                Verify the Xenon listener, stream port, LAN address, and
                discovery beacon.
              </p>
            </div>
          </div>

          <Button
            variant="outline"
            size="sm"
            disabled={diagnostics.isPending}
            onClick={() => diagnostics.mutate()}
          >
            <PendingLabel pending={diagnostics.isPending}>
              <Activity />
              {result ? 'Re-run Check' : 'Test Host'}
            </PendingLabel>
          </Button>
        </div>

        {result && style && (
          <div className="mt-4 space-y-3">
            <div
              className={cn(
                'rounded-lg border px-3 py-2 text-xs sm:text-sm',
                style.panel
              )}
            >
              {result.summary}
            </div>

            <ul className="divide-y divide-border/30 rounded-lg border border-border/40 bg-background/50">
              {result.checks.map((item) => (
                <li
                  key={item.id}
                  className="flex items-start justify-between gap-3 px-3 py-2.5"
                >
                  <div className="flex min-w-0 items-start gap-2.5">
                    <CheckIcon status={item.status} />
                    <div className="min-w-0">
                      <p className="text-sm font-medium">{item.label}</p>
                      <p className="text-xs text-muted-foreground">
                        {item.detail}
                      </p>
                    </div>
                  </div>
                  {item.id === 'devices' &&
                    item.status === 'warn' &&
                    onPairDevice && (
                      <Button
                        variant="outline"
                        size="xs"
                        className="shrink-0"
                        onClick={onPairDevice}
                      >
                        <QrCode />
                        Pair
                      </Button>
                    )}
                </li>
              ))}
            </ul>

            <p className="flex items-start gap-2 text-xs text-muted-foreground">
              <ShieldAlert
                className="mt-0.5 size-3.5 shrink-0"
                aria-hidden="true"
              />
              <span>
                Allow TCP {port}
                {discovery ? ` and UDP ${port + 1}` : ''} in Windows Firewall on
                your Wi-Fi network. For Wi-Fi bandwidth and stability stress
                tests, run the Connection Test inside VNexus Play on Android.
              </span>
            </p>
          </div>
        )}
      </div>
    </div>
  );
}
