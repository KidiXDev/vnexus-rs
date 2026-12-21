import { Check, TimerOff } from 'lucide-react';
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
import type { PairingCode } from '@/types/models';

const PAIRED_CLOCK_SLACK_MS = 5_000;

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
  return (
    <>
      <DialogHeader>
        <DialogTitle>Pair Device</DialogTitle>
        <DialogDescription>
          {qr
            ? 'Scan this code or enter the PIN in VNexus Play on your phone.'
            : 'Enter this PIN in VNexus Play on your phone.'}
        </DialogDescription>
      </DialogHeader>
      {qr && (
        <img
          src={qr}
          alt="Pairing QR code"
          className="mx-auto size-44 rounded-lg bg-white p-1"
        />
      )}
      <output
        aria-label="PIN"
        className="flex justify-center gap-2 py-2 font-mono text-3xl font-semibold tabular-nums"
      >
        {[...code.pin].map((digit, index) => (
          <span
            key={index}
            className="grid h-14 w-11 place-items-center rounded-lg border border-border/60 bg-muted/40"
          >
            {digit}
          </span>
        ))}
      </output>
      <div className="flex items-center gap-3">
        <Progress
          aria-label="Time left"
          value={(left / Math.max(1, code.secondsLeft)) * 100}
          className="flex-1"
        />
        <span className="text-xs text-muted-foreground tabular-nums">
          {Math.floor(left / 60)}:{String(left % 60).padStart(2, '0')}
        </span>
      </div>
      {address && (
        <div className="flex items-center justify-between rounded-lg border border-border/40 bg-muted/30 px-3 py-2 text-sm">
          <span className="text-muted-foreground">Address</span>
          <span className="font-mono">{address}</span>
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
              ? 'grid size-12 place-items-center rounded-full bg-emerald-500/15 text-emerald-400'
              : 'grid size-12 place-items-center rounded-full bg-muted text-muted-foreground'
          }
        >
          <Icon className="size-6" aria-hidden="true" />
        </span>
        <DialogTitle>{paired ? 'Device Paired' : 'PIN Expired'}</DialogTitle>
        {paired && (
          <DialogDescription className="text-base">
            {outcome.device}
          </DialogDescription>
        )}
      </div>
      <DialogFooter>
        {paired ? (
          <Button onClick={onClose}>Done</Button>
        ) : (
          <>
            <Button variant="outline" onClick={onClose}>
              Close
            </Button>
            <Button onClick={onRestart}>New PIN</Button>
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
