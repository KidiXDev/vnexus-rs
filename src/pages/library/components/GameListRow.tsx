import { motion, useReducedMotion } from 'framer-motion';
import { memo } from 'react';
import { useNavigate } from 'react-router';
import { CoverImage } from '@/components/CoverImage';
import { usePageTransition } from '@/components/AppShell';
import { Badge } from '@/components/ui/badge';
import { formatDate, formatPlaytime } from '@/lib/format';
import { prepareGamePage } from '@/lib/query';
import type { GameListItem } from '@/types/models';
import { GameActions, type GameActionHandlers } from './GameActions';

export const GameListRow = memo(function GameListRow({
  game,
  handlers,
  eager,
  index
}: {
  game: GameListItem;
  handlers: GameActionHandlers;
  eager: boolean;
  index: number;
}) {
  const navigate = useNavigate();
  const coverPage = usePageTransition();
  const reducedMotion = useReducedMotion();
  return (
    <GameActions game={game} handlers={handlers}>
      <motion.button
        type="button"
        className="game-list-row glassmorphism group w-full cursor-pointer rounded-xl border-border/20 p-4 text-left transition-all duration-200 hover:border-primary/30"
        initial={reducedMotion ? false : { opacity: 0, x: -20 }}
        animate={{ opacity: 1, x: 0 }}
        transition={{
          duration: reducedMotion ? 0 : 0.3,
          delay: reducedMotion ? 0 : Math.min(index * 0.005, 0.1),
          ease: 'easeOut'
        }}
        whileTap={reducedMotion ? undefined : { scale: 0.99 }}
        onClick={() =>
          void coverPage()
            .then(() => prepareGamePage(game.id))
            .catch(() => {})
            .then(() => navigate(`/game/${game.id}`))
        }
      >
        <div className="flex items-center gap-4">
          <div className="relative h-24 w-16 shrink-0 overflow-hidden rounded-lg">
            <CoverImage
              title={game.title}
              cover320={game.cover320}
              cover640={game.cover640}
              eager={eager}
              displayWidth={64}
              className="h-full w-full object-cover"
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
            <div className="mt-2 flex flex-wrap gap-1">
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
              {game.lastPlayedAt
                ? formatDate(game.lastPlayedAt)
                : 'Never Played'}
            </div>
          </div>
        </div>
      </motion.button>
    </GameActions>
  );
});
