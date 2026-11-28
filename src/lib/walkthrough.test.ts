import { afterEach, describe, expect, it, vi } from 'vitest';

import { api } from '@/lib/api';
import type { WalkthroughCell } from '@/types/models';

import { translateWalkthroughPage } from './walkthrough';

vi.mock('@/lib/api', () => ({ api: { translateWalkthrough: vi.fn() } }));

const translate = vi.mocked(api.translateWalkthrough);
const url = 'https://seiya-saiga.com/game/key/air.html';

afterEach(() => {
  translate.mockReset();
});

describe('translateWalkthroughPage', () => {
  it('deduplicates Japanese text and keeps untranslated text and link formatting', async () => {
    const linked = {
      text: '  セーブ  ',
      bold: true,
      tone: 'red',
      href: url
    } as const;
    const untranslated = {
      text: '選択肢',
      bold: false,
      tone: null,
      href: null
    };
    const cell = {
      header: false,
      centered: false,
      colSpan: 1,
      rowSpan: 1,
      lines: [
        { kind: 'text', choice: true, spans: [linked, untranslated] },
        { kind: 'rule' }
      ]
    } satisfies WalkthroughCell;
    const original = { url, title: 'セーブ', tables: [{ rows: [[cell]] }] };
    translate.mockResolvedValueOnce(['Simpan']);

    const translated = await translateWalkthroughPage(original, 'id');

    expect(translate).toHaveBeenCalledExactlyOnceWith(
      ['セーブ', '選択肢'],
      'id'
    );
    expect(translated.title).toBe('Simpan');
    expect(translated.tables[0]?.rows[0]?.[0]).toEqual({
      ...cell,
      lines: [
        {
          kind: 'text',
          choice: true,
          spans: [{ ...linked, text: '  Simpan  ' }, untranslated]
        },
        { kind: 'rule' }
      ]
    });
    expect(original.title).toBe('セーブ');
    expect(cell.lines[0]).toMatchObject({
      spans: [{ text: '  セーブ  ' }, { text: '選択肢' }]
    });
  });

  it('skips the translation request when there is no Japanese text', async () => {
    const original = { url, title: 'AIR walkthrough', tables: [] };

    expect(await translateWalkthroughPage(original, 'id')).toBe(original);
    expect(translate).not.toHaveBeenCalled();
  });
});
