import { useEffect, useState } from 'react';
import { useQuery } from '@tanstack/react-query';
import { toast } from 'sonner';
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle
} from '@/components/ui/dialog';
import { Button } from '@/components/ui/button';
import { Switch } from '@/components/ui/switch';
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue
} from '@/components/ui/select';
import { Checkbox } from '@/components/ui/checkbox';
import { api, errorMessage } from '@/lib/api';
import { NounListEditor } from '@/pages/translator/components/NounListEditor';
import { RuleListEditor } from '@/pages/translator/components/RuleListEditor';
import {
  TRANSLATOR_LANGUAGES,
  type GameTranslatorSettings,
  type NounEntry,
  type ReplaceRule
} from '@/types/translator';

interface DialogProps {
  gameId: string;
  vndbLinked: boolean;
  open: boolean;
  onOpenChange: (open: boolean) => void;
}

function OverrideRow({
  label,
  active,
  onToggle,
  children
}: {
  label: string;
  active: boolean;
  onToggle: (value: boolean) => void;
  children?: React.ReactNode;
}) {
  return (
    <div className="space-y-2 rounded-md border border-border/50 p-3">
      <div className="flex items-center justify-between gap-2 text-sm">
        <span>{label}</span>
        <span className="flex items-center gap-2 text-xs text-muted-foreground">
          {active ? 'Custom' : 'Use global'}
          <Switch
            checked={active}
            onCheckedChange={onToggle}
            aria-label={label}
          />
        </span>
      </div>
      {active && children}
    </div>
  );
}

export function GameTranslatorDialog({
  gameId,
  vndbLinked,
  open,
  onOpenChange
}: DialogProps) {
  const settingsQuery = useQuery({
    queryKey: ['game-translator', gameId],
    queryFn: () => api.getGameTranslator(gameId),
    enabled: open
  });
  const globalQuery = useQuery({
    queryKey: ['translator-config'],
    queryFn: api.getTranslatorConfig,
    enabled: open
  });
  const [draft, setDraft] = useState<GameTranslatorSettings | null>(null);

  useEffect(() => {
    if (open && settingsQuery.data) setDraft(settingsQuery.data);
  }, [open, settingsQuery.data]);

  if (!draft || !globalQuery.data) {
    return (
      <Dialog open={open} onOpenChange={onOpenChange}>
        <DialogContent className="glassmorphism border-border/30 bg-popover/95 sm:max-w-2xl">
          <DialogHeader>
            <DialogTitle>Translator settings</DialogTitle>
            <DialogDescription>Loading…</DialogDescription>
          </DialogHeader>
        </DialogContent>
      </Dialog>
    );
  }

  const global = globalQuery.data;
  const patch = (value: Partial<GameTranslatorSettings>) =>
    setDraft({ ...draft, ...value });

  const toggleOverride = <K extends keyof GameTranslatorSettings>(
    key: K,
    fallback: GameTranslatorSettings[K]
  ) =>
    patch({
      [key]: draft[key] === null ? fallback : null
    } as Partial<GameTranslatorSettings>);

  const save = async () => {
    try {
      await api.updateGameTranslator(gameId, draft);
      toast.success('Translator settings saved');
      onOpenChange(false);
    } catch (error) {
      toast.error(errorMessage(error));
    }
  };

  const importNouns = async () => {
    try {
      const nouns = await api.importVndbNouns(gameId);
      patch({ nouns: [...(draft.nouns ?? []), ...nouns] });
      toast.success(`Imported ${nouns.length} names`);
    } catch (error) {
      toast.error(errorMessage(error));
    }
  };

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="glassmorphism max-h-[85vh] overflow-auto border-border/30 bg-popover/95 sm:max-w-2xl">
        <DialogHeader>
          <DialogTitle>Translator settings</DialogTitle>
          <DialogDescription>
            Per-game overrides. Custom lists replace the global ones for this
            game.
          </DialogDescription>
        </DialogHeader>

        <div className="space-y-3">
          <div className="flex items-center justify-between gap-2 text-sm">
            <span>Use LunaTranslator for this game</span>
            <Switch
              checked={draft.enabled}
              onCheckedChange={(value) => patch({ enabled: value })}
            />
          </div>

          <OverrideRow
            label="Language"
            active={draft.sourceLang !== null || draft.targetLang !== null}
            onToggle={(value) =>
              patch(
                value
                  ? {
                      sourceLang: global.sourceLang,
                      targetLang: global.targetLang
                    }
                  : { sourceLang: null, targetLang: null }
              )
            }
          >
            <div className="flex gap-2">
              <Select
                value={draft.sourceLang ?? global.sourceLang}
                onValueChange={(v) => patch({ sourceLang: v })}
              >
                <SelectTrigger className="h-8 w-40">
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value="auto">Auto-detect</SelectItem>
                  {TRANSLATOR_LANGUAGES.map((lang) => (
                    <SelectItem key={lang.code} value={lang.code}>
                      {lang.name}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
              <Select
                value={draft.targetLang ?? global.targetLang}
                onValueChange={(v) => patch({ targetLang: v })}
              >
                <SelectTrigger className="h-8 w-40">
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  {TRANSLATOR_LANGUAGES.map((lang) => (
                    <SelectItem key={lang.code} value={lang.code}>
                      {lang.name}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </div>
          </OverrideRow>

          <OverrideRow
            label="Providers"
            active={draft.providers !== null}
            onToggle={() =>
              toggleOverride(
                'providers',
                global.providers.map((p) => p.id)
              )
            }
          >
            <div className="flex flex-wrap gap-3">
              {global.providers.map((provider) => (
                <div
                  key={provider.id}
                  className="flex items-center gap-1.5 text-sm"
                >
                  <Checkbox
                    checked={draft.providers?.includes(provider.id) ?? false}
                    onCheckedChange={(value) => {
                      const set = new Set(draft.providers ?? []);
                      if (value === true) set.add(provider.id);
                      else set.delete(provider.id);
                      patch({ providers: [...set] });
                    }}
                  />
                  {provider.name}
                </div>
              ))}
            </div>
          </OverrideRow>

          <OverrideRow
            label="Proper nouns"
            active={draft.nouns !== null}
            onToggle={() =>
              toggleOverride('nouns', global.nouns as NounEntry[])
            }
          >
            <NounListEditor
              nouns={draft.nouns ?? []}
              onChange={(nouns) => patch({ nouns })}
              actions={
                vndbLinked && (
                  <Button variant="outline" size="sm" onClick={importNouns}>
                    Import from VNDB
                  </Button>
                )
              }
            />
          </OverrideRow>

          <OverrideRow
            label="String replacements"
            active={draft.stringRules !== null}
            onToggle={() =>
              toggleOverride('stringRules', global.stringRules as ReplaceRule[])
            }
          >
            <RuleListEditor
              rules={draft.stringRules ?? []}
              onChange={(stringRules) => patch({ stringRules })}
            />
          </OverrideRow>

          <OverrideRow
            label="Result corrections"
            active={draft.fixRules !== null}
            onToggle={() =>
              toggleOverride('fixRules', global.fixRules as ReplaceRule[])
            }
          >
            <RuleListEditor
              rules={draft.fixRules ?? []}
              onChange={(fixRules) => patch({ fixRules })}
            />
          </OverrideRow>

          {(draft.hook.threads.length > 0 || draft.hook.processName) && (
            <div className="flex items-center justify-between rounded-md border border-border/50 p-3 text-sm">
              <span className="text-muted-foreground">
                {draft.hook.threads.length} saved hook(s)
                {draft.hook.processName ? ` · ${draft.hook.processName}` : ''}
              </span>
              <Button
                variant="ghost"
                size="sm"
                onClick={() =>
                  patch({
                    hook: { processName: null, threads: [], hookCodes: [] }
                  })
                }
              >
                Clear saved hooks
              </Button>
            </div>
          )}
        </div>

        <DialogFooter>
          <Button variant="ghost" onClick={() => onOpenChange(false)}>
            Cancel
          </Button>
          <Button onClick={save}>Save</Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
