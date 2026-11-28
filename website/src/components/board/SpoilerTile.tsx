import { EyeOff } from 'lucide-react';
import { useState } from 'react';

import { Segmented, Tile } from './Tile';

type Level = 'none' | 'minor' | 'major';

const LEVELS = [
  { value: 'none', label: 'No spoilers' },
  { value: 'minor', label: 'Minor' },
  { value: 'major', label: 'Major' },
] as const;

const RANK: Record<Level, number> = { none: 0, minor: 1, major: 2 };

const TRAITS: readonly { label: string; level: Level }[] = [
  { label: 'Student council', level: 'none' },
  { label: 'Archery club', level: 'none' },
  { label: 'Childhood friend', level: 'none' },
  { label: 'Hides a part-time job', level: 'minor' },
  { label: 'Wrote the unsigned letter', level: 'major' },
  { label: 'Moving away after graduation', level: 'major' },
];

export function SpoilerTile() {
  const [level, setLevel] = useState<Level>('none');
  const hiddenCount = TRAITS.filter((trait) => RANK[trait.level] > RANK[level]).length;

  return (
    <Tile
      row={1}
      className="lg:col-span-5"
      title="Meet the cast without the twist"
      description="Characters come from VNDB. You choose how much to reveal."
      note="Sample character. Explicit and violent content filters work the same way."
    >
      <div className="flex flex-wrap items-center justify-between gap-3">
        <p className="font-semibold text-foreground">
          Minase Hiyori
          <span className="ml-2 text-xs font-medium text-muted-foreground">Main character</span>
        </p>
        <Segmented label="Spoiler level" options={LEVELS} value={level} onChange={setLevel} />
      </div>

      <ul className="mt-4 flex flex-wrap gap-1.5">
        {TRAITS.map((trait) => {
          const hidden = RANK[trait.level] > RANK[level];
          return (
            <li
              key={trait.label}
              aria-hidden={hidden}
              className={`rounded-full border px-2.5 py-1 text-xs font-medium transition-[filter,opacity,color] duration-300 ${
                hidden
                  ? 'border-transparent bg-panel-raised select-none text-muted-foreground blur-[4px]'
                  : trait.level === 'none'
                    ? 'border-border-strong text-foreground'
                    : 'border-warning/50 text-warning'
              }`}
            >
              {trait.label}
            </li>
          );
        })}
      </ul>

      <p className="mt-auto flex items-center gap-1.5 pt-4 text-xs text-muted-foreground" aria-live="polite">
        <EyeOff className="size-3.5" aria-hidden="true" />
        {hiddenCount === 0 ? 'Everything visible' : `${hiddenCount} traits hidden`}
      </p>
    </Tile>
  );
}
