// @vitest-environment jsdom

import { act, render, screen, waitFor } from '@testing-library/react';
import { useRef } from 'react';
import {
  MemoryRouter,
  Route,
  Routes,
  useNavigate,
  type NavigateFunction
} from 'react-router';
import { beforeEach, describe, expect, it, vi } from 'vitest';

import { usePageTransitions } from './use-page-transitions';

interface FakeAnimation {
  opacity: number;
  playState: 'running' | 'finished' | 'idle';
  finished: Promise<unknown>;
  finish: () => void;
  cancel: () => void;
  commitStyles: () => void;
}

let animations: FakeAnimation[] = [];
let navigate: NavigateFunction = () => {};
let coverPage: () => Promise<void> = () => Promise.resolve();

function fakeAnimate(keyframes: Keyframe[]) {
  const settle: {
    resolve?: (value: unknown) => void;
    reject?: (reason: unknown) => void;
  } = {};
  const finished = new Promise((resolve, reject) => {
    settle.resolve = resolve;
    settle.reject = reject;
  });
  finished.catch(() => {});
  const animation: FakeAnimation = {
    opacity: Number(keyframes[0].opacity),
    playState: 'running',
    finished,
    commitStyles: () => {},
    finish: () => {
      animation.playState = 'finished';
      settle.resolve?.(animation);
    },
    cancel: () => {
      if (animation.playState === 'running')
        settle.reject?.(new Error('aborted'));
      animation.playState = 'idle';
    }
  };
  animations.push(animation);
  return animation;
}

function Harness() {
  const overlay = useRef<HTMLDivElement>(null);
  const transitions = usePageTransitions(overlay);
  const { content, blocking } = transitions;
  coverPage = transitions.coverPage;
  navigate = useNavigate();
  return (
    <>
      <div ref={overlay} data-testid="overlay" data-blocking={blocking} />
      <main>{content}</main>
    </>
  );
}

function renderApp() {
  render(
    <MemoryRouter initialEntries={['/']}>
      <Routes>
        <Route element={<Harness />}>
          <Route index element={<p>Home page</p>} />
          <Route path="a" element={<p>Page A</p>} />
          <Route path="b" element={<p>Page B</p>} />
        </Route>
      </Routes>
    </MemoryRouter>
  );
}

const latest = () => animations.at(-1) as FakeAnimation;

beforeEach(() => {
  animations = [];
  vi.stubGlobal('matchMedia', () => ({
    matches: false,
    addEventListener: () => {},
    removeEventListener: () => {}
  }));
  vi.stubGlobal('requestAnimationFrame', (callback: FrameRequestCallback) =>
    setTimeout(() => callback(performance.now()), 0)
  );
  HTMLElement.prototype.animate = fakeAnimate as never;
  HTMLElement.prototype.getAnimations = () =>
    animations.filter((item) => item.playState !== 'idle') as never;
});

describe('usePageTransitions', () => {
  it('only swaps pages while covered and follows the latest rapid click', async () => {
    renderApp();

    act(() => navigate('/a'));
    expect(latest().opacity).toBe(1);
    act(() => navigate('/b'));
    expect(screen.getByText('Home page')).toBeTruthy();

    await act(async () => latest().finish());
    await waitFor(() => expect(screen.getByText('Page B')).toBeTruthy());
    await waitFor(() => expect(latest().opacity).toBe(0));
    const reveal = latest();

    act(() => navigate('/a'));
    await waitFor(() => expect(latest().opacity).toBe(1));
    expect(reveal.playState).toBe('idle');
    expect(screen.getByText('Page B')).toBeTruthy();

    await act(async () => latest().finish());
    await waitFor(() => expect(screen.getByText('Page A')).toBeTruthy());
    await waitFor(() => expect(latest().opacity).toBe(0));
    await act(async () => latest().finish());
    await waitFor(() =>
      expect(screen.getByTestId('overlay').dataset.blocking).toBe('false')
    );
  });

  it('holds a requested cover until the navigation it prepares for', async () => {
    renderApp();
    let covered = false;
    act(() => {
      void coverPage().then(() => {
        covered = true;
      });
    });
    await act(async () => latest().finish());
    await waitFor(() => expect(covered).toBe(true));
    await new Promise((resolve) => {
      setTimeout(resolve, 20);
    });
    expect(latest().opacity).toBe(1);
    expect(screen.getByText('Home page')).toBeTruthy();

    act(() => navigate('/a'));
    await waitFor(() => expect(screen.getByText('Page A')).toBeTruthy());
    await waitFor(() => expect(latest().opacity).toBe(0));
  });
});
