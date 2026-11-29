import { useQuery } from '@tanstack/react-query';
import {
  createContext,
  Suspense,
  useContext,
  useEffect,
  useRef,
  useState
} from 'react';

import { ErrorBoundary } from '@/components/ErrorBoundary';
import { Sidebar } from '@/components/Sidebar';
import { TitleBar } from '@/components/TitleBar';
import { Toaster } from '@/components/ui/sonner';
import { UpdateDialog } from '@/components/UpdateDialog';
import { usePageTransitions } from '@/hooks/use-page-transitions';
import { bootstrapQueryOptions } from '@/lib/query';

const PageTransitionContext = createContext<() => Promise<void>>(() =>
  Promise.resolve()
);

export function usePageTransition() {
  return useContext(PageTransitionContext);
}

function FpsCounter() {
  const [fps, setFps] = useState(0);

  useEffect(() => {
    let frames = 0;
    let started = performance.now();
    let animationFrame = 0;
    const measure = (now: number) => {
      frames += 1;
      const elapsed = now - started;
      if (elapsed >= 1_000) {
        setFps(Math.round((frames * 1_000) / elapsed));
        frames = 0;
        started = now;
      }
      animationFrame = requestAnimationFrame(measure);
    };
    animationFrame = requestAnimationFrame(measure);
    return () => cancelAnimationFrame(animationFrame);
  }, []);

  return (
    <output
      className="pointer-events-none fixed right-3 bottom-3 z-300 rounded-md border border-border/40 bg-background/85 px-2 py-1 font-mono text-[11px] text-muted-foreground tabular-nums shadow-sm backdrop-blur-sm"
      aria-label="Frames per second"
    >
      {fps} FPS
    </output>
  );
}

export function AppShell() {
  const { data: showFpsCounter } = useQuery({
    ...bootstrapQueryOptions,
    select: (bootstrap) => bootstrap.config.showFpsCounter
  });
  const { data: closeToTray = true } = useQuery({
    ...bootstrapQueryOptions,
    select: (bootstrap) => bootstrap.config.closeToTray
  });
  const overlay = useRef<HTMLDivElement>(null);
  const viewport = useRef<HTMLElement>(null);
  const { content, shownPath, blocking, coverPage } =
    usePageTransitions(overlay);

  useEffect(
    () => viewport.current?.focus({ preventScroll: true }),
    [shownPath]
  );

  return (
    <PageTransitionContext.Provider value={coverPage}>
      <div className="flex h-full flex-col bg-background text-foreground select-none">
        <TitleBar closeLabel={closeToTray ? 'Close to tray' : 'Exit'} />
        <div className="relative isolate flex min-h-0 flex-1 overflow-hidden">
          <Sidebar />
          <main
            ref={viewport}
            className="relative isolate min-w-0 flex-1 overflow-auto bg-linear-to-br from-background to-secondary/20 outline-none"
            tabIndex={-1}
          >
            <div className="h-full">
              <ErrorBoundary resetKey={shownPath}>
                <Suspense fallback={null}>{content}</Suspense>
              </ErrorBoundary>
            </div>
          </main>
          <div
            ref={overlay}
            data-testid="page-transition"
            className={`absolute inset-y-0 right-0 left-20 z-10 bg-black opacity-0 ${blocking ? 'pointer-events-auto' : 'pointer-events-none'}`}
            aria-hidden="true"
          />
        </div>
        <Toaster position="top-right" offset={{ top: 48, right: 16 }} />
        <UpdateDialog />
        {showFpsCounter && <FpsCounter />}
      </div>
    </PageTransitionContext.Provider>
  );
}
