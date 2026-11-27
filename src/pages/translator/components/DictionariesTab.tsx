import { BookA, Eraser, Replace, SpellCheck } from 'lucide-react';
import type { LucideIcon } from 'lucide-react';
import { useState } from 'react';

import { Card, CardContent } from '@/components/ui/card';
import { cn } from '@/lib/utils';
import { NounListEditor } from '@/pages/translator/components/NounListEditor';
import { RuleListEditor } from '@/pages/translator/components/RuleListEditor';
import type { TranslatorConfig } from '@/types/translator';

type DictionaryKey = 'stringRules' | 'preRules' | 'nouns' | 'fixRules';

const DICTIONARIES: {
  key: DictionaryKey;
  title: string;
  description: string;
  icon: LucideIcon;
}[] = [
  {
    key: 'stringRules',
    title: 'String Replacements',
    description:
      'Cleans the hooked text. Runs as the “String replacement” processing step.',
    icon: Eraser
  },
  {
    key: 'preRules',
    title: 'Pre-Translation',
    description:
      'Rewrites the processed text right before it is sent to providers.',
    icon: Replace
  },
  {
    key: 'nouns',
    title: 'Proper Nouns',
    description:
      'Keeps names consistent. LLM providers receive them as a glossary.',
    icon: BookA
  },
  {
    key: 'fixRules',
    title: 'Result Corrections',
    description: 'Fixes recurring mistakes in every provider’s translation.',
    icon: SpellCheck
  }
];

export function DictionariesTab({
  config,
  onChange
}: {
  config: TranslatorConfig;
  onChange: (config: TranslatorConfig) => void;
}) {
  const [active, setActive] = useState<DictionaryKey>('stringRules');
  const current =
    DICTIONARIES.find((entry) => entry.key === active) ?? DICTIONARIES[0];

  return (
    <div className="grid grid-cols-1 gap-6 lg:grid-cols-[16rem_minmax(0,1fr)]">
      <nav
        aria-label="Dictionaries"
        className="flex flex-col gap-1 lg:sticky lg:top-8 lg:self-start"
      >
        {DICTIONARIES.map(({ key, title, icon: Icon }) => (
          <button
            key={key}
            type="button"
            aria-current={key === active ? 'page' : undefined}
            onClick={() => setActive(key)}
            className={cn(
              'flex items-center gap-3 rounded-lg border px-3 py-2.5 text-left text-sm transition-colors',
              key === active
                ? 'glassmorphism border-border/40 text-foreground shadow-xs'
                : 'border-transparent text-muted-foreground hover:bg-muted/50 hover:text-foreground'
            )}
          >
            <Icon className="size-4 shrink-0" />
            <span className="flex-1 font-medium">{title}</span>
            <span className="rounded-full bg-muted px-2 py-0.5 text-xs tabular-nums">
              {config[key].length}
            </span>
          </button>
        ))}
      </nav>

      <Card className="glassmorphism border-border/30">
        <CardContent className="flex flex-col gap-5">
          <div className="flex flex-col gap-1">
            <h2 className="font-heading text-base font-medium">
              {current.title}
            </h2>
            <p className="text-sm text-muted-foreground">
              {current.description}
            </p>
          </div>
          {active === 'nouns' ? (
            <NounListEditor
              nouns={config.nouns}
              onChange={(nouns) => onChange({ ...config, nouns })}
            />
          ) : (
            <RuleListEditor
              key={active}
              rules={config[active]}
              onChange={(rules) => onChange({ ...config, [active]: rules })}
            />
          )}
        </CardContent>
      </Card>
    </div>
  );
}
