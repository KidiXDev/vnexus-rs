import type { ReactNode } from 'react';
import { Plus, Trash2 } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { EmptyList } from '@/pages/translator/components/fields';
import { TABLE_ROW } from '@/pages/translator/components/RuleListEditor';
import type { NounEntry } from '@/types/translator';

interface NounListEditorProps {
  nouns: NounEntry[];
  onChange: (nouns: NounEntry[]) => void;
  actions?: ReactNode;
}

const emptyNoun: NounEntry = { source: '', target: '', note: '' };

export function NounListEditor({
  nouns,
  onChange,
  actions
}: NounListEditorProps) {
  const update = (index: number, patch: Partial<NounEntry>) =>
    onChange(
      nouns.map((noun, i) => (i === index ? { ...noun, ...patch } : noun))
    );

  return (
    <div className="flex flex-col gap-3">
      {nouns.length === 0 ? (
        <EmptyList>No proper nouns yet.</EmptyList>
      ) : (
        <div className="overflow-hidden rounded-lg border border-border/40 bg-background/30">
          <div
            className={`${TABLE_ROW} bg-muted/40 py-2 text-xs font-medium text-muted-foreground`}
          >
            <span>Original</span>
            <span>Translation</span>
            <span className="w-32">Note</span>
            <span />
          </div>
          {nouns.map((noun, index) => (
            <div
              key={index}
              className={`${TABLE_ROW} border-t border-border/40 py-2`}
            >
              <Input
                value={noun.source}
                aria-label={`Original, entry ${index + 1}`}
                className="h-8"
                onChange={(event) =>
                  update(index, { source: event.target.value })
                }
              />
              <Input
                value={noun.target}
                aria-label={`Translation, entry ${index + 1}`}
                className="h-8"
                onChange={(event) =>
                  update(index, { target: event.target.value })
                }
              />
              <Input
                value={noun.note}
                aria-label={`Note, entry ${index + 1}`}
                placeholder="Optional"
                className="h-8 w-32"
                onChange={(event) =>
                  update(index, { note: event.target.value })
                }
              />
              <Button
                variant="ghost"
                size="icon-sm"
                aria-label={`Remove entry ${index + 1}`}
                onClick={() => onChange(nouns.filter((_, i) => i !== index))}
              >
                <Trash2 />
              </Button>
            </div>
          ))}
        </div>
      )}
      <div className="flex flex-wrap gap-2">
        <Button
          variant="outline"
          size="sm"
          onClick={() => onChange([...nouns, { ...emptyNoun }])}
        >
          <Plus /> Add entry
        </Button>
        {actions}
      </div>
    </div>
  );
}
