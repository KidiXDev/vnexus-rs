import type { GameDetail, GameInput } from '@/types/models';

export function gameInputFromDetail(
  game: GameDetail,
  changes: Partial<GameInput> = {}
): GameInput {
  return {
    title: game.title,
    alternateTitle: game.alternateTitle,
    developer: game.developer,
    description: game.description,
    releaseDate: game.releaseDate,
    executablePath: game.executablePath,
    launchArguments: game.launchArguments,
    launchInJapanese: game.launchInJapanese,
    customTags: game.customTags,
    coverSource: game.coverSource,
    vndbId: game.vndbId,
    discordDisabled: game.discordDisabled,
    discordHideCover: game.discordHideCover,
    walkthroughUrl: game.walkthroughUrl,
    steamAppId: game.steamAppId,
    ...changes
  };
}
