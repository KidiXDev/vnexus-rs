import { Clock, User } from 'lucide-react';
import { memo, type PointerEvent } from 'react';

import { CoverImage } from '@/components/CoverImage';
import { SteamBadge } from '@/components/SteamBadge';
import { formatPlaytime } from '@/lib/format';
import { cn, staggerStyle } from '@/lib/utils';
import type { GameListItem } from '@/types/models';

import type { GameActionHandlers } from './GameActions';

function press(event: PointerEvent<HTMLElement>) {
  event.currentTarget.toggleAttribute('data-pressed', event.button === 0);
}

function release(event: PointerEvent<HTMLElement>) {
  delete event.currentTarget.dataset.pressed;
}

export const GameCard = memo(function GameCard({
  game,
  handlers,
  eager,
  displayWidth,
  intro
}: {
  game: GameListItem;
  handlers: GameActionHandlers;
  eager: boolean;
  displayWidth: number;
  intro: number | null;
}) {
  return (
    <button
      type="button"
      data-game-id={game.id}
      className={cn(
        'game-card group w-full cursor-pointer rounded-md text-left transition-shadow duration-200 hover:shadow-md',
        intro !== null && 'stagger-in'
      )}
      style={{ aspectRatio: '2/3', ...staggerStyle(intro ?? 0) }}
      onClick={() => handlers.open(game)}
      onPointerDown={press}
      onPointerUp={release}
      onPointerLeave={release}
      onPointerCancel={release}
      aria-label={`Open ${game.title}`}
    >
      <div className="relative h-full w-full rounded-md bg-card mask-[linear-gradient(#000,#000)] transition-[scale] duration-200 ease-out [clip-path:inset(0_round_var(--radius-md))] group-data-pressed:scale-[0.98] group-data-pressed:duration-100 after:pointer-events-none after:absolute after:inset-0 after:z-20 after:rounded-[inherit] after:border after:border-border/30 after:transition-opacity after:duration-200 group-hover:after:opacity-0 group-focus-visible:after:opacity-0">
        <CoverImage
          title={game.title}
          cover320={game.cover320}
          cover640={game.cover640}
          eager={eager}
          displayWidth={displayWidth}
          className="h-full w-full object-cover"
        />
        {game.steam && <SteamBadge className="absolute top-2 left-2 z-10" />}
        {game.running && (
          <div className="absolute top-2 right-2 z-10 flex items-center gap-1.5 rounded-full bg-black/80 px-2 py-1">
            <i className="size-2 animate-pulse rounded-full bg-green-500" />
            <span className="text-xs font-medium text-white">Running</span>
          </div>
        )}
        <div className="absolute inset-0 flex items-end justify-start bg-linear-to-t from-black/90 via-black/40 to-transparent p-3 opacity-0 transition-opacity duration-200 group-hover:opacity-100 group-focus-visible:opacity-100">
          <div className="translate-y-2 text-start text-white transition-transform duration-300 ease-out group-hover:translate-y-0 group-focus-visible:translate-y-0">
            <h3 className="mb-1 line-clamp-2 text-sm font-semibold">
              {game.title}
            </h3>
            <div className="space-y-0.5 text-xs text-foreground">
              <div className="flex items-center gap-1">
                <User className="size-3" />
                <span className="truncate">
                  {game.developer || 'Unknown developer'}
                </span>
              </div>
              <div className="flex items-center gap-1">
                <Clock className="size-3" />
                <span>{formatPlaytime(game.playtimeSeconds)}</span>
              </div>
            </div>
          </div>
        </div>
      </div>
    </button>
  );
});
