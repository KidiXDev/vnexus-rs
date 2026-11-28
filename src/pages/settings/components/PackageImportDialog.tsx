import { PackageOpen } from 'lucide-react';
import { useEffect, useState } from 'react';

import { PendingLabel } from '@/components/PendingLabel';
import { Button } from '@/components/ui/button';
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle
} from '@/components/ui/dialog';
import {
  Field,
  FieldContent,
  FieldDescription,
  FieldLabel,
  FieldLegend,
  FieldSet,
  FieldTitle
} from '@/components/ui/field';
import { RadioGroup, RadioGroupItem } from '@/components/ui/radio-group';
import type {
  ConflictPolicy,
  PackagePreview,
  TransferProgress
} from '@/types/models';

import {
  TransferProgressPanel,
  TransferResultPanel,
  TransferWarnings,
  type TransferResult
} from './TransferProgressDialog';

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
        <strong className="tabular-nums">
          {preview.gameCount} {preview.gameCount === 1 ? 'game' : 'games'}
        </strong>
        <span className="text-sm text-muted-foreground tabular-nums">
          Package version {preview.version} · {preview.conflictCount} UUID{' '}
          {preview.conflictCount === 1 ? 'conflict' : 'conflicts'}
        </span>
      </div>
    </div>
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
    <FieldSet disabled={busy}>
      <FieldLegend variant="label">When a UUID already exists</FieldLegend>
      <RadioGroup
        value={policy}
        disabled={busy}
        onValueChange={(value) => onChange(value as ConflictPolicy)}
      >
        {conflictOptions.map((option) => (
          <FieldLabel key={option.value} htmlFor={`conflict-${option.value}`}>
            <Field orientation="horizontal">
              <RadioGroupItem
                id={`conflict-${option.value}`}
                value={option.value}
              />
              <FieldContent>
                <FieldTitle>{option.title}</FieldTitle>
                <FieldDescription>{option.description}</FieldDescription>
              </FieldContent>
            </Field>
          </FieldLabel>
        ))}
      </RadioGroup>
    </FieldSet>
  );
}

export function PackageImportDialog({
  open,
  preview,
  progress,
  result,
  busy,
  onImport,
  onClose,
  onOpenChangeComplete
}: {
  open: boolean;
  preview: PackagePreview | null;
  progress: TransferProgress | null;
  result: TransferResult | null;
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
        {result?.status === 'success' ? (
          <>
            <TransferResultPanel result={result} />
            <DialogFooter>
              <Button onClick={onClose}>Done</Button>
            </DialogFooter>
          </>
        ) : (
          <>
            {preview && <TransferWarnings warnings={preview.warnings} />}
            <ConflictOptions policy={policy} busy={busy} onChange={setPolicy} />
            {result ? (
              <TransferResultPanel result={result} />
            ) : (
              progress && <TransferProgressPanel progress={progress} />
            )}
            <DialogFooter>
              <Button variant="outline" onClick={onClose} disabled={busy}>
                Cancel
              </Button>
              <Button
                onClick={() => onImport(policy)}
                disabled={busy || !preview}
              >
                <PendingLabel pending={busy}>
                  {result ? 'Try Again' : 'Import Package'}
                </PendingLabel>
              </Button>
            </DialogFooter>
          </>
        )}
      </DialogContent>
    </Dialog>
  );
}
