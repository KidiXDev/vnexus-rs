import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useRef,
  useState
} from 'react';
import { useLocation, useOutlet } from 'react-router';
import { Notices } from '@/components/Notices';
import { Sidebar } from '@/components/Sidebar';
import { TitleBar } from '@/components/TitleBar';

const PageTransitionContext = createContext<() => Promise<void>>(() =>
  Promise.resolve()
);

export function usePageTransition() {
  return useContext(PageTransitionContext);
}

function useReducedMotion() {
  const [reduced, setReduced] = useState(() =>
    window.matchMedia('(prefers-reduced-motion: reduce)').matches
  );
  useEffect(() => {
    const media = window.matchMedia('(prefers-reduced-motion: reduce)');
    const update = () => setReduced(media.matches);
    media.addEventListener('change', update);
    return () => media.removeEventListener('change', update);
  }, []);
  return reduced;
}

export function AppShell() {
  const location = useLocation();
  const outlet = useOutlet();
  const pendingOutlet = useRef(outlet);
  const previousPath = useRef(location.pathname);
  const [displayedOutlet, setDisplayedOutlet] = useState(outlet);
  const [covered, setCovered] = useState(false);
  const [blocking, setBlocking] = useState(false);
  const coveredRef = useRef(false);
  const coverWaiter = useRef<(() => void) | null>(null);
  const viewport = useRef<HTMLElement>(null);
  const reducedMotion = useReducedMotion();
  pendingOutlet.current = outlet;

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
    if (reducedMotion) setDisplayedOutlet(pendingOutlet.current);
    else if (coveredRef.current) {
      setDisplayedOutlet(pendingOutlet.current);
      requestAnimationFrame(() =>
        requestAnimationFrame(() => {
          setCovered(false);
        })
      );
    } else {
      coveredRef.current = true;
      setBlocking(true);
      setCovered(true);
    }
  }, [location.pathname, reducedMotion]);

  useEffect(
    () => viewport.current?.focus({ preventScroll: true }),
    [location.pathname]
  );

  return (
    <PageTransitionContext.Provider value={coverPage}>
      <div className="flex h-screen flex-col bg-background text-foreground select-none">
        <TitleBar />
        <div className="flex min-h-0 flex-1 overflow-hidden">
          <Sidebar />
          <main
            ref={viewport}
            className="relative min-w-0 flex-1 overflow-auto bg-linear-to-br from-background to-secondary/20 outline-none"
            tabIndex={-1}
          >
            <div className="h-full">{displayedOutlet}</div>
            <div
              className={`absolute inset-0 z-100 bg-black transition-opacity duration-300 ease-in-out ${blocking ? 'pointer-events-auto' : 'pointer-events-none'} ${covered ? 'opacity-100' : 'opacity-0'}`}
              style={{ willChange: 'opacity', transform: 'translateZ(0)' }}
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
                setDisplayedOutlet(pendingOutlet.current);
                requestAnimationFrame(() =>
                  requestAnimationFrame(() => setCovered(false))
                );
              }}
            />
          </main>
        </div>
        <Notices />
      </div>
    </PageTransitionContext.Provider>
  );
}
