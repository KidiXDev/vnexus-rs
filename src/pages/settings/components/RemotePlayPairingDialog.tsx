import { Check, Copy, QrCode, RefreshCw, TimerOff } from 'lucide-react';
import { useCallback, useEffect, useRef, useState } from 'react';

import { Button } from '@/components/ui/button';
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle
} from '@/components/ui/dialog';
import { Progress } from '@/components/ui/progress';
import { useTauriEvent } from '@/hooks/use-tauri-event';
import { api, onRemotePlay } from '@/lib/api';
import { queryClient, queryKeys } from '@/lib/query';
import { pairingLink, qrImage } from '@/lib/remote-play';
import { cn } from '@/lib/utils';
import type { PairingCode } from '@/types/models';

import { useCopyFeedback } from './use-copy-feedback';

const PAIRED_CLOCK_SLACK_MS = 5_000;
const LOW_TIME_THRESHOLD_SECS = 20;

type Outcome = { kind: 'paired'; device: string } | { kind: 'expired' };

function useCountdown(seconds: number) {
  const [left, setLeft] = useState(seconds);
  useEffect(() => {
    const timer = setInterval(
      () => setLeft((value) => Math.max(0, value - 1)),
      1000
    );
    return () => clearInterval(timer);
  }, []);
  return left;
}

async function newestPairing(since: number): Promise<Outcome> {
  const devices = await queryClient.fetchQuery({
    queryKey: queryKeys.remotePlayDevices,
    queryFn: api.remotePlayDevices,
    staleTime: 0
  });
  const device = devices
    .filter((item) => item.pairedAtUnix * 1000 >= since - PAIRED_CLOCK_SLACK_MS)
    .toSorted((a, b) => b.pairedAtUnix - a.pairedAtUnix)[0];
  return device ? { kind: 'paired', device: device.name } : { kind: 'expired' };
}

function usePairingQr(code: PairingCode, address: string | null) {
  const [image, setImage] = useState<string | null>(null);
  useEffect(() => {
    if (!address) return;
    let current = true;
    void qrImage(pairingLink(code, address)).then(
      (url) => current && setImage(url),
      () => current && setImage(null)
    );
    return () => {
      current = false;
    };
  }, [code, address]);
  return address ? image : null;
}

function PinView({
  code,
  address,
  onCancel
}: {
  code: PairingCode;
  address: string | null;
  onCancel: () => void;
}) {
  const left = useCountdown(code.secondsLeft);
  const qr = usePairingQr(code, address);
  const pinCopy = useCopyFeedback();
  const addressCopy = useCopyFeedback();
  const lowTime = left <= LOW_TIME_THRESHOLD_SECS;

  return (
    <>
      <DialogHeader>
        <div className="flex items-center gap-3">
          <span className="grid size-9 shrink-0 place-items-center rounded-lg bg-primary/15 text-primary">
            <QrCode className="size-4.5" aria-hidden="true" />
          </span>
          <div className="min-w-0">
            <DialogTitle>Pair Device</DialogTitle>
            <DialogDescription>
              {qr
                ? 'Scan this code or enter the PIN in VNexus Play.'
                : 'Enter this PIN in VNexus Play on your phone.'}
            </DialogDescription>
          </div>
        </div>
      </DialogHeader>

      {qr && (
        <div className="flex flex-col items-center gap-2 rounded-xl border border-border/50 bg-muted/25 p-4">
          <img
            src={qr}
            alt="Pairing QR code"
            className="size-44 rounded-lg bg-white p-1.5 shadow-sm ring-1 ring-black/10"
          />
          <span className="text-xs text-muted-foreground">
            Open VNexus Play → Pair PC → Scan QR
          </span>
        </div>
      )}

      <div className="space-y-2">
        <div className="flex items-center justify-between">
          <span className="text-xs font-medium text-muted-foreground">
            One-Time PIN
          </span>
          <Button
            variant="ghost"
            size="xs"
            onClick={() => pinCopy.copy(code.pin)}
          >
            {pinCopy.copied ? (
              <>
                <Check className="text-emerald-400" />
                Copied
              </>
            ) : (
              <>
                <Copy />
                Copy PIN
              </>
            )}
          </Button>
        </div>
        <output
          aria-label="PIN"
          className="flex justify-center gap-2 font-mono text-3xl font-semibold tabular-nums"
        >
          {[...code.pin].map((digit, index) => (
            <span
              key={index}
              className="grid h-14 w-11 place-items-center rounded-lg border border-border/60 bg-muted/40 shadow-xs"
            >
              {digit}
            </span>
          ))}
        </output>
      </div>

      <div className="flex items-center gap-3">
        <Progress
          aria-label="Time left"
          value={(left / Math.max(1, code.secondsLeft)) * 100}
          className={cn(
            'flex-1',
            lowTime && '[&_[data-slot=progress-indicator]]:bg-amber-400'
          )}
        />
        <span
          className={cn(
            'text-xs font-medium tabular-nums',
            lowTime
              ? 'text-amber-500 dark:text-amber-400'
              : 'text-muted-foreground'
          )}
        >
          {Math.floor(left / 60)}:{String(left % 60).padStart(2, '0')}
        </span>
      </div>

      {(address || code.serverName) && (
        <div className="divide-y divide-border/30 rounded-lg border border-border/40 bg-muted/30 text-sm">
          {code.serverName && (
            <div className="flex items-center justify-between px-3 py-2">
              <span className="text-xs text-muted-foreground">Host PC</span>
              <span className="font-medium">{code.serverName}</span>
            </div>
          )}
          {address && (
            <div className="flex items-center justify-between gap-2 px-3 py-1.5">
              <span className="text-xs text-muted-foreground">Address</span>
              <div className="flex items-center gap-1">
                <span className="font-mono text-sm">{address}</span>
                <Button
                  variant="ghost"
                  size="icon-xs"
                  aria-label="Copy Host Address"
                  onClick={() => addressCopy.copy(address)}
                >
                  {addressCopy.copied ? (
                    <Check className="text-emerald-400" />
                  ) : (
                    <Copy />
                  )}
                </Button>
              </div>
            </div>
          )}
        </div>
      )}

      <DialogFooter>
        <Button variant="outline" onClick={onCancel}>
          Cancel
        </Button>
      </DialogFooter>
    </>
  );
}

function OutcomeView({
  outcome,
  onClose,
  onRestart
}: {
  outcome: Outcome;
  onClose: () => void;
  onRestart: () => void;
}) {
  const paired = outcome.kind === 'paired';
  const Icon = paired ? Check : TimerOff;
  return (
    <div className="flex animate-in flex-col gap-6 duration-300 zoom-in-95 fade-in">
      <div className="flex flex-col items-center gap-3 pt-2 text-center">
        <span
          className={
            paired
              ? 'grid size-12 place-items-center rounded-full bg-emerald-500/15 text-emerald-400 ring-1 ring-emerald-500/30'
              : 'grid size-12 place-items-center rounded-full bg-muted text-muted-foreground'
          }
        >
          <Icon className="size-6" aria-hidden="true" />
        </span>
        <DialogTitle>{paired ? 'Device Paired' : 'PIN Expired'}</DialogTitle>
        <DialogDescription className="text-sm">
          {paired
            ? `${outcome.device} is now linked and ready to stream.`
            : 'The pairing window closed. Generate a fresh PIN to try again.'}
        </DialogDescription>
      </div>
      <DialogFooter>
        {paired ? (
          <Button onClick={onClose}>Done</Button>
        ) : (
          <>
            <Button variant="outline" onClick={onClose}>
              Close
            </Button>
            <Button onClick={onRestart}>
              <RefreshCw />
              New PIN
            </Button>
          </>
        )}
      </DialogFooter>
    </div>
  );
}

export function RemotePlayPairingDialog({
  code,
  address,
  onCancel,
  onClose,
  onRestart
}: {
  code: PairingCode;
  address: string | null;
  onCancel: () => void;
  onClose: () => void;
  onRestart: () => void;
}) {
  const [openedAt] = useState(() => Date.now());
  const settling = useRef(false);
  const [outcome, setOutcome] = useState<Outcome | null>(null);

  const settle = useCallback(() => {
    if (settling.current) return;
    settling.current = true;
    void newestPairing(openedAt).then(setOutcome, () =>
      setOutcome({ kind: 'expired' })
    );
  }, [openedAt]);

  useTauriEvent(onRemotePlay, (status) => {
    if (!status.pairing.active) settle();
  });
  useEffect(() => {
    const timer = setTimeout(settle, code.secondsLeft * 1000);
    return () => clearTimeout(timer);
  }, [settle, code.secondsLeft]);

  return (
    <Dialog
      open
      onOpenChange={(open) => {
        if (open) return;
        if (outcome) onClose();
        else onCancel();
      }}
    >
      <DialogContent className="border border-border/30 shadow-xl sm:max-w-sm">
        {outcome ? (
          <OutcomeView
            outcome={outcome}
            onClose={onClose}
            onRestart={onRestart}
          />
        ) : (
          <PinView code={code} address={address} onCancel={onCancel} />
        )}
      </DialogContent>
    </Dialog>
  );
}
