import { Switch } from '@/components/ui/switch';
import {
  SettingRow,
  SettingsSection
} from '@/pages/settings/components/SettingsSection';
import {
  NumberInput,
  OptionSelect
} from '@/pages/translator/components/fields';
import {
  type MagpieEffect,
  TRANSLATOR_LANGUAGES,
  type TranslatorConfig
} from '@/types/translator';

export const LANGUAGE_OPTIONS = TRANSLATOR_LANGUAGES.map(
  ({ code, name }) => [code, name] as const
);

export const SOURCE_OPTIONS = [
  ['auto', 'Auto-detect'] as const,
  ...LANGUAGE_OPTIONS
];

const CODEPAGE_OPTIONS = [
  ['932', 'Shift-JIS (Japanese)'],
  ['936', 'GBK (Chinese)'],
  ['950', 'Big5 (Traditional Chinese)'],
  ['949', 'EUC-KR (Korean)'],
  ['65001', 'UTF-8']
] as const;

const MAGPIE_OPTIONS = [
  ['bilinear', 'Bilinear'],
  ['bicubic', 'Bicubic'],
  ['anime4k-upscale-s', 'Anime4K'],
  ['cunny-nvl-fast', 'CuNNy']
] as const satisfies readonly (readonly [MagpieEffect, string])[];

export function GeneralTab({
  config,
  onChange
}: {
  config: TranslatorConfig;
  onChange: (config: TranslatorConfig) => void;
}) {
  const patchHook = (hook: Partial<TranslatorConfig['hook']>) =>
    onChange({ ...config, hook: { ...config.hook, ...hook } });
  const patchMagpie = (magpie: Partial<TranslatorConfig['magpie']>) =>
    onChange({ ...config, magpie: { ...config.magpie, ...magpie } });

  return (
    <div className="grid grid-cols-1 gap-6 xl:grid-cols-2">
      <SettingsSection
        title="Languages"
        description="Defaults for every game. Games can override these."
      >
        <SettingRow
          id="source-lang"
          title="Source Language"
          description="The language the game is written in."
        >
          <OptionSelect
            id="source-lang"
            value={config.sourceLang}
            options={SOURCE_OPTIONS}
            onChange={(sourceLang) => onChange({ ...config, sourceLang })}
          />
        </SettingRow>
        <SettingRow
          id="target-lang"
          title="Target Language"
          description="The language translations are written in."
        >
          <OptionSelect
            id="target-lang"
            value={config.targetLang}
            options={LANGUAGE_OPTIONS}
            onChange={(targetLang) => onChange({ ...config, targetLang })}
          />
        </SettingRow>
      </SettingsSection>

      <SettingsSection
        title="Text Hook"
        description="How text is read from the game process."
      >
        <SettingRow
          id="auto-open-picker"
          title="Open Thread Picker Automatically"
          description="Ask which text thread to use when none is saved yet."
        >
          <Switch
            id="auto-open-picker"
            checked={config.hook.autoOpenPicker}
            onCheckedChange={(autoOpenPicker) => patchHook({ autoOpenPicker })}
          />
        </SettingRow>
        <SettingRow
          id="flush-delay"
          title="Text Flush Delay"
          description="Wait this long for a sentence to finish arriving."
        >
          <NumberInput
            id="flush-delay"
            value={config.hook.flushDelayMs}
            min={10}
            max={10000}
            step={50}
            suffix="ms"
            fallback={500}
            onChange={(flushDelayMs) => patchHook({ flushDelayMs })}
          />
        </SettingRow>
        <SettingRow
          id="codepage"
          title="Text Encoding"
          description="Used for games that output non-Unicode text."
        >
          <OptionSelect
            id="codepage"
            value={String(config.hook.codepage)}
            options={CODEPAGE_OPTIONS}
            onChange={(codepage) => patchHook({ codepage: Number(codepage) })}
          />
        </SettingRow>
      </SettingsSection>

      <SettingsSection
        title="Line Filter"
        description="Skip lines that are not worth translating."
      >
        <SettingRow
          id="skip-punctuation"
          title="Skip Punctuation-only Lines"
          description="Ignore lines such as “……” or “！？”."
        >
          <Switch
            id="skip-punctuation"
            checked={config.skipPunctuationOnly}
            onCheckedChange={(skipPunctuationOnly) =>
              onChange({ ...config, skipPunctuationOnly })
            }
          />
        </SettingRow>
        <SettingRow
          id="min-length"
          title="Minimum Length"
          description="Shorter lines are shown but not translated."
        >
          <NumberInput
            id="min-length"
            value={config.minLength}
            min={0}
            suffix="chars"
            className="w-32"
            onChange={(minLength) => onChange({ ...config, minLength })}
          />
        </SettingRow>
        <SettingRow
          id="max-length"
          title="Maximum Length"
          description="Longer lines are shortened and not translated."
        >
          <NumberInput
            id="max-length"
            value={config.maxLength}
            min={1}
            suffix="chars"
            fallback={1}
            className="w-32"
            onChange={(maxLength) => onChange({ ...config, maxLength })}
          />
        </SettingRow>
      </SettingsSection>

      <SettingsSection
        title="Magpie"
        description="Upscale the game window while you play."
      >
        <SettingRow
          id="magpie-mode"
          title="Scaling Mode"
          description="The upscaling algorithm Magpie applies."
        >
          <OptionSelect
            id="magpie-mode"
            value={config.magpie.effect}
            options={MAGPIE_OPTIONS}
            onChange={(effect) =>
              patchMagpie({ effect: effect as MagpieEffect })
            }
          />
        </SettingRow>
        <SettingRow
          id="magpie-auto"
          title="Scale on Launch"
          description="Start scaling once the game window appears."
        >
          <Switch
            id="magpie-auto"
            checked={config.magpie.autoScale}
            onCheckedChange={(autoScale) => patchMagpie({ autoScale })}
          />
        </SettingRow>
        <SettingRow
          id="magpie-windowed"
          title="Windowed Mode"
          description="Scale inside a window instead of fullscreen."
        >
          <Switch
            id="magpie-windowed"
            checked={config.magpie.windowed}
            onCheckedChange={(windowed) => patchMagpie({ windowed })}
          />
        </SettingRow>
      </SettingsSection>
    </div>
  );
}
