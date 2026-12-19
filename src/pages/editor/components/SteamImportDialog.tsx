import { useQuery } from '@tanstack/react-query';
import { TriangleAlert } from 'lucide-react';
import { useEffect, useState } from 'react';
import { toast } from 'sonner';

import { PendingLabel } from '@/components/PendingLabel';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import {
  Dialog,
  DialogContent,
  DialogFooter,
  DialogHeader,
  DialogTitle
} from '@/components/ui/dialog';
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue
} from '@/components/ui/select';
import { api, dialogs, errorMessage } from '@/lib/api';
import { queryClient, refreshGameQueries } from '@/lib/query';
import type { SteamCandidate } from '@/types/models';

import {
  addSteamGames,
  canPick,
  initialSelections,
  pickedCandidates,
  type SteamSelection,
  type SteamSelections
} from '../steam-import';

const scanKey = ['steam', 'scan'] as const;

function fileName(path: string | null) {
  return path?.split(/[\\/]/u).pop() ?? 'No executable';
}

function SteamRow({
  candidate,
  selection,
  error,
  disabled,
  onChange
}: {
  candidate: SteamCandidate;
  selection: SteamSelection;
  error?: string;
  disabled: boolean;
  onChange: (next: Partial<SteamSelection>) => void;
}) {
  const pickable = canPick(candidate, selection);
  const checkboxId = `steam-app-${candidate.appId}`;
  const changeExecutable = async () => {
    const path = await dialogs.executable();
    if (typeof path === 'string')
      onChange({ executablePath: path, executableChanged: true });
  };
  return (
    <li className="flex flex-col gap-2 rounded-lg border border-border/40 p-3">
      <div className="flex items-center gap-3">
        <Checkbox
          id={checkboxId}
          aria-label={candidate.name}
          checked={selection.picked && pickable}
          disabled={disabled || !pickable}
          onCheckedChange={(picked) => onChange({ picked })}
        />
        <label
          htmlFor={checkboxId}
          className="min-w-0 flex-1 truncate font-medium"
        >
          {candidate.name}
        </label>
        {candidate.existing && <Badge variant="secondary">In Library</Badge>}
      </div>
      {!candidate.existing && (
        <div className="flex flex-wrap items-center gap-2 pl-7 text-sm text-muted-foreground">
          {candidate.vns.length > 1 ? (
            <Select
              value={selection.vndbId}
              disabled={disabled}
              onValueChange={(vndbId) => {
                if (vndbId) onChange({ vndbId });
              }}
            >
              <SelectTrigger aria-label="Visual novel" className="w-60">
                <SelectValue>
                  {
                    candidate.vns.find((vn) => vn.vndbId === selection.vndbId)
                      ?.title
                  }
                </SelectValue>
              </SelectTrigger>
              <SelectContent>
                {candidate.vns.map((vn) => (
                  <SelectItem key={vn.vndbId} value={vn.vndbId}>
                    {vn.title}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          ) : (
            <span className="truncate">{candidate.vns[0]?.title}</span>
          )}
          <span className="flex min-w-0 items-center gap-1 truncate font-mono text-xs">
            {candidate.executableUncertain && !selection.executableChanged && (
              <TriangleAlert
                aria-label="Executable needs checking"
                className="size-3.5 shrink-0 text-amber-500"
              />
            )}
            {fileName(selection.executablePath)}
          </span>
          <Button
            size="sm"
            variant="ghost"
            disabled={disabled}
            onClick={() => void changeExecutable()}
          >
            Change
          </Button>
        </div>
      )}
      {error && <p className="pl-7 text-sm text-destructive">{error}</p>}
    </li>
  );
}

export function SteamImportDialog({
  open,
  onOpenChange
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
}) {
  const scan = useQuery({
    queryKey: scanKey,
    queryFn: api.scanSteamLibrary,
    enabled: open,
    staleTime: 0,
    retry: false
  });
  const [selections, setSelections] = useState<SteamSelections>({});
  const [failures, setFailures] = useState<Record<number, string>>({});
  const [progress, setProgress] = useState<number | null>(null);
  const candidates = scan.data ?? [];
  const picked = pickedCandidates(candidates, selections);
  const adding = progress !== null;

  useEffect(() => {
    if (scan.data) {
      const fresh = initialSelections(scan.data);
      setSelections((current) =>
        Object.fromEntries(
          Object.entries(fresh).map(([appId, selection]) => [
            appId,
            current[Number(appId)] ?? selection
          ])
        )
      );
    }
  }, [scan.data]);

  const update = (appId: number, next: Partial<SteamSelection>) =>
    setSelections((current) => ({
      ...current,
      [appId]: { ...current[appId], ...next }
    }));

  const add = async () => {
    setFailures({});
    setProgress(0);
    const result = await addSteamGames(
      picked,
      selections,
      api.createGame,
      setProgress,
      errorMessage
    );
    setProgress(null);
    setFailures(result.failures);
    if (result.added.length > 0) {
      await refreshGameQueries();
      toast.success(
        result.added.length === 1
          ? `${result.added[0].title} was added.`
          : `${result.added.length} games were added.`
      );
    }
    await queryClient.invalidateQueries({ queryKey: scanKey });
    if (Object.keys(result.failures).length === 0) onOpenChange(false);
  };

  return (
    <Dialog
      open={open}
      onOpenChange={(next) => {
        if (!adding) onOpenChange(next);
      }}
    >
      <DialogContent className="border border-border/30 shadow-xl sm:max-w-2xl">
        <DialogHeader>
          <DialogTitle>Import from Steam</DialogTitle>
        </DialogHeader>
        {scan.isPending ? (
          <p className="text-sm text-muted-foreground">
            Scanning Steam libraries…
          </p>
        ) : scan.isError ? (
          <p className="text-sm text-destructive">{errorMessage(scan.error)}</p>
        ) : candidates.length === 0 ? (
          <p className="text-sm text-muted-foreground">
            No visual novels found in your Steam libraries.
          </p>
        ) : (
          <ul className="flex max-h-[60vh] flex-col gap-2 overflow-y-auto pr-1">
            {candidates.map((candidate) => {
              const selection = selections[candidate.appId];
              return (
                selection && (
                  <SteamRow
                    key={candidate.appId}
                    candidate={candidate}
                    selection={selection}
                    error={failures[candidate.appId]}
                    disabled={adding}
                    onChange={(next) => update(candidate.appId, next)}
                  />
                )
              );
            })}
          </ul>
        )}
        <DialogFooter>
          <Button
            variant="outline"
            disabled={adding}
            onClick={() => onOpenChange(false)}
          >
            Cancel
          </Button>
          <Button
            disabled={adding || picked.length === 0}
            onClick={() => void add()}
          >
            <PendingLabel pending={adding}>
              {adding
                ? `Adding ${Math.min(progress + 1, picked.length)} of ${picked.length}`
                : picked.length > 1
                  ? `Add ${picked.length} Games`
                  : 'Add Game'}
            </PendingLabel>
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
