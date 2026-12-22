import { Archive, CircleCheck } from 'lucide-react';
import { useEffect, useState } from 'react';

import { Tile } from './Tile';

const STAGES = [
  { until: 25, label: 'Library and tags' },
  { until: 80, label: 'Covers' },
  { until: 100, label: 'Playtime history' },
] as const;

export function BackupTile() {
  const [progress, setProgress] = useState<number | null>(null);

  useEffect(() => {
    if (progress === null || progress >= 100) return;
    const timer = window.setTimeout(() => setProgress((value) => Math.min((value ?? 0) + 4, 100)), 60);
    return () => window.clearTimeout(timer);
  }, [progress]);

  const stage = STAGES.find((item) => (progress ?? 0) < item.until) ?? STAGES[STAGES.length - 1];
  const done = progress === 100;

  return (
    <Tile
      row={3}
      className="md:col-span-2 lg:col-span-4"
      title="Take your library anywhere"
      description="Export covers, tags, and playtime into one .vnxpkg file. Import it on any PC."
    >
      <div className="rounded-lg bg-panel-raised p-4">
        <div className="flex items-center justify-between gap-3 text-sm">
          <span className="font-mono text-foreground">vnexus-library.vnxpkg</span>
          <span className="tabular text-xs text-muted-foreground">{progress ?? 0}%</span>
        </div>
        <div
          role="progressbar"
          aria-label="Export progress"
          aria-valuemin={0}
          aria-valuemax={100}
          aria-valuenow={progress ?? 0}
          className="mt-3 h-1.5 overflow-hidden rounded-full bg-border"
        >
          <div
            className="h-full rounded-full bg-primary transition-[width] duration-150 ease-out"
            style={{ width: `${progress ?? 0}%` }}
          />
        </div>
        <p className="mt-2.5 flex items-center gap-1.5 text-xs text-muted-foreground" aria-live="polite">
          {done ? (
            <>
              <CircleCheck className="size-3.5 text-success" aria-hidden="true" />
              Ready to import anywhere
            </>
          ) : progress === null ? (
            'Not exported yet'
          ) : (
            `Packing ${stage.label.toLowerCase()}…`
          )}
        </p>
      </div>

      <button
        type="button"
        onClick={() => setProgress(0)}
        disabled={progress !== null && !done}
        className="mt-4 inline-flex items-center justify-center gap-2 rounded-lg border border-border-strong px-4 py-2 text-sm font-semibold text-foreground transition-colors hover:bg-panel-raised disabled:cursor-progress disabled:opacity-60"
      >
        <Archive className="size-4" aria-hidden="true" />
        {done ? 'Export again' : 'Export library'}
      </button>
    </Tile>
  );
}
