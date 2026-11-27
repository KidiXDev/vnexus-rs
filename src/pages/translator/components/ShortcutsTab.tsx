import { X } from 'lucide-react';
import type { KeyboardEvent } from 'react';

import { FieldError } from '@/components/ui/field';
import {
  InputGroup,
  InputGroupAddon,
  InputGroupButton,
  InputGroupInput
} from '@/components/ui/input-group';
import {
  SettingRow,
  SettingsSection
} from '@/pages/settings/components/SettingsSection';
import {
  TRANSLATOR_ACTION_LABELS,
  type TranslatorAction,
  type TranslatorConfig
} from '@/types/translator';

const GROUPS: {
  title: string;
  description: string;
  actions: TranslatorAction[];
}[] = [
  {
    title: 'Translator',
    description: 'Attach to the running game.',
    actions: ['toggleTranslator']
  },
  {
    title: 'Overlay',
    description: 'Control the floating window.',
    actions: [
      'toggleOverlay',
      'toggleClickThrough',
      'toggleOriginal',
      'toggleLock'
    ]
  },
  {
    title: 'Translation',
    description: 'Act on the current line.',
    actions: [
      'togglePause',
      'retranslate',
      'copyOriginal',
      'copyTranslation',
      'resetContext'
    ]
  },
  {
    title: 'Text Hook',
    description: 'Fix what is being read.',
    actions: ['selectText', 'selectProcess', 'openHistory']
  },
  {
    title: 'Magpie',
    description: 'Toggle window upscaling.',
    actions: ['magpieFullscreen', 'magpieWindowed']
  }
];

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

function ShortcutInput({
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

export function ShortcutsTab({
  config,
  hotkeyErrors,
  onChange
}: {
  config: TranslatorConfig;
  hotkeyErrors: string[];
  onChange: (config: TranslatorConfig) => void;
}) {
  const setHotkey = (action: TranslatorAction, value: string | null) => {
    const hotkeys = { ...config.hotkeys };
    if (value) hotkeys[action] = value;
    else delete hotkeys[action];
    onChange({ ...config, hotkeys });
  };

  return (
    <div className="flex flex-col gap-6">
      {hotkeyErrors.length > 0 && (
        <FieldError className="rounded-lg border border-destructive/30 bg-destructive/5 px-4 py-3">
          These shortcuts could not be registered: {hotkeyErrors.join(', ')}
        </FieldError>
      )}
      <div className="grid grid-cols-1 gap-6 xl:grid-cols-2">
        {GROUPS.map((group) => (
          <SettingsSection
            key={group.title}
            title={group.title}
            description={group.description}
          >
            {group.actions.map((action) => (
              <SettingRow
                key={action}
                id={`hotkey-${action}`}
                title={TRANSLATOR_ACTION_LABELS[action]}
              >
                <ShortcutInput
                  id={`hotkey-${action}`}
                  label={TRANSLATOR_ACTION_LABELS[action]}
                  value={config.hotkeys[action]}
                  onChange={(value) => setHotkey(action, value)}
                />
              </SettingRow>
            ))}
          </SettingsSection>
        ))}
      </div>
    </div>
  );
}
