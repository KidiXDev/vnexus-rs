import { useEffect } from 'react';

import { coverSource } from '@/lib/covers';
import { prefetchImages } from '@/lib/image-cache';
import type { GameListItem } from '@/types/models';

const SCREENS_AHEAD = 2;
const SCREENS_BEHIND = 1;

function rowRange(from: number, to: number) {
  const start = Math.max(0, from);
  return Array.from(
    { length: Math.max(0, to - start + 1) },
    (_, i) => start + i
  );
}

export function useLibraryLookahead({
  firstRow,
  lastRow,
  perRow,
  games,
  displayWidth,
  forward,
  hasNext,
  fetching,
  fetchNext
}: {
  firstRow: number;
  lastRow: number;
  perRow: number;
  games: GameListItem[];
  displayWidth: number;
  forward: boolean;
  hasNext: boolean;
  fetching: boolean;
  fetchNext: () => void;
}) {
  const span = lastRow - firstRow + 1;

  useEffect(() => {
    if (lastRow < 0 || !hasNext || fetching) return;
    if (games.length < (lastRow + 1 + span * SCREENS_AHEAD) * perRow)
      fetchNext();
  }, [fetchNext, fetching, games.length, hasNext, lastRow, perRow, span]);

  useEffect(() => {
    if (lastRow < 0) return;
    const afterScreens = forward ? SCREENS_AHEAD : SCREENS_BEHIND;
    const beforeScreens = forward ? SCREENS_BEHIND : SCREENS_AHEAD;
    const after = rowRange(lastRow + 1, lastRow + span * afterScreens);
    const before = rowRange(firstRow - span * beforeScreens, firstRow - 1);
    before.reverse();
    const rows = forward ? [...after, ...before] : [...before, ...after];
    prefetchImages(
      rows
        .flatMap((row) => games.slice(row * perRow, (row + 1) * perRow))
        .map((game) => coverSource(game.cover320, game.cover640, displayWidth))
        .filter((source): source is string => Boolean(source))
    );
  }, [displayWidth, firstRow, forward, games, lastRow, perRow, span]);
}
