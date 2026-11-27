import { listen } from '@tauri-apps/api/event';
import type { ReactNode } from 'react';

import { ConfirmProvider } from '@/components/ConfirmProvider';
import { ErrorBoundary } from '@/components/ErrorBoundary';
import { TitleBar } from '@/components/TitleBar';
import { Toaster } from '@/components/ui/sonner';
import { TooltipProvider } from '@/components/ui/tooltip';
import { useTauriEvent } from '@/hooks/use-tauri-event';

declare global {
  interface Window {
    __VNX_VIEW__?: unknown;
  }
}

export function readWindowView<T>(fallback: T): T {
  return (window.__VNX_VIEW__ as T | undefined) ?? fallback;
}

function onWindowView<T>(handler: (view: T) => void) {
  return listen<T>('window-view', ({ payload }) => handler(payload));
}

export function useWindowViewEvents<T>(onView: (view: T) => void) {
  useTauriEvent<T>(onWindowView, onView);
}

export function ToolWindow({
  title,
  header,
  children
}: {
  title: string;
  header?: ReactNode;
  children: ReactNode;
}) {
  return (
    <TooltipProvider>
      <ConfirmProvider>
        <div className="flex h-full flex-col bg-background text-foreground select-none">
          <TitleBar title={title} closeLabel="Close" />
          {header && (
            <div className="glassmorphism shrink-0 border-x-0 border-t-0 border-b-border/30 px-8 py-3 shadow-none">
              {header}
            </div>
          )}
          <main className="min-h-0 flex-1 overflow-auto bg-linear-to-br from-background to-secondary/20">
            <ErrorBoundary>{children}</ErrorBoundary>
          </main>
          <Toaster position="top-right" offset={{ top: 48, right: 16 }} />
        </div>
      </ConfirmProvider>
    </TooltipProvider>
  );
}
