import { X } from 'lucide-react';
import type { KeyboardEvent } from 'react';

import {
  InputGroup,
  InputGroupAddon,
  InputGroupButton,
  InputGroupInput
} from '@/components/ui/input-group';

const MODIFIER_KEYS = new Set(['Control', 'Shift', 'Alt', 'Meta', 'OS']);

function acceleratorFrom(event: KeyboardEvent): string | null {
  if (MODIFIER_KEYS.has(event.key)) return null;
  const key = /^(Key|Digit)[A-Z0-9]$/u.test(event.code)
    ? event.code.slice(-1)
    : event.code;
  return [
    event.ctrlKey && 'Ctrl',
    event.altKey && 'Alt',
    event.shiftKey && 'Shift',
    event.metaKey && 'Super',
    key
  ]
    .filter(Boolean)
    .join('+');
}

export function ShortcutInput({
  id,
  label,
  value,
  onChange
}: {
  id: string;
  label: string;
  value: string | undefined;
  onChange: (value: string | null) => void;
}) {
  return (
    <InputGroup className="w-48 shrink-0">
      <InputGroupInput
        id={id}
        readOnly
        value={value ?? ''}
        placeholder="Press keys…"
        className="cursor-pointer font-mono text-xs caret-transparent"
        onKeyDown={(event) => {
          if (event.key === 'Tab') return;
          event.preventDefault();
          const plain =
            !event.ctrlKey &&
            !event.altKey &&
            !event.shiftKey &&
            !event.metaKey;
          if (plain && (event.key === 'Backspace' || event.key === 'Delete')) {
            onChange(null);
            return;
          }
          if (plain && event.key === 'Escape') {
            event.currentTarget.blur();
            return;
          }
          const accelerator = acceleratorFrom(event);
          if (accelerator) onChange(accelerator);
        }}
      />
      {value && (
        <InputGroupAddon align="inline-end">
          <InputGroupButton
            size="icon-xs"
            aria-label={`Clear ${label} shortcut`}
            onClick={() => onChange(null)}
          >
            <X />
          </InputGroupButton>
        </InputGroupAddon>
      )}
    </InputGroup>
  );
}
