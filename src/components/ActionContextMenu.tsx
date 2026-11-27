import type { LucideIcon } from 'lucide-react';
import { Fragment, type ReactNode } from 'react';

import {
  ContextMenu,
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuSeparator,
  ContextMenuTrigger
} from '@/components/ui/context-menu';

export interface MenuAction {
  label: string;
  icon?: LucideIcon;
  onSelect: () => void;
  destructive?: boolean;
  disabled?: boolean;
  separated?: boolean;
}

export function ActionContextMenu({
  actions,
  className,
  children
}: {
  actions: MenuAction[];
  className?: string;
  children: ReactNode;
}) {
  return (
    <ContextMenu>
      <ContextMenuTrigger className={className}>{children}</ContextMenuTrigger>
      <ContextMenuContent className="glassmorphism border-border/30">
        {actions.map(
          ({
            label,
            icon: Icon,
            onSelect,
            destructive,
            disabled,
            separated
          }) => (
            <Fragment key={label}>
              {separated && <ContextMenuSeparator />}
              <ContextMenuItem
                variant={destructive ? 'destructive' : 'default'}
                disabled={disabled}
                onClick={onSelect}
              >
                {Icon && <Icon />}
                {label}
              </ContextMenuItem>
            </Fragment>
          )
        )}
      </ContextMenuContent>
    </ContextMenu>
  );
}
