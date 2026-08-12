import { motion, useReducedMotion } from 'framer-motion';
import { Clock, User } from 'lucide-react';
import { memo } from 'react';
import { useNavigate } from 'react-router';
import { CoverImage } from '@/components/CoverImage';
import { usePageTransition } from '@/components/AppShell';
import { formatPlaytime } from '@/lib/format';
import { prepareGamePage } from '@/lib/query';
import type { GameListItem } from '@/types/models';
import { GameActions, type GameActionHandlers } from './GameActions';

export const GameCard = memo(function GameCard({
  game,
  handlers,
  eager,
  displayWidth,
  index
}: {
  game: GameListItem;
  handlers: GameActionHandlers;
  eager: boolean;
  displayWidth: number;
  index: number;
}) {
  const navigate = useNavigate();
  const coverPage = usePageTransition();
  const reducedMotion = useReducedMotion();
  return (
    <GameActions game={game} handlers={handlers}>
      <motion.button
        type="button"
        className="game-card group w-full cursor-pointer text-left will-change-transform"
        style={{ aspectRatio: '2/3' }}
        initial={reducedMotion ? false : { opacity: 0, scale: 0.9 }}
        animate={{ opacity: 1, scale: 1 }}
        transition={{
          duration: reducedMotion ? 0 : 0.3,
          delay: reducedMotion ? 0 : Math.min(index * 0.005, 0.1),
          ease: 'easeOut'
        }}
        whileTap={reducedMotion ? undefined : { scale: 0.98 }}
        onClick={() =>
          void coverPage()
            .then(() => prepareGamePage(game.id))
            .catch(() => {})
            .then(() => navigate(`/game/${game.id}`))
        }
        aria-label={`Open ${game.title}`}
      >
        <div className="glassmorphism relative h-full w-full overflow-hidden rounded-md border-border/20 transition-shadow duration-300 group-hover:shadow-lg group-hover:shadow-primary/20">
          <CoverImage
            title={game.title}
            cover320={game.cover320}
            cover640={game.cover640}
            eager={eager}
            displayWidth={displayWidth}
            className="h-full w-full object-cover transition-transform duration-300"
          />
          {game.running && (
            <div className="absolute top-2 right-2 z-10 flex items-center gap-1.5 rounded-full bg-black/70 px-2 py-1 backdrop-blur-sm">
              <i className="size-2 animate-pulse rounded-full bg-green-500" />
              <span className="text-xs font-medium text-white">Running</span>
            </div>
          )}
          <div className="absolute inset-0 flex items-end justify-start bg-linear-to-t from-black/90 via-black/40 to-transparent p-3 opacity-0 transition-opacity duration-200 group-hover:opacity-100 group-focus-within:opacity-100">
            <div className="text-start text-white">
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
      </motion.button>
    </GameActions>
  );
});
