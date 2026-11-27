import { useState } from 'react';

import { useConfirm } from '@/components/ConfirmProvider';
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle
} from '@/components/ui/dialog';
import type { VndbSearchItem } from '@/types/models';

import { VndbSearch } from './VndbSearch';

function DialogSearch({
  initialQuery,
  onSelect
}: {
  initialQuery: string | null;
  onSelect: (item: VndbSearchItem) => void;
}) {
  const [query, setQuery] = useState(() => {
    const clean = initialQuery?.trim() ?? '';
    return clean.length >= 2 ? clean : '';
  });
  return (
    <VndbSearch
      key={query}
      query={query}
      onSearch={setQuery}
      onSelect={onSelect}
      resultsClassName="-mr-4 max-h-[60vh] min-h-64 overflow-y-auto pr-4"
      empty={
        <p className="py-14 text-center text-sm text-muted-foreground">
          Search by title to find the visual novel on VNDB.
        </p>
      }
    />
  );
}

export function VndbSearchDialog({
  open,
  onOpenChange,
  onOpenChangeComplete,
  initialQuery,
  onSelect
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onOpenChangeComplete: (open: boolean) => void;
  initialQuery: string | null;
  onSelect: (item: VndbSearchItem) => void;
}) {
  const confirm = useConfirm();

  async function choose(item: VndbSearchItem) {
    const confirmed = await confirm({
      title: 'Link to VNDB',
      description:
        'Selecting this visual novel will overwrite the current game data and lock it to VNDB. This cannot be undone.',
      confirmLabel: 'Link',
      destructive: false
    });
    if (!confirmed) return;
    onSelect(item);
    onOpenChange(false);
  }

  return (
    <Dialog
      open={open}
      onOpenChange={onOpenChange}
      onOpenChangeComplete={onOpenChangeComplete}
    >
      <DialogContent className="gap-6 bg-background p-6 sm:max-w-4xl">
        <DialogHeader>
          <DialogTitle className="text-lg font-semibold">
            Find on VNDB
          </DialogTitle>
          <DialogDescription>
            Pick the matching visual novel to fill in its details and cover.
          </DialogDescription>
        </DialogHeader>
        <DialogSearch
          initialQuery={initialQuery}
          onSelect={(item) => void choose(item)}
        />
      </DialogContent>
    </Dialog>
  );
}
