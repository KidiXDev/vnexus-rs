import { Input } from '@/components/ui/input';
import { Switch } from '@/components/ui/switch';
import {
  originalStyle,
  panelStyle,
  translationStyle
} from '@/overlay/overlay-style';
import {
  SettingRow,
  SettingsSection
} from '@/pages/settings/components/SettingsSection';
import {
  ColorInput,
  NumberInput,
  OptionSelect
} from '@/pages/translator/components/fields';
import type {
  OverlayConfig,
  ProviderConfig,
  GrowDirection,
  TextEffect,
  ToolbarPosition
} from '@/types/translator';

interface OverlaySectionProps {
  overlay: OverlayConfig;
  providers: ProviderConfig[];
  onChange: (overlay: OverlayConfig) => void;
}

type OverlayToggle =
  | 'showOriginal'
  | 'showProviderName'
  | 'originalFirst'
  | 'centered'
  | 'alwaysOnTop'
  | 'followWindow'
  | 'clickThrough'
  | 'lockToolbar';

const BEHAVIOR_TOGGLES: [OverlayToggle, string, string][] = [
  ['showOriginal', 'Show Original Text', 'Display the hooked line.'],
  ['originalFirst', 'Original First', 'Place it above translations.'],
  ['showProviderName', 'Provider Names', 'Label each translation.'],
  ['centered', 'Center Text', 'Align lines to the middle.'],
  ['alwaysOnTop', 'Always on Top', 'Keep above the game window.'],
  ['followWindow', 'Follow Game Window', 'Move along with the game.'],
  ['clickThrough', 'Click-Through', 'Clicks pass to the game.'],
  ['lockToolbar', 'Pin Toolbar', 'Show it without hovering.']
];

const GROW_DIRECTION_OPTIONS: ReadonlyArray<readonly [GrowDirection, string]> =
  [
    ['down', 'Downward'],
    ['up', 'Upward']
  ];

const TOOLBAR_POSITION_OPTIONS: ReadonlyArray<
  readonly [ToolbarPosition, string]
> = [
  ['top', 'Top'],
  ['bottom', 'Bottom']
];

const EFFECT_OPTIONS: ReadonlyArray<readonly [TextEffect, string]> = [
  ['none', 'None'],
  ['shadow', 'Shadow'],
  ['stroke', 'Outline']
];

const SAMPLE_TRANSLATIONS = [
  'Hello. Nice weather today, isn’t it?',
  'Hi there. The weather sure is nice today.'
];

export function OverlaySection({
  overlay,
  providers,
  onChange
}: OverlaySectionProps) {
  const patch = (value: Partial<OverlayConfig>) =>
    onChange({ ...overlay, ...value });

  return (
    <div className="grid grid-cols-1 items-start gap-6 lg:grid-cols-[minmax(0,1fr)_22rem]">
      <div className="flex flex-col gap-6">
        <SettingsSection
          title="Text"
          description="Translation colors are set per provider."
        >
          <SettingRow
            id="original-font"
            title="Original Font"
            description="Font family for the hooked text."
          >
            <Input
              id="original-font"
              value={overlay.originalFont}
              placeholder="Default"
              className="w-48"
              onChange={(event) => patch({ originalFont: event.target.value })}
            />
          </SettingRow>
          <SettingRow
            id="original-size"
            title="Original Size"
            description="Text size and color of the hooked line."
          >
            <div className="flex gap-2">
              <NumberInput
                id="original-size"
                value={overlay.originalSize}
                min={8}
                max={96}
                suffix="px"
                fallback={16}
                className="w-24"
                onChange={(originalSize) => patch({ originalSize })}
              />
              <ColorInput
                label="Original text color"
                value={overlay.originalColor}
                onChange={(originalColor) => patch({ originalColor })}
              />
            </div>
          </SettingRow>
          <SettingRow
            id="translation-font"
            title="Translation Font"
            description="Font family for translated text."
          >
            <Input
              id="translation-font"
              value={overlay.translationFont}
              placeholder="Default"
              className="w-48"
              onChange={(event) =>
                patch({ translationFont: event.target.value })
              }
            />
          </SettingRow>
          <SettingRow
            id="translation-size"
            title="Translation Size"
            description="Text size of every translation."
          >
            <NumberInput
              id="translation-size"
              value={overlay.translationSize}
              min={8}
              max={96}
              suffix="px"
              fallback={20}
              className="w-24"
              onChange={(translationSize) => patch({ translationSize })}
            />
          </SettingRow>
        </SettingsSection>

        <SettingsSection
          title="Effect and Background"
          description="Keep text readable over any scene."
        >
          <SettingRow
            id="text-effect"
            title="Text Effect"
            description="Shadow or outline drawn around text."
          >
            <div className="flex gap-2">
              <OptionSelect
                id="text-effect"
                value={overlay.effect}
                options={EFFECT_OPTIONS}
                className="w-28"
                onChange={(effect) => patch({ effect })}
              />
              <ColorInput
                label="Effect color"
                value={overlay.effectColor}
                onChange={(effectColor) => patch({ effectColor })}
              />
            </div>
          </SettingRow>
          <SettingRow
            id="effect-width"
            title="Effect Strength"
            description="Size of the shadow or outline."
          >
            <NumberInput
              id="effect-width"
              value={overlay.effectWidth}
              min={0}
              max={1}
              step={0.05}
              suffix="em"
              className="w-24"
              onChange={(effectWidth) => patch({ effectWidth })}
            />
          </SettingRow>
          <SettingRow
            id="background-opacity"
            title="Background"
            description="Opacity and color behind the text."
          >
            <div className="flex gap-2">
              <NumberInput
                id="background-opacity"
                value={overlay.backgroundOpacity}
                min={0}
                max={100}
                suffix="%"
                className="w-24"
                onChange={(backgroundOpacity) => patch({ backgroundOpacity })}
              />
              <ColorInput
                label="Background color"
                value={overlay.backgroundColor}
                onChange={(backgroundColor) => patch({ backgroundColor })}
              />
            </div>
          </SettingRow>
          <SettingRow
            id="auto-hide"
            title="Auto-Hide"
            description="Hide after this many idle seconds. 0 keeps it visible."
          >
            <NumberInput
              id="auto-hide"
              value={overlay.autoHideSeconds}
              min={0}
              suffix="s"
              className="w-24"
              onChange={(autoHideSeconds) => patch({ autoHideSeconds })}
            />
          </SettingRow>
        </SettingsSection>

        <SettingsSection
          title="Behavior"
          description="How the floating window sits over the game."
        >
          <SettingRow
            id="toolbar-position"
            title="Toolbar Position"
            description="Place the toolbar above or below the text."
          >
            <OptionSelect
              id="toolbar-position"
              value={overlay.toolbarPosition}
              options={TOOLBAR_POSITION_OPTIONS}
              className="w-28"
              onChange={(toolbarPosition) => patch({ toolbarPosition })}
            />
          </SettingRow>
          <div className="grid grid-cols-1 gap-x-8 gap-y-5 md:grid-cols-2">
            {BEHAVIOR_TOGGLES.map(([key, title, description]) => (
              <SettingRow
                key={key}
                id={`overlay-${key}`}
                title={title}
                description={description}
              >
                <Switch
                  id={`overlay-${key}`}
                  checked={overlay[key]}
                  onCheckedChange={(value) => patch({ [key]: value })}
                />
              </SettingRow>
            ))}
          </div>
        </SettingsSection>

        <SettingsSection
          title="Auto Height"
          description="Resize the window to fit the text with a smooth animation."
        >
          <SettingRow
            id="auto-height"
            title="Auto Height"
            description="Grow and shrink the window with the text."
          >
            <Switch
              id="auto-height"
              checked={overlay.autoHeight}
              onCheckedChange={(autoHeight) => patch({ autoHeight })}
            />
          </SettingRow>
          <SettingRow
            id="grow-direction"
            title="Grow Direction"
            description="Which edge moves while the opposite edge stays put."
          >
            <OptionSelect
              id="grow-direction"
              value={overlay.growDirection}
              options={GROW_DIRECTION_OPTIONS}
              disabled={!overlay.autoHeight}
              className="w-32"
              onChange={(growDirection) => patch({ growDirection })}
            />
          </SettingRow>
          <SettingRow
            id="grow-delay"
            title="Grow Delay"
            description="Wait before growing for longer text."
          >
            <NumberInput
              id="grow-delay"
              value={overlay.growDelayMs}
              min={0}
              max={10000}
              step={50}
              suffix="ms"
              disabled={!overlay.autoHeight}
              className="w-28"
              onChange={(growDelayMs) => patch({ growDelayMs })}
            />
          </SettingRow>
          <SettingRow
            id="shrink-delay"
            title="Shrink Delay"
            description="Wait before shrinking so short lines don't cause a bounce."
          >
            <NumberInput
              id="shrink-delay"
              value={overlay.shrinkDelayMs}
              min={0}
              max={10000}
              step={50}
              suffix="ms"
              disabled={!overlay.autoHeight}
              className="w-28"
              onChange={(shrinkDelayMs) => patch({ shrinkDelayMs })}
            />
          </SettingRow>
        </SettingsSection>
      </div>

      <OverlayPreview overlay={overlay} providers={providers} />
    </div>
  );
}

function OverlayPreview({
  overlay,
  providers
}: Pick<OverlaySectionProps, 'overlay' | 'providers'>) {
  const shown = providers.filter((provider) => provider.enabled).slice(0, 2);
  const original = overlay.showOriginal && (
    <p
      key="original"
      className="m-0 leading-snug"
      style={originalStyle(overlay)}
    >
      こんにちは。今日はいい天気ですね。
    </p>
  );
  const translations = (shown.length > 0 ? shown : providers.slice(0, 1)).map(
    (provider, index) => (
      <p
        key={provider.id}
        className="m-0 leading-snug"
        style={translationStyle(overlay, provider.color)}
      >
        {overlay.showProviderName && (
          <span className="mr-1 opacity-60">{provider.name}:</span>
        )}
        {SAMPLE_TRANSLATIONS[index]}
      </p>
    )
  );

  return (
    <SettingsSection
      title="Preview"
      description="Updates as you change settings."
      className="lg:sticky lg:top-8"
    >
      <div className="flex min-h-48 items-end rounded-lg bg-linear-to-br from-sky-800 via-indigo-900 to-rose-900 p-3 pt-20">
        <div
          className="flex w-full flex-col gap-1 rounded-md p-3"
          style={panelStyle(overlay)}
        >
          {overlay.originalFirst
            ? [original, ...translations]
            : [...translations, original]}
        </div>
      </div>
    </SettingsSection>
  );
}
