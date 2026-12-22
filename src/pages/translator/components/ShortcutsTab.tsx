import { ShortcutInput } from '@/components/ShortcutInput';
import { FieldError } from '@/components/ui/field';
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
