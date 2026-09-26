import { memo } from 'react';
import { CoverImage } from '@/components/CoverImage';
import { Badge } from '@/components/ui/badge';
import { formatDate, formatPlaytime } from '@/lib/format';
import { cn, staggerStyle } from '@/lib/utils';
import type { GameListItem } from '@/types/models';
import type { GameActionHandlers } from './GameActions';

export const GameListRow = memo(function GameListRow({
  game,
  handlers,
  eager,
  intro
}: {
  game: GameListItem;
  handlers: GameActionHandlers;
  eager: boolean;
  intro: number | null;
}) {
  return (
    <button
      type="button"
      data-game-id={game.id}
      className={cn(
        'game-list-row group h-32 w-full cursor-pointer rounded-xl border border-border/30 bg-card p-4 text-left transition-colors duration-150 hover:border-primary/30',
        intro !== null && 'stagger-in'
      )}
      style={staggerStyle(intro ?? 0)}
      onClick={() => handlers.open(game)}
      aria-label={`Open ${game.title}`}
    >
      <div className="flex items-center gap-4">
        <div className="relative h-24 w-16 shrink-0 overflow-hidden rounded-lg">
          <CoverImage
            title={game.title}
            cover320={game.cover320}
            cover640={game.cover640}
            eager={eager}
            displayWidth={64}
            className="h-full w-full object-cover transition-transform duration-300 ease-out group-hover:scale-110"
          />
          {game.running && (
            <i className="absolute top-1 right-1 size-3 animate-pulse rounded-full bg-green-500" />
          )}
        </div>
        <div className="min-w-0 flex-1">
          <div className="mb-1 flex items-center gap-2">
            <h3 className="truncate text-lg font-semibold transition-colors group-hover:text-primary">
              {game.title}
            </h3>
            {game.running && (
              <Badge
                variant="secondary"
                className="border-green-500/30 bg-green-500/20 px-2 py-0.5 text-xs text-green-300"
              >
                Running
              </Badge>
            )}
          </div>
          <p className="truncate text-sm text-muted-foreground">
            {game.developer || 'Unknown developer'}
          </p>
          <div className="mt-2 flex min-w-0 gap-1 overflow-hidden whitespace-nowrap">
            {game.tags.slice(0, 3).map((tag) => (
              <Badge
                key={tag}
                variant="secondary"
                className="rounded-full px-2 py-0.5 text-xs"
              >
                {tag}
              </Badge>
            ))}
            {game.tags.length > 3 && (
              <Badge
                variant="outline"
                className="rounded-full px-2 py-0.5 text-xs"
              >
                +{game.tags.length - 3}
              </Badge>
            )}
          </div>
        </div>
        <div className="shrink-0 text-right text-sm text-muted-foreground">
          <div>{formatPlaytime(game.playtimeSeconds)}</div>
          <div className="mt-1 text-xs">
            {game.lastPlayedAt ? formatDate(game.lastPlayedAt) : 'Never Played'}
          </div>
        </div>
      </div>
    </button>
  );
});
