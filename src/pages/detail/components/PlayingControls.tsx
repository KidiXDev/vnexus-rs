import { Square } from 'lucide-react';
import { useEffect, useState } from 'react';

import { PendingLabel } from '@/components/PendingLabel';
import { Button } from '@/components/ui/button';
import { formatSessionDuration } from '@/lib/format';

function useElapsedSeconds(startedAt: number) {
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    const interval = window.setInterval(() => setNow(Date.now()), 1_000);
    return () => window.clearInterval(interval);
  }, []);
  return Math.floor(now / 1000) - startedAt;
}

export function PlayingControls({
  startedAt,
  stopping,
  onStop
}: {
  startedAt: number;
  stopping: boolean;
  onStop: () => void;
}) {
  const elapsed = useElapsedSeconds(startedAt);
  return (
    <div className="flex h-10 items-stretch overflow-hidden rounded-md border border-primary/30 bg-card shadow-lg backdrop-blur-md">
      <output className="flex items-center gap-2.5 bg-accent pr-4 pl-3.5 text-sm font-medium text-accent-foreground">
        <span className="relative flex size-2.5">
          <span className="absolute inline-flex size-full animate-ping rounded-full bg-primary opacity-75 motion-reduce:animate-none" />
          <span className="relative inline-flex size-2.5 rounded-full bg-primary" />
        </span>
        Playing
        <span className="text-accent-foreground/70 tabular-nums">
          {formatSessionDuration(elapsed)}
        </span>
      </output>
      <Button
        variant="ghost"
        size="lg"
        className="h-auto rounded-none border-l-primary/30 px-3.5 text-foreground hover:bg-destructive hover:text-destructive-foreground"
        disabled={stopping}
        onClick={onStop}
      >
        <PendingLabel pending={stopping}>
          <Square className="fill-current" /> Stop
        </PendingLabel>
      </Button>
    </div>
  );
}
