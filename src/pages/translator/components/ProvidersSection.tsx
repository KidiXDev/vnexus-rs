import { useQuery } from '@tanstack/react-query';
import {
  Bot,
  ChevronDown,
  FlaskConical,
  Globe,
  KeyRound,
  Lock,
  Plus,
  Power,
  PowerOff,
  RotateCcw,
  Trash2
} from 'lucide-react';
import { useState, type ReactNode } from 'react';
import { toast } from 'sonner';

import { ActionContextMenu } from '@/components/ActionContextMenu';
import { useConfirm } from '@/components/ConfirmProvider';
import { PendingLabel } from '@/components/PendingLabel';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent } from '@/components/ui/card';
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger
} from '@/components/ui/dropdown-menu';
import { Input } from '@/components/ui/input';
import {
  InputGroup,
  InputGroupAddon,
  InputGroupInput
} from '@/components/ui/input-group';
import { Switch } from '@/components/ui/switch';
import { Textarea } from '@/components/ui/textarea';
import { api, errorMessage } from '@/lib/api';
import { cn } from '@/lib/utils';
import { SettingRow } from '@/pages/settings/components/SettingsSection';
import {
  EmptyList,
  SliderField,
  StackedField
} from '@/pages/translator/components/fields';
import type {
  OpenAiConfig,
  ProviderConfig,
  ProviderKeyStatus
} from '@/types/translator';

interface ProvidersSectionProps {
  providers: ProviderConfig[];
  keyStatuses: ProviderKeyStatus[];
  onChange: (providers: ProviderConfig[]) => void;
  onKeyChange: () => void;
}

interface LlmPreset {
  id: string | null;
  name: string;
  baseUrl: string;
}

const LLM_PRESETS: LlmPreset[] = [
  { id: 'openai', name: 'OpenAI', baseUrl: 'https://api.openai.com/v1' },
  { id: 'deepseek', name: 'DeepSeek', baseUrl: 'https://api.deepseek.com/v1' },
  {
    id: 'openrouter',
    name: 'OpenRouter',
    baseUrl: 'https://openrouter.ai/api/v1'
  },
  {
    id: 'gemini',
    name: 'Gemini',
    baseUrl:
      'https://generativelanguage.googleapis.com/v1beta/openai/chat/completions'
  },
  { id: 'ollama', name: 'Ollama', baseUrl: 'http://localhost:11434/v1' },
  { id: null, name: 'Custom LLM', baseUrl: '' }
];

function presetOf(openai: OpenAiConfig): LlmPreset | undefined {
  return openai.preset
    ? LLM_PRESETS.find((preset) => preset.id === openai.preset)
    : undefined;
}

const PROVIDER_COLORS = [
  '#7dd3fc',
  '#a78bfa',
  '#f9a8d4',
  '#86efac',
  '#fcd34d',
  '#fdba74'
];

const PROMPT_VARIABLES = [
  '{sentence}',
  '{srclang}',
  '{tgtlang}',
  '{contextOriginal[N]}',
  '{contextTranslation[N]}',
  '{DictWithPrompt[…]}'
];

const defaultOpenAi: OpenAiConfig = {
  preset: null,
  baseUrl: '',
  model: '',
  systemPrompt: '',
  userPrompt: '',
  temperature: 0,
  topP: 0.3,
  maxTokens: 1024,
  stream: true,
  contextTurns: 0
};

async function testProvider(provider: ProviderConfig) {
  try {
    const result = await api.testProvider(provider.id);
    toast.success(`${provider.name}: ${result}`);
  } catch (error) {
    toast.error(errorMessage(error));
  }
}

function describe(provider: ProviderConfig): string {
  if (provider.kind === 'google') return 'Google Translate';
  return provider.openai.model || 'OpenAI-compatible';
}

export function ProvidersSection({
  providers,
  keyStatuses,
  onChange,
  onKeyChange
}: ProvidersSectionProps) {
  const confirm = useConfirm();
  const [selectedId, setSelectedId] = useState(providers[0]?.id);
  const selected =
    providers.find((provider) => provider.id === selectedId) ?? providers[0];

  const update = (id: string, patch: Partial<ProviderConfig>) =>
    onChange(
      providers.map((provider) =>
        provider.id === id ? { ...provider, ...patch } : provider
      )
    );

  const add = (provider: ProviderConfig) => {
    onChange([...providers, provider]);
    setSelectedId(provider.id);
  };

  const remove = async (provider: ProviderConfig) => {
    const confirmed = await confirm({
      title: 'Delete Provider',
      description: `Delete ${provider.name || 'this provider'}? Its saved API key is deleted too. This cannot be undone.`
    });
    if (!confirmed) return;
    onChange(providers.filter((entry) => entry.id !== provider.id));
    void api.setProviderKey(provider.id, null).then(onKeyChange, () => {});
  };

  const nextColor = PROVIDER_COLORS[providers.length % PROVIDER_COLORS.length];

  return (
    <div className="grid grid-cols-1 gap-6 lg:grid-cols-[18rem_minmax(0,1fr)]">
      <Card className="glassmorphism border-border/30 lg:sticky lg:top-8 lg:self-start">
        <CardContent className="flex flex-col gap-4">
          <div className="flex items-center justify-between gap-2">
            <div className="flex flex-col gap-1">
              <h2 className="font-heading text-base font-medium">Providers</h2>
              <p className="text-sm text-muted-foreground">
                Enabled providers translate in parallel.
              </p>
            </div>
            <AddProviderMenu
              hasGoogle={providers.some((p) => p.kind === 'google')}
              color={nextColor}
              onAdd={add}
            />
          </div>
          {providers.length === 0 ? (
            <EmptyList>Add a provider to start translating.</EmptyList>
          ) : (
            <nav aria-label="Providers" className="flex flex-col gap-1">
              {providers.map((provider) => (
                <ActionContextMenu
                  key={provider.id}
                  className={cn(
                    'flex items-center gap-3 rounded-lg border px-3 py-2.5 transition-colors',
                    provider.id === selected?.id
                      ? 'border-border/40 bg-background/60 shadow-xs'
                      : 'border-transparent hover:bg-muted/50'
                  )}
                  actions={[
                    {
                      label: provider.enabled ? 'Disable' : 'Enable',
                      icon: provider.enabled ? PowerOff : Power,
                      onSelect: () =>
                        update(provider.id, { enabled: !provider.enabled })
                    },
                    {
                      label: 'Test',
                      icon: FlaskConical,
                      onSelect: () => void testProvider(provider)
                    },
                    {
                      label: 'Delete',
                      icon: Trash2,
                      destructive: true,
                      separated: true,
                      onSelect: () => void remove(provider)
                    }
                  ]}
                >
                  <button
                    type="button"
                    aria-current={provider.id === selected?.id}
                    aria-label={`${provider.name || 'Untitled'}, ${describe(provider)}`}
                    onClick={() => setSelectedId(provider.id)}
                    className="flex min-w-0 flex-1 items-center gap-3 text-left"
                  >
                    <span
                      aria-hidden="true"
                      className="size-2.5 shrink-0 rounded-full"
                      style={{ backgroundColor: provider.color }}
                    />
                    <span className="flex min-w-0 flex-col">
                      <span className="truncate text-sm font-medium">
                        {provider.name || 'Untitled'}
                      </span>
                      <span className="truncate text-xs text-muted-foreground">
                        {describe(provider)}
                      </span>
                    </span>
                  </button>
                  <Switch
                    size="sm"
                    checked={provider.enabled}
                    aria-label={`Enable ${provider.name}`}
                    onCheckedChange={(enabled) =>
                      update(provider.id, { enabled })
                    }
                  />
                </ActionContextMenu>
              ))}
            </nav>
          )}
        </CardContent>
      </Card>

      {selected && (
        <ProviderDetail
          key={selected.id}
          provider={selected}
          hasKey={keyStatuses.some(
            (status) => status.providerId === selected.id && status.hasKey
          )}
          onUpdate={(patch) => update(selected.id, patch)}
          onRemove={() => void remove(selected)}
          onKeyChange={onKeyChange}
        />
      )}
    </div>
  );
}

function AddProviderMenu({
  hasGoogle,
  color,
  onAdd
}: {
  hasGoogle: boolean;
  color: string;
  onAdd: (provider: ProviderConfig) => void;
}) {
  const addLlm = (preset: LlmPreset) =>
    onAdd({
      id: `llm-${Date.now()}`,
      kind: 'openAi',
      name: preset.name,
      enabled: true,
      color,
      openai: { ...defaultOpenAi, preset: preset.id, baseUrl: preset.baseUrl }
    });

  return (
    <DropdownMenu>
      <DropdownMenuTrigger
        render={
          <Button variant="outline" size="icon-sm" aria-label="Add provider" />
        }
      >
        <Plus />
      </DropdownMenuTrigger>
      <DropdownMenuContent
        align="end"
        className="glassmorphism w-56 border-border/30"
      >
        {LLM_PRESETS.map((preset) => (
          <DropdownMenuItem key={preset.name} onClick={() => addLlm(preset)}>
            <Bot /> {preset.name}
          </DropdownMenuItem>
        ))}
        {!hasGoogle && (
          <>
            <DropdownMenuSeparator />
            <DropdownMenuItem
              onClick={() =>
                onAdd({
                  id: 'google',
                  kind: 'google',
                  name: 'Google',
                  enabled: true,
                  color,
                  openai: { ...defaultOpenAi }
                })
              }
            >
              <Globe /> Google Translate
            </DropdownMenuItem>
          </>
        )}
      </DropdownMenuContent>
    </DropdownMenu>
  );
}

function DetailSection({
  title,
  description,
  children
}: {
  title: string;
  description: string;
  children: ReactNode;
}) {
  return (
    <section className="flex flex-col gap-5 border-t border-border/40 pt-6 first:border-t-0 first:pt-0">
      <div className="flex flex-col gap-1">
        <h3 className="text-sm font-semibold">{title}</h3>
        <p className="text-sm text-muted-foreground">{description}</p>
      </div>
      {children}
    </section>
  );
}

function ProviderDetail({
  provider,
  hasKey,
  onUpdate,
  onRemove,
  onKeyChange
}: {
  provider: ProviderConfig;
  hasKey: boolean;
  onUpdate: (patch: Partial<ProviderConfig>) => void;
  onRemove: () => void;
  onKeyChange: () => void;
}) {
  const [testing, setTesting] = useState(false);
  const isLlm = provider.kind === 'openAi';

  const test = async () => {
    setTesting(true);
    await testProvider(provider);
    setTesting(false);
  };

  return (
    <Card className="glassmorphism border-border/30">
      <CardContent className="flex flex-col gap-6">
        <header className="flex flex-wrap items-center gap-3">
          <label
            className="relative size-9 shrink-0 cursor-pointer rounded-full ring-2 ring-foreground/10 transition-shadow focus-within:ring-ring/60"
            style={{ backgroundColor: provider.color }}
          >
            <input
              type="color"
              aria-label={`${provider.name} text color`}
              value={provider.color}
              onChange={(event) => onUpdate({ color: event.target.value })}
              className="absolute inset-0 size-full cursor-pointer opacity-0"
            />
          </label>
          <div className="flex min-w-0 flex-1 flex-col gap-1">
            <Input
              value={provider.name}
              aria-label="Provider name"
              className="h-8 max-w-64 border-transparent bg-transparent px-1 text-base font-medium shadow-none hover:border-input dark:bg-transparent"
              onChange={(event) => onUpdate({ name: event.target.value })}
            />
            <div className="flex flex-wrap gap-1.5 px-1">
              <Badge variant="secondary">
                {isLlm ? 'OpenAI-Compatible' : 'Google Translate'}
              </Badge>
              {isLlm && (
                <Badge variant={hasKey ? 'outline' : 'destructive'}>
                  <KeyRound /> {hasKey ? 'Key Saved' : 'No Key'}
                </Badge>
              )}
            </div>
          </div>
          <div className="flex items-center gap-2">
            <Button
              variant="outline"
              size="sm"
              disabled={testing}
              onClick={() => void test()}
            >
              <PendingLabel pending={testing}>
                <FlaskConical /> Test
              </PendingLabel>
            </Button>
            <Button
              variant="ghost"
              size="icon-sm"
              aria-label={`Remove ${provider.name}`}
              onClick={onRemove}
            >
              <Trash2 />
            </Button>
          </div>
        </header>

        {isLlm ? (
          <LlmSettings
            provider={provider}
            hasKey={hasKey}
            onUpdateOpenAi={(patch) =>
              onUpdate({ openai: { ...provider.openai, ...patch } })
            }
            onKeyChange={onKeyChange}
          />
        ) : (
          <p className="rounded-lg border border-border/40 bg-background/30 p-4 text-sm text-muted-foreground">
            Uses Google&apos;s free web translation. No API key or setup needed.
          </p>
        )}
      </CardContent>
    </Card>
  );
}

function LlmSettings({
  provider,
  hasKey,
  onUpdateOpenAi,
  onKeyChange
}: {
  provider: ProviderConfig;
  hasKey: boolean;
  onUpdateOpenAi: (patch: Partial<OpenAiConfig>) => void;
  onKeyChange: () => void;
}) {
  const confirm = useConfirm();
  const defaults = useQuery({
    queryKey: ['translator-default-prompts'],
    queryFn: api.translatorDefaultPrompts,
    staleTime: Infinity
  });
  const [key, setKey] = useState('');
  const [showPrompts, setShowPrompts] = useState(
    Boolean(provider.openai.systemPrompt || provider.openai.userPrompt)
  );
  const id = (field: string) => `${provider.id}-${field}`;
  const openai = provider.openai;
  const preset = presetOf(openai);
  const customPrompts = Boolean(openai.systemPrompt || openai.userPrompt);

  const removeKey = async () => {
    if (
      await confirm({
        title: 'Remove API Key',
        description: `Remove the saved API key for ${provider.name}? Translation with this provider stops until you add a new key.`,
        confirmLabel: 'Remove'
      })
    )
      await saveKey(null);
  };

  const resetPrompts = async () => {
    if (
      await confirm({
        title: 'Reset Prompts',
        description:
          'Replace your custom system and user prompts with the built-in defaults?',
        confirmLabel: 'Reset'
      })
    )
      onUpdateOpenAi({ systemPrompt: '', userPrompt: '' });
  };

  const saveKey = async (value: string | null) => {
    try {
      await api.setProviderKey(provider.id, value);
      setKey('');
      onKeyChange();
      toast.success(value ? 'API key saved' : 'API key removed');
    } catch (error) {
      toast.error(errorMessage(error));
    }
  };

  return (
    <div className="flex flex-col gap-6">
      <DetailSection
        title="Connection"
        description="Any endpoint that speaks the OpenAI chat completions API."
      >
        <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
          <StackedField id={id('url')} label="Base URL">
            {preset ? (
              <InputGroup>
                <InputGroupInput
                  id={id('url')}
                  value={preset.baseUrl}
                  readOnly
                  title={`Fixed for ${preset.name}. Add a Custom LLM to use a different endpoint.`}
                  className="text-muted-foreground"
                />
                <InputGroupAddon align="inline-end">
                  <Lock />
                </InputGroupAddon>
              </InputGroup>
            ) : (
              <Input
                id={id('url')}
                value={openai.baseUrl}
                placeholder="https://api.example.com/v1"
                onChange={(event) =>
                  onUpdateOpenAi({ baseUrl: event.target.value })
                }
              />
            )}
          </StackedField>
          <StackedField id={id('model')} label="Model">
            <Input
              id={id('model')}
              value={openai.model}
              placeholder="Model name"
              onChange={(event) =>
                onUpdateOpenAi({ model: event.target.value })
              }
            />
          </StackedField>
          <StackedField
            id={id('key')}
            label="API Key"
            className="md:col-span-2"
          >
            <div className="flex gap-2">
              <Input
                id={id('key')}
                type="password"
                autoComplete="off"
                value={key}
                placeholder={
                  hasKey ? 'Saved. Enter a new key to replace it' : 'sk-…'
                }
                onChange={(event) => setKey(event.target.value)}
              />
              <Button
                variant="outline"
                disabled={!key.trim()}
                onClick={() => void saveKey(key.trim())}
              >
                Save Key
              </Button>
              {hasKey && (
                <Button variant="ghost" onClick={() => void removeKey()}>
                  Remove
                </Button>
              )}
            </div>
          </StackedField>
        </div>
      </DetailSection>

      <DetailSection
        title="Generation"
        description="Sampling and output limits sent with every request."
      >
        <div className="grid grid-cols-1 gap-x-8 gap-y-6 md:grid-cols-2">
          <SliderField
            id={id('temperature')}
            label="Temperature"
            description="Lower is more literal and consistent."
            value={openai.temperature}
            min={0}
            max={2}
            step={0.05}
            onChange={(temperature) => onUpdateOpenAi({ temperature })}
          />
          <SliderField
            id={id('top-p')}
            label="Top P"
            description="Limits choices to the most likely words."
            value={openai.topP}
            min={0}
            max={1}
            step={0.05}
            onChange={(topP) => onUpdateOpenAi({ topP })}
          />
          <SliderField
            id={id('tokens')}
            label="Max Tokens"
            description="Longest reply the model may write."
            value={openai.maxTokens}
            min={16}
            max={4096}
            inputMax={32768}
            step={16}
            onChange={(maxTokens) => onUpdateOpenAi({ maxTokens })}
          />
          <SliderField
            id={id('context')}
            label="Context Lines"
            description="Previous lines sent for consistency."
            value={openai.contextTurns}
            min={0}
            max={20}
            step={1}
            onChange={(contextTurns) => onUpdateOpenAi({ contextTurns })}
          />
        </div>
        <SettingRow
          id={id('stream')}
          title="Stream Responses"
          description="Show the translation word by word as it arrives."
        >
          <Switch
            id={id('stream')}
            checked={openai.stream}
            onCheckedChange={(stream) => onUpdateOpenAi({ stream })}
          />
        </SettingRow>
      </DetailSection>

      <DetailSection
        title="Prompts"
        description="Leave blank to use the built-in translation prompts."
      >
        <div className="flex flex-wrap gap-2">
          <Button
            variant="outline"
            size="sm"
            aria-expanded={showPrompts}
            onClick={() => setShowPrompts((value) => !value)}
          >
            <ChevronDown
              className={cn(
                'transition-transform duration-200',
                showPrompts && 'rotate-180'
              )}
            />
            {showPrompts ? 'Hide Prompts' : 'Customize Prompts'}
          </Button>
          {customPrompts && (
            <Button
              variant="ghost"
              size="sm"
              onClick={() => void resetPrompts()}
            >
              <RotateCcw /> Reset to Default
            </Button>
          )}
        </div>
        {showPrompts && (
          <div className="flex flex-col gap-4">
            <StackedField id={id('system')} label="System Prompt">
              <Textarea
                id={id('system')}
                rows={4}
                value={openai.systemPrompt}
                placeholder={defaults.data?.system}
                onChange={(event) =>
                  onUpdateOpenAi({ systemPrompt: event.target.value })
                }
              />
            </StackedField>
            <StackedField id={id('user')} label="User Prompt">
              <Textarea
                id={id('user')}
                rows={4}
                value={openai.userPrompt}
                placeholder={defaults.data?.user}
                onChange={(event) =>
                  onUpdateOpenAi({ userPrompt: event.target.value })
                }
              />
            </StackedField>
            <div className="flex flex-wrap items-center gap-1.5 text-xs text-muted-foreground">
              Variables:
              {PROMPT_VARIABLES.map((variable) => (
                <code
                  key={variable}
                  className="rounded bg-muted px-1.5 py-0.5 font-mono text-foreground/80"
                >
                  {variable}
                </code>
              ))}
            </div>
          </div>
        )}
      </DetailSection>
    </div>
  );
}
