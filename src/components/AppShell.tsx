import {
  createContext,
  startTransition,
  Suspense,
  useCallback,
  useContext,
  useEffect,
  useRef,
  useState
} from 'react';
import { useLocation, useOutlet } from 'react-router';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { Sidebar } from '@/components/Sidebar';
import { TitleBar } from '@/components/TitleBar';
import { Toaster } from '@/components/ui/sonner';
import { preloadRoute } from '@/lib/routes';

const PageTransitionContext = createContext<() => Promise<void>>(() =>
  Promise.resolve()
);
const appWindow = getCurrentWindow();

export function usePageTransition() {
  return useContext(PageTransitionContext);
}

function useReducedMotion() {
  const [reduced, setReduced] = useState(
    () => window.matchMedia('(prefers-reduced-motion: reduce)').matches
  );
  useEffect(() => {
    const media = window.matchMedia('(prefers-reduced-motion: reduce)');
    const update = () => setReduced(media.matches);
    media.addEventListener('change', update);
    return () => media.removeEventListener('change', update);
  }, []);
  return reduced;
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
  const location = useLocation();
  const outlet = useOutlet();
  const pendingOutlet = useRef(outlet);
  const previousPath = useRef(location.pathname);
  const pendingRoute = useRef<Promise<unknown>>(Promise.resolve());
  const [displayedOutlet, setDisplayedOutlet] = useState(outlet);
  const [covered, setCovered] = useState(false);
  const [blocking, setBlocking] = useState(false);
  const coveredRef = useRef(false);
  const coverWaiter = useRef<(() => void) | null>(null);
  const viewport = useRef<HTMLElement>(null);
  const reducedMotion = useReducedMotion();
  pendingOutlet.current = outlet;

  const revealPending = useCallback(async () => {
    await pendingRoute.current.catch(() => null);
    startTransition(() => setDisplayedOutlet(pendingOutlet.current));
  }, []);

  useEffect(() => {
    if (!coveredRef.current) return;
    requestAnimationFrame(() => requestAnimationFrame(() => setCovered(false)));
  }, [displayedOutlet]);

  const coverPage = useCallback(() => {
    if (reducedMotion || coveredRef.current) return Promise.resolve();
    coveredRef.current = true;
    setBlocking(true);
    setCovered(true);
    return new Promise<void>((resolve) => {
      coverWaiter.current = resolve;
    });
  }, [reducedMotion]);

  useEffect(() => {
    if (previousPath.current === location.pathname) return;
    previousPath.current = location.pathname;
    pendingRoute.current = preloadRoute(location.pathname);
    if (reducedMotion || coveredRef.current) void revealPending();
    else {
      coveredRef.current = true;
      setBlocking(true);
      setCovered(true);
    }
  }, [location.pathname, reducedMotion, revealPending]);

  useEffect(
    () => viewport.current?.focus({ preventScroll: true }),
    [location.pathname]
  );

  return (
    <PageTransitionContext.Provider value={coverPage}>
      <div className="flex h-full flex-col bg-background text-foreground select-none">
        <TitleBar />
        <div className="relative flex min-h-0 flex-1 overflow-hidden">
          <Sidebar />
          <main
            ref={viewport}
            className="relative min-w-0 flex-1 overflow-auto bg-linear-to-br from-background to-secondary/20 outline-none"
            tabIndex={-1}
          >
            <div className="h-full">
              <Suspense fallback={null}>{displayedOutlet}</Suspense>
            </div>
          </main>
          <div
            data-testid="page-transition"
            className={`absolute inset-y-0 right-0 left-20 z-9999 bg-black transition-opacity duration-300 ease-in-out ${blocking ? 'pointer-events-auto' : 'pointer-events-none'} ${covered ? 'opacity-100' : 'opacity-0'}`}
            aria-hidden="true"
            onTransitionEnd={(event) => {
              if (event.propertyName !== 'opacity') return;
              if (!covered) {
                coveredRef.current = false;
                setBlocking(false);
                return;
              }
              if (coverWaiter.current) {
                const resolve = coverWaiter.current;
                coverWaiter.current = null;
                resolve();
                return;
              }
              void revealPending();
            }}
          />
        </div>
        <Toaster
          position="bottom-right"
          offset={{ right: 16, bottom: 48 }}
          closeButton
        />
        <FpsCounter />
      </div>
    </PageTransitionContext.Provider>
  );
}
