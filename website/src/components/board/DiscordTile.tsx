import { Gamepad2 } from 'lucide-react';
import { useEffect, useState } from 'react';

import { Tile, Toggle } from './Tile';

const START_OFFSET_SECONDS = 47 * 60 + 12;

function formatElapsed(total: number) {
  const hours = Math.floor(total / 3600);
  const minutes = String(Math.floor((total % 3600) / 60)).padStart(2, '0');
  const seconds = String(total % 60).padStart(2, '0');
  return hours > 0 ? `${hours}:${minutes}:${seconds}` : `${minutes}:${seconds}`;
}

export function DiscordTile() {
  const [elapsed, setElapsed] = useState(START_OFFSET_SECONDS);
  const [showCover, setShowCover] = useState(true);
  const [sharing, setSharing] = useState(true);

  useEffect(() => {
    const timer = window.setInterval(() => setElapsed((seconds) => seconds + 1), 1000);
    return () => window.clearInterval(timer);
  }, []);

  return (
    <Tile
      row={2}
      className="lg:col-span-7"
      title="Flex on your friends"
      description="Discord Rich Presence shows what you're reading and for how long. Hide the cover or the whole game anytime."
      note="Preview of your Discord status. Per-game settings in the app."
    >
      <div className="flex flex-wrap gap-1.5">
        <Toggle pressed={sharing} onClick={() => setSharing((v) => !v)}>
          Share this game
        </Toggle>
        <Toggle pressed={showCover} onClick={() => setShowCover((v) => !v)}>
          Show cover
        </Toggle>
      </div>

      <div className="mt-4 rounded-lg bg-[oklch(20%_0.012_265)] p-4 text-white" aria-live="polite">
        <div className="flex items-center gap-3 border-b border-white/10 pb-3">
          <span className="flex size-10 items-center justify-center rounded-full bg-[oklch(55%_0.2_285)] text-sm font-bold">
            Y
          </span>
          <div className="min-w-0">
            <p className="truncate text-sm font-semibold">You</p>
            <p className="truncate text-xs text-white/60">
              {sharing ? 'Playing VNexus' : 'Online'}
            </p>
          </div>
        </div>

        {sharing ? (
          <div key={String(showCover)} className="swap-in mt-3 flex items-center gap-3.5">
            <div className="relative shrink-0">
              {showCover ? (
                <img src="/images/dc5-cover.webp" alt="" width={60} height={88} className="h-[88px] w-[60px] rounded-md object-cover" />
              ) : (
                <img src="/images/icon.webp" alt="" width={72} height={72} className="size-[72px] rounded-xl" />
              )}
              {showCover ? (
                <img
                  src="/images/icon-32.png"
                  alt=""
                  width={22}
                  height={22}
                  className="absolute -right-1.5 -bottom-1.5 size-[22px] rounded-full ring-3 ring-[oklch(20%_0.012_265)]"
                />
              ) : null}
            </div>
            <div className="min-w-0 text-sm">
              <p className="text-xs font-semibold text-white/60">Playing a game</p>
              <p className="mt-1 font-semibold">VNexus</p>
              <p className="truncate text-white/80">Playing D.C.5 ~Da Capo 5~</p>
              <p className="tabular text-white/60">{formatElapsed(elapsed)} elapsed</p>
            </div>
          </div>
        ) : (
          <p className="swap-in mt-3 flex items-center gap-2 text-sm text-white/60">
            <Gamepad2 className="size-4" aria-hidden="true" />
            This game stays private.
          </p>
        )}
      </div>
    </Tile>
  );
}
