import { getCurrentWindow } from '@tauri-apps/api/window';
import { Minus, Square, X } from 'lucide-react';
import { useEffect, type MouseEvent } from 'react';

import { Button } from '@/components/ui/button';
import { appIcon } from '@/lib/app-icon';

const appWindow = getCurrentWindow();

function useWindowFrame() {
  useEffect(() => {
    let disposed = false;
    let unlisten: (() => void) | undefined;
    const update = async () => {
      const [maximized, fullscreen] = await Promise.all([
        appWindow.isMaximized(),
        appWindow.isFullscreen()
      ]);
      if (!disposed)
        document
          .querySelector('#root')
          ?.classList.toggle('window-flush', maximized || fullscreen);
    };
    void update();
    void appWindow
      .onResized(() => void update())
      .then((value) => {
        if (disposed) value();
        else unlisten = value;
      });
    return () => {
      disposed = true;
      unlisten?.();
      document.querySelector('#root')?.classList.remove('window-flush');
    };
  }, []);
}

export function TitleBar({
  title = 'VNexus',
  closeLabel = 'Close to tray'
}: {
  title?: string;
  closeLabel?: string;
}) {
  useWindowFrame();
  const drag = (event: MouseEvent<HTMLElement>) => {
    if (event.button !== 0 || (event.target as Element).closest('button'))
      return;
    if (event.detail === 2) void appWindow.toggleMaximize();
    else void appWindow.startDragging();
  };

  return (
    <header
      className="drag glassmorphism relative z-100 flex h-9 shrink-0 items-center justify-between border-x-0 border-t-0 border-b-border/30 text-foreground select-none"
      role="toolbar"
      aria-label="Window controls"
      tabIndex={-1}
      onMouseDown={drag}
    >
      <div className="flex items-center px-4">
        <img
          src={appIcon}
          alt=""
          className="mr-2 size-4"
          width={16}
          height={16}
        />
        <span className="text-sm font-medium">{title}</span>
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
          aria-label={closeLabel}
        >
          <X className="size-4" />
        </button>
      </div>
    </header>
  );
}
