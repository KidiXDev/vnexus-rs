import { ChevronLeft, Play } from 'lucide-react';
import { type MouseEvent, type ReactNode, useState } from 'react';

import { SAMPLE_SHELF, TRANSLATOR_SAMPLES } from '../data/site-data';
import { Segmented } from './board/Tile';

type Panel = 'none' | 'walkthrough' | 'translation' | 'controller';

const PANELS = [
  { value: 'none', label: 'Video' },
  { value: 'walkthrough', label: 'Walkthrough' },
  { value: 'translation', label: 'Translation' },
  { value: 'controller', label: 'Controller' },
] as const;

const CHOICES = ['Go up to the rooftop', 'Help the student council', 'Walk home together'] as const;

const BINDINGS = ['Left Click', 'Right Click', 'Space', 'Enter', 'Ctrl', 'Scroll Up', 'Page Down', 'Screenshot', 'None'] as const;

const BUTTONS = [
  { name: 'A', binding: 'Left Click' },
  { name: 'B', binding: 'Right Click' },
  { name: 'X', binding: 'Space' },
  { name: 'Y', binding: 'Enter' },
  { name: 'LB', binding: 'Scroll Up' },
  { name: 'RB', binding: 'Ctrl' },
  { name: 'RT', binding: 'None' },
] as const;

const [NOW_PLAYING, ...SHELF] = SAMPLE_SHELF;

function SidePanel({ open, children }: { open: boolean; children: ReactNode }) {
  return (
    <div hidden={!open} className="swap-in w-1/2 shrink-0 sm:w-2/5 overflow-y-auto rounded-xl bg-panel p-3 text-xs leading-relaxed sm:p-4 sm:text-sm">
      {children}
    </div>
  );
}

function PhoneLibrary({ onPlay }: { onPlay: () => void }) {
  return (
    <div className="swap-in flex-1 overflow-y-auto rounded-xl bg-background p-3 sm:p-4">
      <div className="flex items-center gap-3 rounded-lg bg-panel-raised p-2.5">
        <img src="/images/dc5-cover.webp" alt="" width={44} height={66} className="h-16 w-11 shrink-0 rounded-md object-cover" />
        <div className="min-w-0 flex-1">
          <p className="truncate text-sm font-semibold">{NOW_PLAYING.title}</p>
          <p className="truncate text-xs text-muted-foreground">
            {NOW_PLAYING.developer} · {NOW_PLAYING.hours}h
          </p>
        </div>
        <button
          type="button"
          onClick={onPlay}
          className="inline-flex shrink-0 items-center gap-1.5 rounded-lg bg-primary px-3 py-2 text-sm font-semibold text-primary-foreground transition-[filter] hover:brightness-110"
        >
          <Play className="size-3.5" aria-hidden="true" />
          Play
        </button>
      </div>
      <ul className="mt-2 divide-y divide-border">
        {SHELF.map((game) => (
          <li key={game.title} className="flex items-baseline justify-between gap-3 px-2.5 py-2 text-xs">
            <span className="truncate font-medium">{game.title}</span>
            <span className="tabular shrink-0 text-muted-foreground">{game.hours}h</span>
          </li>
        ))}
      </ul>
    </div>
  );
}

export function PhoneDemo() {
  const [streaming, setStreaming] = useState(true);
  const [panel, setPanel] = useState<Panel>('walkthrough');
  const [lineIndex, setLineIndex] = useState(0);
  const [tap, setTap] = useState<{ id: number; x: number; y: number } | null>(null);

  const line = TRANSLATOR_SAMPLES[lineIndex];

  const openPanel = (next: Panel) => {
    setPanel(next);
    setStreaming(true);
  };

  const advance = (event: MouseEvent<HTMLButtonElement>) => {
    const box = event.currentTarget.getBoundingClientRect();
    const fromKeyboard = event.detail === 0;
    setTap((current) => ({
      id: (current?.id ?? 0) + 1,
      x: fromKeyboard ? box.width / 2 : event.clientX - box.left,
      y: fromKeyboard ? box.height / 2 : event.clientY - box.top,
    }));
    setLineIndex((index) => (index + 1) % TRANSLATOR_SAMPLES.length);
  };

  return (
    <div>
      <div className="flex h-64 gap-2 rounded-[1.75rem] border border-border-strong bg-black p-2.5 text-white shadow-[var(--shadow)] sm:h-88 sm:p-3">
        {streaming ? (
          <>
            <div className="relative min-w-0 flex-1 overflow-hidden rounded-xl">
              <button
                type="button"
                onClick={advance}
                aria-label="Tap the game to read the next line"
                className="absolute inset-0 overflow-hidden rounded-xl text-left"
              >
                <span aria-hidden="true" className="absolute inset-0 bg-[url('/images/scene-backdrop.jpg')] bg-cover bg-[position:70%_50%]" />
                <span className="absolute inset-x-2 bottom-2 rounded-lg bg-[oklch(12%_0.02_260/82%)] p-2.5 sm:inset-x-3 sm:bottom-3 sm:p-4">
                  <span lang="ja" className="block text-xs font-semibold text-white/70">{line.speakerJp}</span>
                  <span key={line.id} lang="ja" className="swap-in mt-1 block text-xs leading-relaxed sm:text-[15px]" aria-live="polite">
                    {line.original}
                  </span>
                </span>
                {tap ? (
                  <span
                    key={tap.id}
                    aria-hidden="true"
                    className="tap-ring absolute size-10 rounded-full border-2 border-white/80 bg-white/20"
                    style={{ left: tap.x - 20, top: tap.y - 20 }}
                  />
                ) : null}
              </button>
              <button
                type="button"
                onClick={() => setStreaming(false)}
                className="absolute top-2 left-2 inline-flex items-center gap-1 rounded-lg bg-[oklch(12%_0.02_260/82%)] py-1.5 pr-2.5 pl-1.5 text-xs font-medium hover:bg-[oklch(12%_0.02_260)] sm:top-3 sm:left-3"
              >
                <ChevronLeft className="size-3.5" aria-hidden="true" />
                Library
              </button>
            </div>

            <SidePanel open={panel === 'walkthrough'}>
              <ul className="space-y-2.5">
                {CHOICES.map((choice) => (
                  <li key={choice}>
                    <label className="flex cursor-pointer items-start gap-2">
                      <input type="checkbox" className="peer mt-0.5 size-3.5 shrink-0 accent-[var(--primary)] sm:size-4" />
                      <span className="peer-checked:text-muted-foreground peer-checked:line-through">{choice}</span>
                    </label>
                  </li>
                ))}
              </ul>
            </SidePanel>
            <SidePanel open={panel === 'translation'}>
              <p key={line.id} className="swap-in" aria-live="polite">
                <span className="font-semibold">[{line.speakerEn}]</span> {line.llmTranslation}
              </p>
            </SidePanel>
            <SidePanel open={panel === 'controller'}>
              <ul className="space-y-1.5">
                {BUTTONS.map((button) => (
                  <li key={button.name}>
                    <label className="flex items-center justify-between gap-2">
                      <span className="font-semibold">{button.name}</span>
                      <select
                        defaultValue={button.binding}
                        className="w-25 shrink-0 rounded-md border border-border-strong bg-background px-1.5 py-1 text-xs text-foreground sm:w-32"
                      >
                        {BINDINGS.map((binding) => (
                          <option key={binding}>{binding}</option>
                        ))}
                      </select>
                    </label>
                  </li>
                ))}
              </ul>
            </SidePanel>
          </>
        ) : (
          <PhoneLibrary onPlay={() => setStreaming(true)} />
        )}
      </div>

      <div className="mt-4 flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
        <div className="shrink-0">
          <Segmented label="Beside the video" options={PANELS} value={panel} onChange={openPanel} />
        </div>
        <p className="text-xs text-muted-foreground sm:text-right">Demo with sample lines and choices.</p>
      </div>
    </div>
  );
}
