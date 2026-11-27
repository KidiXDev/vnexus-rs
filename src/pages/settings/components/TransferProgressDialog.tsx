import { AlertTriangle, CircleCheck, CircleX, Loader2 } from 'lucide-react';

import { Button } from '@/components/ui/button';
import {
  Dialog,
  DialogContent,
  DialogFooter,
  DialogHeader,
  DialogTitle
} from '@/components/ui/dialog';
import { Progress } from '@/components/ui/progress';
import { cn } from '@/lib/utils';
import type { TransferProgress, TransferWarning } from '@/types/models';

export interface TransferResult {
  status: 'success' | 'error';
  message: string;
  warnings: TransferWarning[];
}

const phaseLabels: Record<string, string> = {
  read: 'Reading games',
  write: 'Packing games',
  complete: 'Finishing package',
  import: 'Saving to library',
  library: 'Saving to library'
};

function progressPercent(progress: TransferProgress) {
  return Math.min(
    100,
    Math.max(0, (progress.completed / Math.max(progress.total, 1)) * 100)
  );
}

export function TransferProgressPanel({
  progress
}: {
  progress: TransferProgress;
}) {
  const percentage = progressPercent(progress);
  return (
    <div className="space-y-3 rounded-lg border border-border/40 bg-background/30 p-4">
      <div className="flex items-center justify-between gap-4 text-sm">
        <span className="flex min-w-0 items-center gap-2">
          <Loader2 className="size-4 shrink-0 animate-spin text-primary" />
          <span className="truncate">
            {phaseLabels[progress.phase] ?? progress.phase}
          </span>
        </span>
        <span className="text-muted-foreground tabular-nums">
          {Math.round(percentage)}%
        </span>
      </div>
      <Progress value={percentage} />
      {progress.total > 0 && (
        <p className="text-xs text-muted-foreground tabular-nums">
          {progress.completed} of {progress.total} game
          {progress.total === 1 ? '' : 's'}
        </p>
      )}
    </div>
  );
}

export function TransferWarnings({
  warnings
}: {
  warnings: TransferWarning[];
}) {
  if (warnings.length === 0) return null;
  return (
    <output className="block max-h-28 space-y-2 overflow-y-auto">
      {warnings.map((warning, index) => (
        <p
          key={`${warning.category}-${index}`}
          className="flex items-start gap-2 rounded-md border border-amber-500/20 bg-amber-500/5 p-2 text-sm text-amber-200"
        >
          <AlertTriangle className="mt-0.5 size-4 shrink-0" />
          {warning.message}
        </p>
      ))}
    </output>
  );
}

export function TransferResultPanel({ result }: { result: TransferResult }) {
  const success = result.status === 'success';
  const Icon = success ? CircleCheck : CircleX;
  return (
    <div className="animate-in space-y-3 duration-300 fade-in-0 zoom-in-95">
      <div
        role={success ? 'status' : 'alert'}
        className={cn(
          'flex items-start gap-3 rounded-lg border p-4',
          success
            ? 'border-emerald-500/30 bg-emerald-500/5'
            : 'border-destructive/30 bg-destructive/5'
        )}
      >
        <Icon
          className={cn(
            'mt-0.5 size-5 shrink-0',
            success ? 'text-emerald-400' : 'text-destructive'
          )}
        />
        <p className="text-sm">{result.message}</p>
      </div>
      <TransferWarnings warnings={result.warnings} />
    </div>
  );
}

export function TransferProgressDialog({
  open,
  title,
  progress,
  result,
  onClose,
  onOpenChangeComplete
}: {
  open: boolean;
  title: string;
  progress: TransferProgress | null;
  result: TransferResult | null;
  onClose: () => void;
  onOpenChangeComplete: (open: boolean) => void;
}) {
  return (
    <Dialog
      open={open}
      onOpenChange={(nextOpen) => {
        if (!nextOpen && result) onClose();
      }}
      onOpenChangeComplete={onOpenChangeComplete}
    >
      <DialogContent
        className="glassmorphism border-border/30 bg-popover/95 sm:max-w-md"
        showCloseButton={false}
      >
        <DialogHeader>
          <DialogTitle>{title}</DialogTitle>
        </DialogHeader>
        {result ? (
          <>
            <TransferResultPanel result={result} />
            <DialogFooter>
              <Button onClick={onClose}>Close</Button>
            </DialogFooter>
          </>
        ) : (
          progress && <TransferProgressPanel progress={progress} />
        )}
      </DialogContent>
    </Dialog>
  );
}
