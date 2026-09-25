import { PendingLabel } from '@/components/PendingLabel';
import { AlertTriangle, PackageOpen } from 'lucide-react';
import { useEffect, useState } from 'react';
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
import type {
  ConflictPolicy,
  PackagePreview,
  TransferProgress,
  TransferWarning
} from '@/types/models';

const conflictOptions: Array<{
  value: ConflictPolicy;
  title: string;
  description: string;
}> = [
  {
    value: 'keepExisting',
    title: 'Keep existing',
    description: 'Skip matching UUIDs. Safest default.'
  },
  {
    value: 'replace',
    title: 'Replace',
    description: 'Overwrite matching records and managed covers.'
  },
  {
    value: 'importAsCopy',
    title: 'Import as copies',
    description: 'Create new UUIDs for matching records.'
  }
];

function PackageSummary({ preview }: { preview: PackagePreview }) {
  return (
    <div className="flex items-center gap-3 rounded-lg border border-border/40 bg-background/30 p-4">
      <PackageOpen className="size-5 shrink-0 text-primary" />
      <div className="flex min-w-0 flex-col">
        <strong>{preview.gameCount} games</strong>
        <span className="text-sm text-muted-foreground">
          Package version {preview.version} · {preview.conflictCount} UUID
          conflicts
        </span>
      </div>
    </div>
  );
}

function PackageWarnings({ warnings }: { warnings: TransferWarning[] }) {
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

function ConflictOptions({
  policy,
  busy,
  onChange
}: {
  policy: ConflictPolicy;
  busy: boolean;
  onChange: (policy: ConflictPolicy) => void;
}) {
  return (
    <fieldset className="space-y-2" disabled={busy}>
      <legend className="mb-2 text-sm font-medium">
        When a UUID already exists
      </legend>
      {conflictOptions.map((option) => (
        <label
          key={option.value}
          aria-label={option.title}
          className="flex items-start gap-3 rounded-lg border border-border/40 bg-background/20 p-3 transition-colors hover:bg-accent/40 has-checked:border-primary/50 has-checked:bg-primary/5"
        >
          <input
            type="radio"
            name="package-conflict-policy"
            value={option.value}
            checked={policy === option.value}
            onChange={() => onChange(option.value)}
            className="mt-0.5 size-4 accent-primary"
          />
          <span className="flex flex-col gap-0.5">
            <strong className="text-sm font-medium">{option.title}</strong>
            <small className="text-sm text-muted-foreground">
              {option.description}
            </small>
          </span>
        </label>
      ))}
    </fieldset>
  );
}

function ImportProgress({ progress }: { progress: TransferProgress | null }) {
  if (!progress) return null;
  const percentage = Math.min(
    100,
    Math.max(0, (progress.completed / Math.max(progress.total, 1)) * 100)
  );
  return (
    <div className="space-y-2">
      <div className="flex justify-between gap-4 text-sm">
        <span>{progress.phase}</span>
        <span className="text-muted-foreground tabular-nums">
          {progress.completed} / {progress.total}
        </span>
      </div>
      <Progress value={percentage} />
    </div>
  );
}

export function PackageImportDialog({
  open,
  preview,
  progress,
  busy,
  onImport,
  onClose,
  onOpenChangeComplete
}: {
  open: boolean;
  preview: PackagePreview | null;
  progress: TransferProgress | null;
  busy: boolean;
  onImport: (policy: ConflictPolicy) => void;
  onClose: () => void;
  onOpenChangeComplete: (open: boolean) => void;
}) {
  const [policy, setPolicy] = useState<ConflictPolicy>('keepExisting');
  useEffect(() => {
    if (preview) setPolicy('keepExisting');
  }, [preview]);
  return (
    <Dialog
      open={open}
      onOpenChange={(nextOpen) => {
        if (!nextOpen && !busy) onClose();
      }}
      onOpenChangeComplete={onOpenChangeComplete}
    >
      <DialogContent className="glassmorphism border-border/30 bg-popover/95 sm:max-w-lg">
        <DialogHeader>
          <DialogTitle>Import VNexus Package</DialogTitle>
          <DialogDescription>
            Review conflicts before changing the library.
          </DialogDescription>
        </DialogHeader>
        {preview && <PackageSummary preview={preview} />}
        {preview && <PackageWarnings warnings={preview.warnings} />}
        <ConflictOptions policy={policy} busy={busy} onChange={setPolicy} />
        <ImportProgress progress={progress} />
        <DialogFooter>
          <Button variant="outline" onClick={onClose} disabled={busy}>
            Cancel
          </Button>
          <Button onClick={() => onImport(policy)} disabled={busy || !preview}>
            <PendingLabel pending={busy}>Import Package</PendingLabel>
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
