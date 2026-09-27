import type { ReactNode } from 'react';
import { toast } from 'sonner';
import { Download, Trash2 } from 'lucide-react';
import { ErrorState, LoadingState } from '@/components/Page';
import { useConfirm } from '@/components/ConfirmProvider';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Switch } from '@/components/ui/switch';
import { api, errorMessage } from '@/lib/api';
import { cn } from '@/lib/utils';
import { OptionSelect } from '@/pages/translator/components/fields';
import {
  LANGUAGE_OPTIONS,
  SOURCE_OPTIONS
} from '@/pages/translator/components/GeneralTab';
import { NounListEditor } from '@/pages/translator/components/NounListEditor';
import { RuleListEditor } from '@/pages/translator/components/RuleListEditor';
import {
  useGameTranslator,
  useTranslatorConfig
} from '@/pages/translator/use-translator-settings';
import type { GameTranslatorSettings, ReplaceRule } from '@/types/translator';

type RuleKey = 'stringRules' | 'preRules' | 'fixRules';

const RULE_SECTIONS: [RuleKey, string, string][] = [
  [
    'stringRules',
    'String Replacements',
    'Cleans the hooked text during processing.'
  ],
  [
    'preRules',
    'Pre-Translation',
    'Rewrites text right before it reaches providers.'
  ],
  [
    'fixRules',
    'Result Corrections',
    'Fixes recurring mistakes in translations.'
  ]
];

function languageName(code: string): string {
  return SOURCE_OPTIONS.find(([value]) => value === code)?.[1] ?? code;
}

function OverrideSection({
  id,
  title,
  description,
  active,
  onToggle,
  children
}: {
  id: string;
  title: string;
  description: string;
  active: boolean;
  onToggle: (active: boolean) => void;
  children: ReactNode;
}) {
  return (
    <section className="rounded-lg border border-border/40 bg-background/30">
      <div className="flex items-center gap-4 p-4">
        <div className="flex min-w-0 flex-1 flex-col gap-1">
          <label htmlFor={id} className="text-sm font-medium">
            {title}
          </label>
          <p className="text-sm text-muted-foreground">{description}</p>
        </div>
        <span
          className={cn(
            'text-xs',
            active ? 'text-primary' : 'text-muted-foreground'
          )}
        >
          {active ? 'Custom' : 'Global'}
        </span>
        <Switch id={id} checked={active} onCheckedChange={onToggle} />
      </div>
      {active && (
        <div className="border-t border-border/40 p-4">{children}</div>
      )}
    </section>
  );
}

export function GameTranslatorForm({
  gameId,
  vndbLinked
}: {
  gameId: string;
  vndbLinked: boolean;
}) {
  const { query, settings, commit, clearHooks } = useGameTranslator(gameId);
  const { config: global } = useTranslatorConfig();
  const confirm = useConfirm();

  if (query.isError)
    return (
      <ErrorState
        message={errorMessage(query.error)}
        retry={() => void query.refetch()}
      />
    );
  if (!settings || !global) return <LoadingState />;

  const patch = (value: Partial<GameTranslatorSettings>) =>
    commit({ ...settings, ...value });

  const keepCustomList = async (count: number) =>
    count > 0 &&
    !(await confirm({
      title: 'Use Global List',
      description: `Discard the ${count} custom ${count === 1 ? 'entry' : 'entries'} for this game and use the global list instead?`,
      confirmLabel: 'Discard'
    }));

  const forgetHooks = async () => {
    if (
      await confirm({
        title: 'Forget Saved Hooks',
        description:
          'Forget the remembered text threads and process for this game? You will pick them again next time.',
        confirmLabel: 'Forget'
      })
    )
      await clearHooks();
  };

  const importNouns = async () => {
    try {
      const nouns = await api.importVndbNouns(gameId);
      patch({ nouns: [...(settings.nouns ?? []), ...nouns] });
      toast.success(`Imported ${nouns.length} names`);
    } catch (error) {
      toast.error(errorMessage(error));
    }
  };

  const toggleProvider = (providerId: string, enabled: boolean) => {
    const selected = new Set(settings.providers ?? []);
    if (enabled) selected.add(providerId);
    else selected.delete(providerId);
    patch({ providers: [...selected] });
  };

  const savedHooks = settings.hook.threads.length;

  return (
    <div className="flex flex-col gap-4">
      <section className="flex items-center gap-4 rounded-lg border border-border/40 bg-background/30 p-4">
        <div className="flex min-w-0 flex-1 flex-col gap-1">
          <label
            htmlFor="game-translator-enabled"
            className="text-sm font-medium"
          >
            Use LunaTranslator
          </label>
          <p className="text-sm text-muted-foreground">
            Hook and translate this game while it runs. When off, the game
            launches untouched.
          </p>
        </div>
        <Switch
          id="game-translator-enabled"
          checked={settings.enabled}
          onCheckedChange={(enabled) => patch({ enabled })}
        />
      </section>

      <OverrideSection
        id="override-languages"
        title="Languages"
        description={`Global: ${languageName(global.sourceLang)} → ${languageName(global.targetLang)}`}
        active={settings.sourceLang !== null || settings.targetLang !== null}
        onToggle={(active) =>
          patch(
            active
              ? { sourceLang: global.sourceLang, targetLang: global.targetLang }
              : { sourceLang: null, targetLang: null }
          )
        }
      >
        <div className="flex flex-wrap items-center gap-3 text-sm">
          <OptionSelect
            label="Source Language"
            value={settings.sourceLang ?? global.sourceLang}
            options={SOURCE_OPTIONS}
            onChange={(sourceLang) => patch({ sourceLang })}
          />
          <span className="text-muted-foreground">→</span>
          <OptionSelect
            label="Target Language"
            value={settings.targetLang ?? global.targetLang}
            options={LANGUAGE_OPTIONS}
            onChange={(targetLang) => patch({ targetLang })}
          />
        </div>
      </OverrideSection>

      <OverrideSection
        id="override-providers"
        title="Providers"
        description="Choose which providers translate this game."
        active={settings.providers !== null}
        onToggle={(active) =>
          patch({
            providers: active
              ? global.providers
                  .filter((provider) => provider.enabled)
                  .map((provider) => provider.id)
              : null
          })
        }
      >
        <div className="flex flex-wrap gap-2">
          {global.providers.map((provider) => (
            <label
              key={provider.id}
              className="flex cursor-pointer items-center gap-2 rounded-md border border-border/40 px-3 py-2 text-sm hover:bg-muted/40"
            >
              <Checkbox
                checked={settings.providers?.includes(provider.id) ?? false}
                onCheckedChange={(value) =>
                  toggleProvider(provider.id, value === true)
                }
              />
              <span
                aria-hidden="true"
                className="size-2.5 rounded-full"
                style={{ backgroundColor: provider.color }}
              />
              {provider.name}
            </label>
          ))}
        </div>
      </OverrideSection>

      <OverrideSection
        id="override-nouns"
        title="Proper Nouns"
        description="Replaces the global noun dictionary for this game."
        active={settings.nouns !== null}
        onToggle={async (active) => {
          if (!active && (await keepCustomList(settings.nouns?.length ?? 0)))
            return;
          patch({ nouns: active ? [...global.nouns] : null });
        }}
      >
        <NounListEditor
          nouns={settings.nouns ?? []}
          onChange={(nouns) => patch({ nouns })}
          actions={
            vndbLinked && (
              <Button variant="outline" size="sm" onClick={importNouns}>
                <Download /> Import from VNDB
              </Button>
            )
          }
        />
      </OverrideSection>

      {RULE_SECTIONS.map(([key, title, description]) => (
        <OverrideSection
          key={key}
          id={`override-${key}`}
          title={title}
          description={`${description} Replaces the global list.`}
          active={settings[key] !== null}
          onToggle={async (active) => {
            if (!active && (await keepCustomList(settings[key]?.length ?? 0)))
              return;
            patch({
              [key]: active ? [...(global[key] as ReplaceRule[])] : null
            });
          }}
        >
          <RuleListEditor
            rules={settings[key] ?? []}
            onChange={(rules) => patch({ [key]: rules })}
          />
        </OverrideSection>
      ))}

      {(savedHooks > 0 || settings.hook.processName) && (
        <section className="flex items-center gap-4 rounded-lg border border-border/40 bg-background/30 p-4">
          <div className="flex min-w-0 flex-1 flex-col gap-1">
            <span className="text-sm font-medium">Saved Text Hooks</span>
            <p className="text-sm text-muted-foreground">
              {savedHooks} thread{savedHooks === 1 ? '' : 's'} remembered
              {settings.hook.processName
                ? ` for ${settings.hook.processName}`
                : ''}
              .
            </p>
          </div>
          <Button
            variant="outline"
            size="sm"
            onClick={() => void forgetHooks()}
          >
            <Trash2 /> Forget
          </Button>
        </section>
      )}
    </div>
  );
}
