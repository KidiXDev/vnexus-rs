import { describe, expect, it } from 'vitest';

import { gameInputFromDetail } from '@/lib/games';
import type { GameDetail } from '@/types/models';

describe('gameInputFromDetail', () => {
  it('keeps the Steam app id when a game is edited', () => {
    const game = {
      title: 'DRACU-RIOT!',
      launchArguments: [],
      customTags: [],
      steamAppId: 1340140
    } as unknown as GameDetail;

    expect(gameInputFromDetail(game).steamAppId).toBe(1340140);
    expect(gameInputFromDetail(game, { title: 'Renamed' }).steamAppId).toBe(
      1340140
    );
  });
});
