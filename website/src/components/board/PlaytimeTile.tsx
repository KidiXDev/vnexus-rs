import { useEffect, useRef, useState } from 'react';

import { Tile, Toggle } from './Tile';

const IDLE_AFTER_MS = 6000;
const START_SECONDS = 45 * 3600 + 12 * 60 + 8;

type Status = 'counting' | 'idle' | 'hidden';

function formatClock(total: number) {
  const hours = Math.floor(total / 3600);
  const minutes = Math.floor((total % 3600) / 60);
  const seconds = total % 60;
  return `${hours}:${String(minutes).padStart(2, '0')}:${String(seconds).padStart(2, '0')}`;
}

const STATUS_TEXT: Record<Status, string> = {
  counting: 'Counting',
  idle: 'Idle, not counted',
  hidden: 'Tab hidden, paused',
};

export function PlaytimeTile() {
  const [played, setPlayed] = useState(START_SECONDS);
  const [excluded, setExcluded] = useState(0);
  const [status, setStatus] = useState<Status>('counting');
  const [idleDetection, setIdleDetection] = useState(true);
  const lastInput = useRef(0);

  useEffect(() => {
    lastInput.current = Date.now();
    const markInput = () => {
      lastInput.current = Date.now();
    };
    const events = ['pointermove', 'keydown', 'scroll', 'touchstart'] as const;
    events.forEach((name) => window.addEventListener(name, markInput, { passive: true }));

    const timer = window.setInterval(() => {
      if (document.hidden) {
        setStatus('hidden');
        return;
      }
      if (idleDetection && Date.now() - lastInput.current > IDLE_AFTER_MS) {
        setStatus('idle');
        setExcluded((seconds) => seconds + 1);
        return;
      }
      setStatus('counting');
      setPlayed((seconds) => seconds + 1);
    }, 1000);

    return () => {
      window.clearInterval(timer);
      events.forEach((name) => window.removeEventListener(name, markInput));
    };
  }, [idleDetection]);

  return (
    <Tile
      row={2}
      className="lg:col-span-5"
      title="Playtime that stays honest"
      description="Games started through launchers still count. Idle time doesn't."
      note="Demo: idle after 6 seconds without input. The app uses 5 minutes."
    >
      <div className="rounded-lg bg-panel-raised p-4">
        <p className="text-xs font-medium text-muted-foreground">D.C.5 ~Da Capo 5~ · total</p>
        <p className="tabular mt-1 text-4xl font-bold tracking-tight text-foreground" aria-label={`Total playtime ${formatClock(played)}`}>
          {formatClock(played)}
        </p>
        <p className="mt-2 flex items-center gap-2 text-sm">
          <span
            aria-hidden="true"
            className={`size-2 rounded-full ${status === 'counting' ? 'bg-success' : 'bg-warning'}`}
          />
          <span className={status === 'counting' ? 'text-foreground' : 'text-warning'}>
            {STATUS_TEXT[status]}
          </span>
        </p>
      </div>
      <div className="mt-4 flex items-center justify-between gap-3">
        <Toggle pressed={idleDetection} onClick={() => setIdleDetection((v) => !v)}>
          Idle detection
        </Toggle>
        <span className="tabular text-xs text-muted-foreground">{excluded}s left out</span>
      </div>
    </Tile>
  );
}
