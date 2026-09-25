import {
  createContext,
  Suspense,
  useContext,
  useEffect,
  useRef,
  useState
} from 'react';
import { useQuery } from '@tanstack/react-query';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { Sidebar } from '@/components/Sidebar';
import { TitleBar } from '@/components/TitleBar';
import { Toaster } from '@/components/ui/sonner';
import { usePageTransitions } from '@/hooks/use-page-transitions';
import { bootstrapQueryOptions } from '@/lib/query';

const PageTransitionContext = createContext<() => Promise<void>>(() =>
  Promise.resolve()
);
const appWindow = getCurrentWindow();

export function usePageTransition() {
  return useContext(PageTransitionContext);
}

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
  useWindowFrame();
  const { data: showFpsCounter } = useQuery({
    ...bootstrapQueryOptions,
    select: (bootstrap) => bootstrap.config.showFpsCounter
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
        <TitleBar />
        <div className="relative isolate flex min-h-0 flex-1 overflow-hidden">
          <Sidebar />
          <main
            ref={viewport}
            className="relative isolate min-w-0 flex-1 overflow-auto bg-linear-to-br from-background to-secondary/20 outline-none"
            tabIndex={-1}
          >
            <div className="h-full">
              <Suspense fallback={null}>{content}</Suspense>
            </div>
          </main>
          <div
            ref={overlay}
            data-testid="page-transition"
            className={`absolute inset-y-0 right-0 left-20 z-10 bg-black opacity-0 ${blocking ? 'pointer-events-auto' : 'pointer-events-none'}`}
            aria-hidden="true"
          />
        </div>
        <Toaster position="bottom-right" offset={{ right: 16, bottom: 48 }} />
        {showFpsCounter && <FpsCounter />}
      </div>
    </PageTransitionContext.Provider>
  );
}
