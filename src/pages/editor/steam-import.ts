import type { GameDetail, GameInput, SteamCandidate } from '@/types/models';

export interface SteamSelection {
  picked: boolean;
  vndbId: string;
  executablePath: string | null;
  executableChanged: boolean;
}

export type SteamSelections = Record<number, SteamSelection>;

export function initialSelections(
  candidates: SteamCandidate[]
): SteamSelections {
  return Object.fromEntries(
    candidates.map((candidate) => [
      candidate.appId,
      {
        picked: false,
        vndbId: candidate.vns[0]?.vndbId ?? '',
        executablePath: candidate.executablePath,
        executableChanged: false
      }
    ])
  );
}

export function canPick(candidate: SteamCandidate, selection: SteamSelection) {
  return !candidate.existing && Boolean(selection.executablePath);
}

export function pickedCandidates(
  candidates: SteamCandidate[],
  selections: SteamSelections
) {
  return candidates.filter((candidate) => {
    const selection = selections[candidate.appId];
    return selection?.picked && canPick(candidate, selection);
  });
}

export function steamGameInput(
  candidate: SteamCandidate,
  selection: SteamSelection
): GameInput {
  return {
    title: candidate.name,
    alternateTitle: null,
    developer: '',
    description: '',
    releaseDate: null,
    executablePath: selection.executablePath,
    launchArguments: [],
    launchInJapanese: false,
    customTags: [],
    coverSource: null,
    vndbId: selection.vndbId,
    discordDisabled: false,
    discordHideCover: false,
    walkthroughUrl: null,
    steamAppId: candidate.appId
  };
}

export async function addSteamGames(
  candidates: SteamCandidate[],
  selections: SteamSelections,
  create: (input: GameInput) => Promise<GameDetail>,
  onProgress: (done: number) => void,
  describeError: (error: unknown) => string
) {
  const added: GameDetail[] = [];
  const failures: Record<number, string> = {};
  for (const [index, candidate] of candidates.entries()) {
    try {
      added.push(
        await create(steamGameInput(candidate, selections[candidate.appId]))
      );
    } catch (error) {
      failures[candidate.appId] = describeError(error);
    }
    onProgress(index + 1);
  }
  return { added, failures };
}
