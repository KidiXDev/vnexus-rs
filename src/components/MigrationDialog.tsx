import { Modal } from '@/components/Modal';
import { PendingLabel } from '@/components/PendingLabel';
import { toast } from 'sonner';
import { Button } from '@/components/ui/button';
import { Progress, ProgressLabel } from '@/components/ui/progress';
import { api, errorMessage } from '@/lib/api';
import { refreshGameQueries } from '@/lib/query';
import { withMinimumDuration } from '@/lib/utils';
import { useModal } from '@/hooks/use-modal';
import type { LegacyMigrationPreview, TransferProgress } from '@/types/models';
import { HardDriveDownload } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
export function MigrationDialog({
  preview,
  onDone
}: {
  preview: LegacyMigrationPreview;
  onDone: () => void;
}) {
  const [busy, setBusy] = useState(false);
  const [progress, setProgress] = useState<TransferProgress | null>(null);
  const modal = useModal();
  const finishAfterClose = useRef(false);
  const { close, show } = modal;
  const open = preview.detected && !preview.completed && !preview.dismissed;
  useEffect(() => {
    if (open) show();
    else close();
  }, [close, open, show]);

  async function migrate(sourceDir?: string) {
    setBusy(true);
    try {
      const report = await withMinimumDuration(
        api.migrateLegacyLibrary(sourceDir, setProgress)
      );
      await refreshGameQueries();
      toast.success(
        `Migrated ${report.imported} game${report.imported === 1 ? '' : 's'}.`
      );
      if (report.warnings.length > 0)
        toast.info(
          `${report.warnings.length} migration warning${report.warnings.length === 1 ? '' : 's'} recorded.`
        );
      finishAfterClose.current = true;
      modal.close();
    } catch (error) {
      toast.error(errorMessage(error));
    } finally {
      setBusy(false);
      setProgress(null);
    }
  }

  async function dismiss(permanent: boolean) {
    await api.dismissLegacyPrompt(permanent);
    finishAfterClose.current = true;
    modal.close();
  }

  return (
    <Modal
      open={modal.open}
      title="Move your VNexus library"
      description="An Electron library was found. Migration copies it into the new, unencrypted Tauri library and leaves the original untouched."
      onClose={() => void dismiss(false)}
      onOpenChangeComplete={(nextOpen) => {
        modal.dialogProps.onOpenChangeComplete(nextOpen);
        if (!nextOpen && finishAfterClose.current) {
          finishAfterClose.current = false;
          onDone();
        }
      }}
      wide
    >
      <div className="flex items-center gap-3 rounded-lg border border-border/40 bg-background/30 p-4">
        <HardDriveDownload className="size-5 text-primary" />
        <span className="min-w-0 truncate text-sm">
          {preview.source ?? 'Default VNexus data folder'}
        </span>
      </div>
      {preview.gameCount !== null && (
        <p className="text-sm text-muted-foreground">
          About {preview.gameCount} games are ready to migrate.
        </p>
      )}
      {preview.error && (
        <p className="text-sm text-destructive">{preview.error}</p>
      )}
      {progress && (
        <Progress
          value={(progress.completed / Math.max(progress.total, 1)) * 100}
        >
          <ProgressLabel>{progress.phase}</ProgressLabel>
          <span className="ml-auto text-sm text-muted-foreground tabular-nums">
            {progress.completed} / {progress.total}
          </span>
        </Progress>
      )}
      <div className="flex flex-col-reverse gap-2 sm:flex-row sm:justify-end">
        <Button
          variant="ghost"
          onClick={() => void dismiss(true)}
          disabled={busy}
        >
          Don’t ask again
        </Button>
        <Button
          variant="outline"
          onClick={() => void dismiss(false)}
          disabled={busy}
        >
          Later
        </Button>
        <Button onClick={() => void migrate()} disabled={busy}>
          <PendingLabel pending={busy}>Migrate now</PendingLabel>
        </Button>
      </div>
    </Modal>
  );
}
