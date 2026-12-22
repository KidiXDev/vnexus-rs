import { Camera, Minus, Square, X } from 'lucide-react';
import { useState } from 'react';

import { TRANSLATOR_SAMPLES } from '../../data/site-data';
import { Tile } from './Tile';

const LINE = TRANSLATOR_SAMPLES[0];

function GamePicture({ className }: { className: string }) {
  return (
    <div
      aria-hidden="true"
      className={`bg-[url('/images/scene-backdrop.jpg')] bg-cover bg-[position:70%_50%] ${className}`}
    />
  );
}

export function ScreenshotTile() {
  const [taken, setTaken] = useState(0);

  return (
    <Tile
      row={3}
      className="lg:col-span-4"
      title="Screenshots of only the game"
      description="One shortcut saves the picture. The overlay and window borders stay out of it."
      note="For games not launched through Steam, which has its own screenshots. You can change the shortcut."
    >
      <div className="relative overflow-hidden rounded-lg border border-border-strong text-white">
        <div className="flex items-center justify-between bg-panel-raised px-3 py-1.5 text-xs text-muted-foreground">
          D.C.5 ~Da Capo 5~
          <span aria-hidden="true" className="flex gap-2.5">
            <Minus className="size-3" />
            <Square className="size-3" />
            <X className="size-3" />
          </span>
        </div>
        <div className="relative">
          <GamePicture className="h-40" />
          <p className="absolute inset-x-3 bottom-3 rounded-md border border-white/15 bg-[oklch(12%_0.02_260/88%)] p-2.5 text-xs leading-relaxed">
            <span className="font-semibold">[{LINE.speakerEn}]</span> {LINE.llmTranslation}
          </p>
          {taken > 0 ? <span key={taken} aria-hidden="true" className="shutter pointer-events-none absolute inset-0 bg-white" /> : null}
        </div>
      </div>

      <button
        type="button"
        onClick={() => setTaken((count) => count + 1)}
        className="mt-4 inline-flex items-center justify-center gap-2 rounded-lg border border-border-strong px-4 py-2 text-sm font-semibold text-foreground transition-colors hover:bg-panel-raised"
      >
        <Camera className="size-4" aria-hidden="true" />
        Take screenshot
        <kbd className="rounded border border-border-strong px-1.5 text-xs font-medium text-muted-foreground">Shift+F11</kbd>
      </button>

      <div className="mt-4 min-h-14" aria-live="polite">
        {taken > 0 ? (
          <div key={taken} className="swap-in flex items-center gap-3">
            <GamePicture className="h-14 w-25 shrink-0 rounded-md" />
            <div className="min-w-0 text-xs text-muted-foreground">
              <p className="text-sm font-medium text-foreground">
                <span className="tabular">{taken}</span> saved
              </p>
              <p className="font-mono break-words">Pictures\VNexus\D.C.5 ~Da Capo 5~</p>
            </div>
          </div>
        ) : null}
      </div>
    </Tile>
  );
}
