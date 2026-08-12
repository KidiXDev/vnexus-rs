import {
  Dialog,
  DialogContent,
  DialogHeader,
  DialogTitle
} from '@/components/ui/dialog';
import { Progress } from '@/components/ui/progress';
import type { TransferProgress } from '@/types/models';

export function TransferProgressDialog({
  open,
  title,
  progress,
  onOpenChangeComplete
}: {
  open: boolean;
  title: string;
  progress: TransferProgress | null;
  onOpenChangeComplete: (open: boolean) => void;
}) {
  const percentage = progress
    ? Math.min(
        100,
        Math.max(0, (progress.completed / Math.max(progress.total, 1)) * 100)
      )
    : 0;

  return (
    <Dialog open={open} onOpenChangeComplete={onOpenChangeComplete}>
      <DialogContent
        className="glassmorphism border-border/30 bg-popover/95 sm:max-w-md"
        showCloseButton={false}
      >
        <DialogHeader>
          <DialogTitle>{title}</DialogTitle>
        </DialogHeader>
        {progress && (
          <div className="space-y-4">
            <div className="space-y-2">
              <Progress value={percentage} className="w-full" />
              <p className="text-center text-sm text-muted-foreground tabular-nums">
                {Math.round(percentage)}% complete
              </p>
            </div>
            <div className="text-center text-sm text-muted-foreground">
              {progress.phase} · {progress.completed} / {progress.total}
            </div>
          </div>
        )}
      </DialogContent>
    </Dialog>
  );
}
