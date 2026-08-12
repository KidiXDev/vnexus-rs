import { Edit, FolderOpen, Heart, Trash2 } from 'lucide-react';
import type { ReactElement } from 'react';
import { useNavigate } from 'react-router';
import {
  ContextMenu,
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuSeparator,
  ContextMenuTrigger
} from '@/components/ui/context-menu';
import type { GameListItem } from '@/types/models';

export interface GameActionHandlers {
  favorite: (game: GameListItem) => void;
  openFolder: (game: GameListItem) => void;
  remove: (game: GameListItem) => void;
}

export function GameActions({
  game,
  handlers,
  children
}: {
  game: GameListItem;
  handlers: GameActionHandlers;
  children: ReactElement;
}) {
  const navigate = useNavigate();
  return (
    <ContextMenu>
      <ContextMenuTrigger render={children} />
      <ContextMenuContent className="glassmorphism border-border/30">
        <ContextMenuItem onClick={() => navigate(`/game/${game.id}/edit`)}>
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
          <Heart className={game.favorite ? 'fill-current text-red-500' : ''} />
          {game.favorite ? 'Remove from Favorites' : 'Add to Favorites'}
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
    </ContextMenu>
  );
}
