import { Plus, Trash2 } from 'lucide-react';

import { useConfirm } from '@/components/ConfirmProvider';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { EmptyList } from '@/pages/translator/components/fields';
import type { ReplaceRule } from '@/types/translator';

interface RuleListEditorProps {
  rules: ReplaceRule[];
  onChange: (rules: ReplaceRule[]) => void;
}

const emptyRule: ReplaceRule = {
  pattern: '',
  replacement: '',
  regex: false,
  caseSensitive: false,
  wholeWord: false
};

const RULE_FLAGS = [
  ['regex', '.*', 'Regular expression'],
  ['caseSensitive', 'Aa', 'Match case'],
  ['wholeWord', 'ab', 'Whole word']
] as const;

export const TABLE_ROW =
  'grid grid-cols-[minmax(0,1fr)_minmax(0,1fr)_auto_2rem] items-center gap-2 px-3';

export function RuleListEditor({ rules, onChange }: RuleListEditorProps) {
  const confirm = useConfirm();
  const remove = async (index: number) => {
    const rule = rules[index];
    const label = rule.pattern || rule.replacement;
    if (
      label &&
      !(await confirm({
        title: 'Delete Rule',
        description: `Delete the rule for “${label}”?`
      }))
    )
      return;
    onChange(rules.filter((_, i) => i !== index));
  };
  const update = (index: number, patch: Partial<ReplaceRule>) =>
    onChange(
      rules.map((rule, i) => (i === index ? { ...rule, ...patch } : rule))
    );

  return (
    <div className="flex flex-col gap-3">
      {rules.length === 0 ? (
        <EmptyList>No rules yet.</EmptyList>
      ) : (
        <div className="overflow-hidden rounded-lg border border-border/40 bg-background/30">
          <div
            className={`${TABLE_ROW} bg-muted/40 py-2 text-xs font-medium text-muted-foreground`}
          >
            <span>Find</span>
            <span>Replace with</span>
            <span className="w-25">Options</span>
            <span />
          </div>
          {rules.map((rule, index) => (
            <div
              key={index}
              className={`${TABLE_ROW} border-t border-border/40 py-2`}
            >
              <Input
                value={rule.pattern}
                aria-label={`Find, rule ${index + 1}`}
                className="h-8 font-mono"
                onChange={(event) =>
                  update(index, { pattern: event.target.value })
                }
              />
              <Input
                value={rule.replacement}
                aria-label={`Replace with, rule ${index + 1}`}
                placeholder="(remove)"
                className="h-8 font-mono"
                onChange={(event) =>
                  update(index, { replacement: event.target.value })
                }
              />
              <div className="flex w-25 gap-0.5">
                {RULE_FLAGS.map(([flag, glyph, title]) => (
                  <Button
                    key={flag}
                    size="icon-sm"
                    variant={rule[flag] ? 'secondary' : 'ghost'}
                    aria-pressed={rule[flag]}
                    aria-label={title}
                    title={title}
                    className={`font-mono text-xs ${rule[flag] ? 'text-primary' : 'text-muted-foreground'}`}
                    onClick={() => update(index, { [flag]: !rule[flag] })}
                  >
                    {glyph}
                  </Button>
                ))}
              </div>
              <Button
                variant="ghost"
                size="icon-sm"
                aria-label={`Remove rule ${index + 1}`}
                onClick={() => void remove(index)}
              >
                <Trash2 />
              </Button>
            </div>
          ))}
        </div>
      )}
      <Button
        variant="outline"
        size="sm"
        className="self-start"
        onClick={() => onChange([...rules, { ...emptyRule }])}
      >
        <Plus /> Add Rule
      </Button>
    </div>
  );
}
