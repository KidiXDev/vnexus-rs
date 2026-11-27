import {
  startTransition,
  useCallback,
  useEffect,
  useRef,
  useState,
  type ReactNode,
  type RefObject
} from 'react';
import { useLocation, useOutlet } from 'react-router';

import { preloadRoute } from '@/lib/routes';

const FADE_MS = 300;

interface Page {
  path: string;
  outlet: ReactNode;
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

function settle(animation: Animation) {
  animation.commitStyles();
  animation.cancel();
}

export function usePageTransitions(overlay: RefObject<HTMLElement | null>) {
  const location = useLocation();
  const outlet = useOutlet();
  const reducedMotion = useReducedMotion();
  const target = useRef<Page>({ path: location.pathname, outlet });
  target.current = { path: location.pathname, outlet };
  const [page, setPage] = useState<Page>(target.current);
  const [blocking, setBlocking] = useState(false);
  const shownPath = useRef(page.path);
  const pageCommitted = useRef<(() => void) | null>(null);
  const running = useRef(false);
  const covered = useRef(false);
  const revealing = useRef<Animation | null>(null);
  const holding = useRef(false);
  const releaseHold = useRef<(() => void) | null>(null);
  const coverWaiters = useRef<Array<() => void>>([]);

  const fade = useCallback(
    async (opacity: 0 | 1) => {
      const element = overlay.current;
      if (!element || reducedMotion) return true;
      for (const animation of element.getAnimations()) settle(animation);
      const animation = element.animate([{ opacity }], {
        duration: FADE_MS,
        easing: 'ease-in-out',
        fill: 'forwards'
      });
      revealing.current = opacity === 0 ? animation : null;
      try {
        await animation.finished;
        settle(animation);
        return true;
      } catch {
        return false;
      }
    },
    [overlay, reducedMotion]
  );

  const showPage = useCallback((next: Page) => {
    if (shownPath.current === next.path) return Promise.resolve();
    return new Promise<void>((resolve) => {
      pageCommitted.current = resolve;
      startTransition(() => setPage(next));
    });
  }, []);

  const run = useCallback(async () => {
    if (running.current) return;
    running.current = true;
    setBlocking(true);
    for (;;) {
      if (!covered.current) {
        await fade(1);
        covered.current = true;
        coverWaiters.current.splice(0).forEach((resolve) => resolve());
      }
      if (holding.current)
        await new Promise<void>((resolve) => {
          releaseHold.current = resolve;
        });
      const path = target.current.path;
      await preloadRoute(path).catch(() => null);
      if (path !== target.current.path) continue;
      await showPage(target.current);
      if (path !== target.current.path || holding.current) continue;
      covered.current = false;
      const revealed = await fade(0);
      if (revealed && path === target.current.path && !holding.current) break;
    }
    running.current = false;
    setBlocking(false);
  }, [fade, showPage]);

  const interruptReveal = useCallback(() => {
    const animation = revealing.current;
    revealing.current = null;
    if (animation?.playState === 'running') settle(animation);
  }, []);

  const coverPage = useCallback(() => {
    holding.current = true;
    const ready = covered.current
      ? Promise.resolve()
      : new Promise<void>((resolve) => {
          coverWaiters.current.push(resolve);
        });
    interruptReveal();
    void run();
    return ready;
  }, [interruptReveal, run]);

  useEffect(() => {
    shownPath.current = page.path;
    const resolve = pageCommitted.current;
    pageCommitted.current = null;
    if (resolve) requestAnimationFrame(() => requestAnimationFrame(resolve));
  }, [page]);

  useEffect(() => {
    if (location.pathname === shownPath.current && !running.current) return;
    holding.current = false;
    releaseHold.current?.();
    releaseHold.current = null;
    interruptReveal();
    void run();
  }, [interruptReveal, location.pathname, run]);

  return {
    content: page.path === location.pathname ? outlet : page.outlet,
    shownPath: page.path,
    blocking,
    coverPage
  };
}
