import { CircleX, Download, Loader2 } from 'lucide-react';
import { useId } from 'react';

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
import { formatBytes } from '@/lib/format';
import {
  dismissUpdate,
  installUpdate,
  LATEST_RELEASE_URL,
  openExternal,
  useUpdateStore
} from '@/lib/updates';
import type { TransferProgress } from '@/types/models';

function UpdateProgress({ progress }: { progress: TransferProgress }) {
  const labelId = useId();
  const installing = progress.phase === 'install';
  const known = !installing && progress.total > 0;
  const percentage = known
    ? Math.min(100, (progress.completed / progress.total) * 100)
    : null;
  return (
    <div className="space-y-3 rounded-lg border border-border/40 bg-background/30 p-4">
      <div className="flex items-center justify-between gap-4 text-sm">
        <span id={labelId} className="flex items-center gap-2">
          <Loader2 className="size-4 shrink-0 animate-spin text-primary motion-reduce:animate-none" />
          {installing ? 'Starting installer' : 'Downloading update'}
        </span>
        {percentage !== null && (
          <span className="text-muted-foreground tabular-nums">
            {Math.round(percentage)}%
          </span>
        )}
      </div>
      <Progress
        aria-labelledby={labelId}
        value={installing ? 100 : percentage}
      />
      {!installing && (
        <p className="text-xs text-muted-foreground tabular-nums">
          {formatBytes(progress.completed)}
          {known && ` of ${formatBytes(progress.total)}`}
        </p>
      )}
    </div>
  );
}

export function UpdateDialog() {
  const { open, update, progress, error } = useUpdateStore();
  const busy = progress !== null;
  return (
    <Dialog
      open={open}
      onOpenChange={(nextOpen) => {
        if (!nextOpen) dismissUpdate();
      }}
    >
      <DialogContent
        className="glassmorphism border-border/30 bg-popover/95 sm:max-w-md"
        showCloseButton={!busy}
      >
        <DialogHeader>
          <DialogTitle>
            {busy ? 'Updating VNexus' : 'Update Available'}
          </DialogTitle>
          <DialogDescription>
            {busy
              ? `Installing VNexus ${update?.version}. The app restarts when it finishes.`
              : `VNexus ${update?.version} is ready to install.`}
          </DialogDescription>
        </DialogHeader>
        {progress && <UpdateProgress progress={progress} />}
        {error && (
          <p
            role="alert"
            className="flex items-start gap-3 rounded-lg border border-destructive/30 bg-destructive/5 p-4"
          >
            <CircleX className="mt-0.5 size-5 shrink-0 text-destructive" />
            {error}
          </p>
        )}
        {!busy && (
          <DialogFooter>
            <Button variant="outline" onClick={dismissUpdate}>
              Later
            </Button>
            {update?.canInstall && !error ? (
              <Button onClick={() => void installUpdate(update.version)}>
                <Download />
                Install and Restart
              </Button>
            ) : (
              <Button onClick={() => openExternal(LATEST_RELEASE_URL)}>
                <Download />
                {error ? 'View Releases' : 'Download'}
              </Button>
            )}
          </DialogFooter>
        )}
      </DialogContent>
    </Dialog>
  );
}
