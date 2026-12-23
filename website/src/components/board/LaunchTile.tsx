import { Play, Square } from 'lucide-react';
import { useEffect, useState } from 'react';

import { Segmented, Tile } from './Tile';

type Locale = 'system' | 'japanese';

const LOCALES = [
  { value: 'system', label: 'System locale' },
  { value: 'japanese', label: 'Japanese' },
] as const;

function launchLog(locale: Locale, args: string) {
  return [
    `Launching DC5.exe${args ? ` ${args}` : ''}`,
    ...(locale === 'japanese' ? ['Through Locale Emulator (ja-JP)'] : []),
    'Tracking the whole process tree',
    'Discord Rich Presence updated',
    'Playtime checkpoint every 60 s',
  ];
}

export function LaunchTile() {
  const [locale, setLocale] = useState<Locale>('japanese');
  const [args, setArgs] = useState('');
  const [log, setLog] = useState<readonly string[] | null>(null);
  const [visible, setVisible] = useState(0);

  useEffect(() => {
    if (!log || visible >= log.length) return;
    const timer = window.setTimeout(() => setVisible((count) => count + 1), 420);
    return () => window.clearTimeout(timer);
  }, [log, visible]);

  const running = log !== null;

  const toggleRun = () => {
    if (running) {
      setLog(null);
      setVisible(0);
      return;
    }
    setLog(launchLog(locale, args.trim()));
    setVisible(1);
  };

  return (
    <Tile
      row={3}
      className="lg:col-span-4"
      title="Launch in Japanese"
      description="Run games in the Japanese locale without touching Windows settings."
      note="Locale Emulator downloads on first use and is checksum-verified."
    >
      <div className="flex items-center gap-3">
        <img src="/images/dc5-cover.webp" alt="" width={38} height={58} className="h-[58px] w-[38px] shrink-0 rounded-md object-cover shadow-sm" />
        <div className="min-w-0">
          <p className="truncate text-sm font-semibold text-foreground">D.C.5 ~Da Capo 5~</p>
          <p className="text-xs text-muted-foreground">CIRCUS · 2023</p>
        </div>
      </div>

      <div className="mt-4 flex flex-col gap-2.5">
        <Segmented label="Locale" options={LOCALES} value={locale} onChange={setLocale} />
        <label className="flex items-center gap-2 rounded-lg border border-border-strong bg-background px-3 py-2 text-sm focus-within:border-primary">
          <span className="shrink-0 text-xs text-muted-foreground">Arguments</span>
          <input
            value={args}
            onChange={(event) => setArgs(event.target.value)}
            disabled={running}
            placeholder="-windowed"
            className="min-w-0 flex-1 bg-transparent font-mono text-sm text-foreground outline-none disabled:opacity-60"
          />
        </label>
      </div>

      <button
        type="button"
        onClick={toggleRun}
        className={`mt-3 inline-flex items-center justify-center gap-2 rounded-lg px-4 py-2 text-sm font-semibold transition-[filter,background-color] ${
          running ? 'bg-panel-raised text-foreground hover:brightness-110' : 'bg-primary text-primary-foreground hover:brightness-110'
        }`}
      >
        {running ? <Square className="size-3.5" aria-hidden="true" /> : <Play className="size-4" aria-hidden="true" />}
        {running ? 'Stop' : 'Play game'}
      </button>

      {log ? (
        <ol className="mt-3 space-y-1 font-mono text-xs text-muted-foreground" aria-live="polite">
          {log.slice(0, visible).map((entry) => (
            <li key={entry} className="swap-in flex gap-2">
              <span className="text-success" aria-hidden="true">›</span>
              {entry}
            </li>
          ))}
        </ol>
      ) : null}
    </Tile>
  );
}
