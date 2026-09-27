import type { ProviderResult, TranslatorLine } from '@/types/translator';

export interface DisplayFrame {
  line: TranslatorLine;
  results: Map<string, ProviderResult>;
}

export interface DisplayState {
  shown: DisplayFrame | null;
  incoming: DisplayFrame | null;
}

export type DisplayAction =
  | { type: 'line'; line: TranslatorLine }
  | { type: 'result'; result: ProviderResult }
  | { type: 'promote'; lineId: number };

export const initialDisplay: DisplayState = { shown: null, incoming: null };

function withResult(frame: DisplayFrame, result: ProviderResult): DisplayFrame {
  return {
    line: frame.line,
    results: new Map(frame.results).set(result.providerId, result)
  };
}

export function displayReducer(
  state: DisplayState,
  action: DisplayAction
): DisplayState {
  switch (action.type) {
    case 'line': {
      const frame = { line: action.line, results: new Map() };
      return action.line.translating && state.shown
        ? { shown: state.shown, incoming: frame }
        : { shown: frame, incoming: null };
    }
    case 'result': {
      const { result } = action;
      if (state.incoming?.line.id === result.lineId) {
        const incoming = withResult(state.incoming, result);
        return result.done
          ? { shown: incoming, incoming: null }
          : { ...state, incoming };
      }
      if (state.shown?.line.id === result.lineId)
        return { ...state, shown: withResult(state.shown, result) };
      return state;
    }
    case 'promote':
      return state.incoming?.line.id === action.lineId
        ? { shown: state.incoming, incoming: null }
        : state;
  }
}
