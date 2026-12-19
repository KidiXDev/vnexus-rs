import { Edit, Eye, EyeOff, FolderOpen, Heart, Trash2 } from 'lucide-react';
import { useMemo, useState, type ReactNode } from 'react';

import {
  ContextMenu,
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuSeparator,
  ContextMenuTrigger
} from '@/components/ui/context-menu';
import type { GameListItem } from '@/types/models';

export interface GameActionHandlers {
  open: (game: GameListItem) => void;
  favorite: (game: GameListItem) => void;
  toggleHidden: (game: GameListItem) => void;
  openFolder: (game: GameListItem) => void;
  remove: (game: GameListItem) => void;
  edit: (game: GameListItem) => void;
}

export function GameContextMenu({
  games,
  handlers,
  className,
  children
}: {
  games: GameListItem[];
  handlers: GameActionHandlers;
  className?: string;
  children: ReactNode;
}) {
  const [gameId, setGameId] = useState<string | null>(null);
  const [openedWithGridRightClick, setOpenedWithGridRightClick] =
    useState(false);
  const game = useMemo(
    () => (gameId ? games.find((item) => item.id === gameId) : undefined),
    [gameId, games]
  );

  return (
    <ContextMenu>
      <ContextMenuTrigger
        className={className}
        onContextMenuCapture={(event) => {
          const target = event.target as HTMLElement;
          const card = target.closest<HTMLElement>('[data-game-id]');
          const id = card?.dataset.gameId;
          if (!card || !id) {
            event.stopPropagation();
            return;
          }
          setOpenedWithGridRightClick(
            event.button === 2 && card.classList.contains('game-card')
          );
          setGameId(id);
        }}
      >
        {children}
      </ContextMenuTrigger>
      {game && (
        <ContextMenuContent
          className="glassmorphism border-border/30"
          finalFocus={openedWithGridRightClick ? false : undefined}
        >
          <ContextMenuItem onClick={() => handlers.edit(game)}>
            <Edit />
            Edit
          </ContextMenuItem>
          <ContextMenuItem
            disabled={!game.executableConfigured}
            onClick={() => handlers.openFolder(game)}
          >
            <FolderOpen />
            Open Game Folder
          </ContextMenuItem>
          <ContextMenuItem onClick={() => handlers.favorite(game)}>
            <Heart
              className={game.favorite ? 'fill-current text-red-500' : ''}
            />
            {game.favorite ? 'Remove from Favorites' : 'Add to Favorites'}
          </ContextMenuItem>
          <ContextMenuItem onClick={() => handlers.toggleHidden(game)}>
            {game.hidden ? <Eye /> : <EyeOff />}
            {game.hidden ? 'Unhide Game' : 'Hide Game'}
          </ContextMenuItem>
          <ContextMenuSeparator />
          <ContextMenuItem
            variant="destructive"
            onClick={() => handlers.remove(game)}
          >
            <Trash2 />
            Delete
          </ContextMenuItem>
        </ContextMenuContent>
      )}
    </ContextMenu>
  );
}
