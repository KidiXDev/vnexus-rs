import { describe, expect, it } from 'vitest';

import { displayReducer, initialDisplay } from '@/overlay/display-state';
import type { ProviderResult, TranslatorLine } from '@/types/translator';

const line = (id: number, translating = true): TranslatorLine => ({
  id,
  original: `line ${id}`,
  at: 0,
  translating,
  results: []
});

const result = (lineId: number, text: string, done = true): ProviderResult => ({
  lineId,
  providerId: 'google',
  text,
  done,
  error: null
});

describe('displayReducer', () => {
  it('keeps the previous line until the next translation arrives', () => {
    let state = displayReducer(initialDisplay, { type: 'line', line: line(1) });
    state = displayReducer(state, { type: 'result', result: result(1, 'one') });
    state = displayReducer(state, { type: 'line', line: line(2) });
    expect(state.shown?.line.id).toBe(1);
    expect(state.shown?.results.get('google')?.text).toBe('one');

    state = displayReducer(state, {
      type: 'result',
      result: result(2, 'tw', false)
    });
    expect(state.shown?.line.id).toBe(1);

    state = displayReducer(state, { type: 'result', result: result(2, 'two') });
    expect(state.shown?.line.id).toBe(2);
    expect(state.incoming).toBeNull();
  });

  it('shows untranslated lines immediately', () => {
    let state = displayReducer(initialDisplay, { type: 'line', line: line(1) });
    state = displayReducer(state, { type: 'line', line: line(2, false) });
    expect(state.shown?.line.id).toBe(2);
  });

  it('promotes a stalled line on timeout', () => {
    let state = displayReducer(initialDisplay, { type: 'line', line: line(1) });
    state = displayReducer(state, { type: 'line', line: line(2) });
    state = displayReducer(state, { type: 'promote', lineId: 2 });
    expect(state.shown?.line.id).toBe(2);
  });
});
