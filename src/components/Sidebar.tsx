import { Home, Plus, Settings } from 'lucide-react';
import { useLocation, useNavigate } from 'react-router';
import appIcon from '@/assets/vnexus.png';
import { RemoteImage } from '@/components/RemoteImage';
import { Button } from '@/components/ui/button';
import {
  Tooltip,
  TooltipContent,
  TooltipProvider,
  TooltipTrigger
} from '@/components/ui/tooltip';
import { cn } from '@/lib/utils';

const links = [
  { to: '/', label: 'Home', icon: Home },
  { to: '/add', label: 'Add Game', icon: Plus },
  { to: '/settings', label: 'Settings', icon: Settings }
];

export function Sidebar() {
  const location = useLocation();
  const navigate = useNavigate();
  return (
    <TooltipProvider>
      <aside className="glassmorphism flex h-full w-20 shrink-0 flex-col items-center space-y-4 border-y-0 border-l-0 border-r-border/30 py-4">
        <RemoteImage
          src={appIcon}
          alt="VNexus"
          className="size-12"
          imageClassName="size-12"
        />
        <div className="h-px w-10 bg-border/50" />
        <nav
          className="flex flex-1 flex-col space-y-3"
          aria-label="Main navigation"
        >
          {links.map(({ to, label, icon: Icon }) => {
            const active =
              to === '/'
                ? location.pathname === '/' ||
                  location.pathname.startsWith('/game/')
                : location.pathname === to;
            return (
              <Tooltip key={to}>
                <TooltipTrigger
                  render={
                    <Button
                      variant="ghost"
                      size="icon"
                      aria-label={label}
                      onClick={() => navigate(to)}
                      className={cn(
                        'size-12 rounded-xl transition-all duration-200',
                        active
                          ? 'gradient-accent text-white shadow-lg hover:text-white'
                          : 'hover:bg-accent hover:text-accent-foreground'
                      )}
                    />
                  }
                >
                  <Icon className="size-5" />
                </TooltipTrigger>
                <TooltipContent
                  side="right"
                  className="glassmorphism border-border/30 text-card-foreground"
                >
                  {label}
                </TooltipContent>
              </Tooltip>
            );
          })}
        </nav>
      </aside>
    </TooltipProvider>
  );
}
