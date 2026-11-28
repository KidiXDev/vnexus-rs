import { PendingLabel } from '@/components/PendingLabel';
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle
} from '@/components/ui/alert-dialog';
import { Button } from '@/components/ui/button';

export function ConfirmDialog({
  open,
  title,
  description,
  confirmLabel = 'Confirm',
  destructive = false,
  busy = false,
  onConfirm,
  onClose,
  onOpenChangeComplete
}: {
  open: boolean;
  title: string;
  description: string;
  confirmLabel?: string;
  destructive?: boolean;
  busy?: boolean;
  onConfirm: () => void;
  onClose: () => void;
  onOpenChangeComplete?: (open: boolean) => void;
}) {
  return (
    <AlertDialog
      open={open}
      onOpenChange={(value) => {
        if (!value) onClose();
      }}
      onOpenChangeComplete={onOpenChangeComplete}
    >
      <AlertDialogContent className="glassmorphism border-border/30 bg-popover/95">
        <AlertDialogHeader>
          <AlertDialogTitle>{title}</AlertDialogTitle>
          <AlertDialogDescription>{description}</AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel
            render={<Button variant="outline" disabled={busy} />}
          >
            Cancel
          </AlertDialogCancel>
          <AlertDialogAction
            render={
              <Button
                variant={destructive ? 'destructive' : 'default'}
                disabled={busy}
                onClick={onConfirm}
              />
            }
          >
            <PendingLabel pending={busy}>{confirmLabel}</PendingLabel>
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
