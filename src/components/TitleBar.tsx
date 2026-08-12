import { getCurrentWindow } from '@tauri-apps/api/window';
import { Minus, Square, X } from 'lucide-react';
import type { MouseEvent } from 'react';
import appIcon from '@/assets/vnexus.png';
import { RemoteImage } from '@/components/RemoteImage';
import { Button } from '@/components/ui/button';

const appWindow = getCurrentWindow();

export function TitleBar() {
  const drag = (event: MouseEvent<HTMLElement>) => {
    if (event.button !== 0 || (event.target as Element).closest('button'))
      return;
    if (event.detail === 2) void appWindow.toggleMaximize();
    else void appWindow.startDragging();
  };

  return (
    <header
      className="drag glassmorphism relative z-100 flex h-9 shrink-0 select-none items-center justify-between border-x-0 border-t-0 border-b-border/30 text-foreground"
      role="toolbar"
      aria-label="Window controls"
      tabIndex={-1}
      onMouseDown={drag}
    >
      <div className="flex items-center px-4">
        <RemoteImage
          src={appIcon}
          alt=""
          className="mr-2 size-4"
          imageClassName="size-4"
        />
        <span className="text-sm font-medium">VNexus</span>
      </div>
      <div className="no-drag flex h-full items-center">
        <Button
          variant="ghost"
          className="h-9 w-10 rounded-none p-0"
          onClick={() => void appWindow.minimize()}
          aria-label="Minimize"
        >
          <Minus className="size-4" />
        </Button>
        <Button
          variant="ghost"
          className="h-9 w-10 rounded-none p-0"
          onClick={() => void appWindow.toggleMaximize()}
          aria-label="Maximize or restore"
        >
          <Square className="size-3.5" />
        </Button>
        <button
          className="flex h-9 w-10 items-center justify-center transition-colors hover:bg-destructive focus-visible:outline-none"
          onClick={() => void appWindow.close()}
          aria-label="Close to tray"
        >
          <X className="size-4" />
        </button>
      </div>
    </header>
  );
}
