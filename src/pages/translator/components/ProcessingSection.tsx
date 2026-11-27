import { ChevronDown, ChevronUp } from 'lucide-react';

import { Button } from '@/components/ui/button';
import { Switch } from '@/components/ui/switch';
import { cn } from '@/lib/utils';
import { SettingsSection } from '@/pages/settings/components/SettingsSection';
import {
  NumberInput,
  OptionSelect
} from '@/pages/translator/components/fields';
import {
  PROCESSOR_LABELS,
  type NormalizeForm,
  type ProcessorConfig
} from '@/types/translator';

const NORMALIZE_OPTIONS = (['nfkc', 'nfc', 'nfd', 'nfkd'] as const).map(
  (form) => [form, form.toUpperCase()] as const
);

interface ProcessingSectionProps {
  processors: ProcessorConfig[];
  onChange: (processors: ProcessorConfig[]) => void;
}

export function ProcessingSection({
  processors,
  onChange
}: ProcessingSectionProps) {
  const update = (index: number, patch: Partial<ProcessorConfig>) =>
    onChange(processors.map((p, i) => (i === index ? { ...p, ...patch } : p)));
  const move = (index: number, delta: number) => {
    const target = index + delta;
    if (target < 0 || target >= processors.length) return;
    const next = [...processors];
    [next[index], next[target]] = [next[target], next[index]];
    onChange(next);
  };
  const enabledCount = processors.filter((p) => p.enabled).length;

  return (
    <SettingsSection
      title="Text Processing"
      description={`Cleans hooked text before translation. Steps run top to bottom; ${enabledCount} of ${processors.length} enabled.`}
    >
      <ol className="grid grid-cols-1 gap-2 xl:grid-cols-2">
        {processors.map((processor, index) => (
          <li
            key={processor.kind}
            className={cn(
              'flex min-h-14 items-center gap-3 rounded-lg border border-border/40 bg-background/30 py-2 pr-3 pl-2 transition-opacity',
              !processor.enabled && 'opacity-60'
            )}
          >
            <div className="flex flex-col">
              <Button
                variant="ghost"
                size="icon-xs"
                aria-label="Move up"
                disabled={index === 0}
                onClick={() => move(index, -1)}
              >
                <ChevronUp />
              </Button>
              <Button
                variant="ghost"
                size="icon-xs"
                aria-label="Move down"
                disabled={index === processors.length - 1}
                onClick={() => move(index, 1)}
              >
                <ChevronDown />
              </Button>
            </div>
            <span className="w-5 shrink-0 text-right text-xs text-muted-foreground tabular-nums">
              {index + 1}
            </span>
            <label
              htmlFor={`processor-${processor.kind}`}
              className="min-w-0 flex-1 cursor-pointer text-sm leading-snug"
            >
              {PROCESSOR_LABELS[processor.kind]}
            </label>
            <ProcessorOptions
              processor={processor}
              onChange={(patch) => update(index, patch)}
            />
            <Switch
              id={`processor-${processor.kind}`}
              checked={processor.enabled}
              onCheckedChange={(enabled) => update(index, { enabled })}
            />
          </li>
        ))}
      </ol>
    </SettingsSection>
  );
}

function ProcessorOptions({
  processor,
  onChange
}: {
  processor: ProcessorConfig;
  onChange: (patch: Partial<ProcessorConfig>) => void;
}) {
  switch (processor.kind) {
    case 'normalize':
      return (
        <OptionSelect
          label="Normalization form"
          value={processor.form}
          options={NORMALIZE_OPTIONS}
          className="w-24"
          onChange={(form: NormalizeForm) => onChange({ form })}
        />
      );
    case 'dedupChars':
    case 'dedupLines':
      return (
        <NumberInput
          label="Repeat count"
          value={processor.repeat}
          min={1}
          fallback={1}
          suffix="×"
          className="w-20"
          onChange={(repeat) => onChange({ repeat })}
        />
      );
    case 'lineCount':
      return (
        <div className="flex items-center gap-2">
          <OptionSelect
            label="Which lines"
            value={processor.fromEnd ? 'end' : 'start'}
            options={[
              ['start', 'First'],
              ['end', 'Last']
            ]}
            className="w-24"
            onChange={(side) => onChange({ fromEnd: side === 'end' })}
          />
          <NumberInput
            label="Line count"
            value={processor.lineCount}
            min={1}
            fallback={1}
            className="w-16"
            onChange={(lineCount) => onChange({ lineCount })}
          />
        </div>
      );
    default:
      return null;
  }
}
