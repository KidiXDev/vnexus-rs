import { ChartColumn, House, Languages, Plus, Settings } from 'lucide-react';
import { useLocation, useNavigate } from 'react-router';

import { Button } from '@/components/ui/button';
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger
} from '@/components/ui/tooltip';
import { appIcon } from '@/lib/app-icon';
import { cn } from '@/lib/utils';

const links = [
  { to: '/', label: 'Home', icon: House },
  { to: '/stats', label: 'Statistics', icon: ChartColumn },
  { to: '/translator', label: 'Translator', icon: Languages },
  { to: '/add', label: 'Add Game', icon: Plus },
  { to: '/settings', label: 'Settings', icon: Settings }
];

const LINK_PITCH = 60;

function activeIndex(pathname: string) {
  if (pathname.startsWith('/game/')) return 0;
  return links.findIndex(({ to }) => to === pathname);
}

export function Sidebar() {
  const location = useLocation();
  const navigate = useNavigate();
  const current = activeIndex(location.pathname);
  return (
    <aside className="glassmorphism flex h-full w-20 shrink-0 flex-col items-center space-y-4 border-y-0 border-l-0 border-r-border/30 py-4">
      <img
        src={appIcon}
        alt="VNexus"
        className="size-12"
        width={48}
        height={48}
      />
      <div className="h-px w-10 bg-border/50" />
      <nav
        className="relative flex flex-1 flex-col space-y-3"
        aria-label="Main navigation"
      >
        <span
          aria-hidden="true"
          className={cn(
            'gradient-accent pointer-events-none absolute top-0 left-0 size-12 rounded-xl shadow-lg shadow-primary/25 transition-[translate,opacity] duration-300 ease-[cubic-bezier(0.22,1,0.36,1)] motion-reduce:transition-none',
            current < 0 && 'opacity-0'
          )}
          style={{ translate: `0 ${Math.max(current, 0) * LINK_PITCH}px` }}
        />
        {links.map(({ to, label, icon: Icon }, index) => {
          const active = index === current;
          return (
            <Tooltip key={to}>
              <TooltipTrigger
                render={
                  <Button
                    variant="ghost"
                    size="icon"
                    aria-label={label}
                    aria-current={active ? 'page' : undefined}
                    onClick={() => {
                      if (location.pathname !== to) navigate(to);
                    }}
                    className={cn(
                      'relative size-12 rounded-xl transition-colors duration-200',
                      active
                        ? 'text-white hover:bg-transparent hover:text-white'
                        : 'hover:bg-accent hover:text-accent-foreground'
                    )}
                  />
                }
              >
                <Icon className="size-4.5" />
              </TooltipTrigger>
              <TooltipContent side="right">{label}</TooltipContent>
            </Tooltip>
          );
        })}
      </nav>
    </aside>
  );
}
