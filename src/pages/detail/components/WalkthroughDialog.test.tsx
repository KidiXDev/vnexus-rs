// @vitest-environment jsdom

import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import {
  act,
  cleanup,
  fireEvent,
  render,
  renderHook,
  screen,
  waitFor
} from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { isSeiyaWalkthrough } from '@/lib/walkthrough';
import type { GameDetail, WalkthroughPage } from '@/types/models';
import { useGameWalkthrough } from '../use-game-walkthrough';
import { WalkthroughDialog } from './WalkthroughDialog';

const { api } = vi.hoisted(() => ({
  api: {
    findWalkthrough: vi.fn(),
    getWalkthroughPage: vi.fn(),
    openExternalUrl: vi.fn(() => Promise.resolve())
  }
}));

vi.mock('@/lib/api', () => ({
  api,
  errorMessage: String
}));

const FIRST = 'https://galge.seiya-saiga.com/game/circus/dacapo4.html';
const SECOND = 'https://galge.seiya-saiga.com/game/circus/dacapo5.html';

function page(url: string, title: string): WalkthroughPage {
  return {
    url,
    title,
    tables: [
      {
        rows: [
          [
            {
              header: false,
              centered: false,
              colSpan: 1,
              rowSpan: 1,
              lines: [
                {
                  kind: 'text',
                  choice: false,
                  spans: [
                    { text: '◆セーブ01', bold: false, tone: 'red', href: null }
                  ]
                },
                {
                  kind: 'text',
                  choice: true,
                  spans: [
                    { text: '二乃と話す', bold: false, tone: null, href: null }
                  ]
                },
                { kind: 'rule' },
                {
                  kind: 'text',
                  choice: false,
                  spans: [
                    { text: 'D.C.5', bold: false, tone: null, href: SECOND },
                    {
                      text: 'Official',
                      bold: false,
                      tone: null,
                      href: 'https://circus-co.jp/'
                    }
                  ]
                }
              ]
            }
          ]
        ]
      }
    ]
  };
}

function renderDialog() {
  const client = new QueryClient({
    defaultOptions: { queries: { retry: false } }
  });
  render(
    <QueryClientProvider client={client}>
      <WalkthroughDialog url={FIRST} open onOpenChange={() => {}} />
    </QueryClientProvider>
  );
}

afterEach(cleanup);

beforeEach(() => {
  localStorage.clear();
  api.openExternalUrl.mockClear();
  api.getWalkthroughPage.mockReset();
  api.getWalkthroughPage.mockImplementation((url: string) =>
    Promise.resolve(page(url, url === FIRST ? 'D.C.4' : 'D.C.5'))
  );
});

describe('WalkthroughDialog', () => {
  it('remembers ticked choices per page', async () => {
    renderDialog();
    const choice = await screen.findByRole('checkbox');
    fireEvent.click(choice);
    expect(choice.getAttribute('aria-checked')).toBe('true');
    expect(
      JSON.parse(
        localStorage.getItem(`vnexus:walkthrough-checks:${FIRST}`) ?? '[]'
      )
    ).toEqual([0]);
  });

  it('opens Seiya Saiga links in place and others in the browser', async () => {
    renderDialog();
    fireEvent.click(await screen.findByRole('button', { name: 'Official' }));
    expect(api.openExternalUrl).toHaveBeenCalledWith('https://circus-co.jp/');

    fireEvent.click(screen.getByRole('button', { name: 'D.C.5' }));
    await waitFor(() =>
      expect(api.getWalkthroughPage).toHaveBeenLastCalledWith(SECOND)
    );
    expect(await screen.findByText('D.C.5', { selector: 'h2' })).toBeTruthy();

    fireEvent.click(screen.getByRole('button', { name: 'Back' }));

    expect(await screen.findByText('D.C.4', { selector: 'h2' })).toBeTruthy();
  });
});

describe('useGameWalkthrough', () => {
  it('can retry a failed automatic lookup and open the recovered walkthrough', async () => {
    api.findWalkthrough
      .mockRejectedValueOnce(new Error('Seiya Saiga could not be reached'))
      .mockResolvedValueOnce({ url: FIRST, title: 'D.C.4' });
    const client = new QueryClient();
    const game = { id: 'game-1', title: 'D.C.4' } as GameDetail;
    const { result } = renderHook(() => useGameWalkthrough(game), {
      wrapper: ({ children }) => (
        <QueryClientProvider client={client}>{children}</QueryClientProvider>
      )
    });

    await waitFor(() => expect(result.current.retry).toBeTypeOf('function'));
    act(() => result.current.retry?.());
    await waitFor(() => expect(result.current.url).toBe(FIRST));
    act(() => result.current.show());
    expect(result.current.reader?.open).toBe(true);
  });
});

describe('isSeiyaWalkthrough', () => {
  it('accepts only Seiya Saiga walkthrough pages', () => {
    expect(isSeiyaWalkthrough(FIRST)).toBe(true);
    expect(isSeiyaWalkthrough('http://seiya-saiga.com/game/key/air.html')).toBe(
      true
    );
    expect(
      isSeiyaWalkthrough('https://seiya-saiga.com/game/kouryaku.html')
    ).toBe(false);
    expect(isSeiyaWalkthrough('https://example.com/game/a/b.html')).toBe(false);
    expect(isSeiyaWalkthrough('not a url')).toBe(false);
  });
});
