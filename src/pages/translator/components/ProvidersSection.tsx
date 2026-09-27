import { useState } from 'react';
import {
  ChevronDown,
  FlaskConical,
  KeyRound,
  Plus,
  Trash2
} from 'lucide-react';
import { toast } from 'sonner';
import { PendingLabel } from '@/components/PendingLabel';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import {
  Collapsible,
  CollapsibleContent,
  CollapsibleTrigger
} from '@/components/ui/collapsible';
import { Input } from '@/components/ui/input';
import { Switch } from '@/components/ui/switch';
import { Textarea } from '@/components/ui/textarea';
import { api, errorMessage } from '@/lib/api';
import { SettingsSection } from '@/pages/settings/components/SettingsSection';
import {
  NumberInput,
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

const defaultOpenAi: OpenAiConfig = {
  baseUrl: 'https://api.openai.com/v1',
  model: '',
  systemPrompt: '',
  userPrompt: '',
  temperature: 0,
  topP: 0.3,
  maxTokens: 1024,
  stream: true,
  contextTurns: 0
};

export function ProvidersSection({
  providers,
  keyStatuses,
  onChange,
  onKeyChange
}: ProvidersSectionProps) {
  const update = (index: number, patch: Partial<ProviderConfig>) =>
    onChange(providers.map((p, i) => (i === index ? { ...p, ...patch } : p)));
  const updateOpenAi = (index: number, patch: Partial<OpenAiConfig>) =>
    update(index, { openai: { ...providers[index].openai, ...patch } });

  return (
    <SettingsSection
      title="Providers"
      description="Enabled providers translate each line in parallel, each in its own color."
      action={
        <Button
          variant="outline"
          size="sm"
          onClick={() =>
            onChange([
              ...providers,
              {
                id: `llm-${Date.now()}`,
                kind: 'openAi',
                name: 'LLM',
                enabled: false,
                color: '#a78bfa',
                openai: { ...defaultOpenAi }
              }
            ])
          }
        >
          <Plus /> Add LLM Provider
        </Button>
      }
    >
      <div className="flex flex-col gap-3">
        {providers.map((provider, index) => (
          <ProviderCard
            key={provider.id}
            provider={provider}
            hasKey={keyStatuses.some(
              (s) => s.providerId === provider.id && s.hasKey
            )}
            onUpdate={(patch) => update(index, patch)}
            onUpdateOpenAi={(patch) => updateOpenAi(index, patch)}
            onRemove={() => onChange(providers.filter((_, i) => i !== index))}
            onKeyChange={onKeyChange}
          />
        ))}
      </div>
    </SettingsSection>
  );
}

function ProviderCard({
  provider,
  hasKey,
  onUpdate,
  onUpdateOpenAi,
  onRemove,
  onKeyChange
}: {
  provider: ProviderConfig;
  hasKey: boolean;
  onUpdate: (patch: Partial<ProviderConfig>) => void;
  onUpdateOpenAi: (patch: Partial<OpenAiConfig>) => void;
  onRemove: () => void;
  onKeyChange: () => void;
}) {
  const [testing, setTesting] = useState(false);
  const isLlm = provider.kind === 'openAi';

  const test = async () => {
    setTesting(true);
    try {
      const result = await api.testProvider(provider.id);
      toast.success(`${provider.name}: ${result}`);
    } catch (error) {
      toast.error(errorMessage(error));
    } finally {
      setTesting(false);
    }
  };

  return (
    <Collapsible
      defaultOpen={isLlm && !provider.openai.model}
      className="rounded-lg border border-border/40 bg-background/30"
    >
      <div className="flex items-center gap-3 p-3">
        <label
          className="relative size-6 shrink-0 cursor-pointer rounded-full ring-2 ring-foreground/10 transition-shadow focus-within:ring-ring/60"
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
        <Input
          value={provider.name}
          aria-label="Provider name"
          className="h-8 max-w-48 border-transparent bg-transparent font-medium shadow-none hover:border-input dark:bg-transparent"
          onChange={(event) => onUpdate({ name: event.target.value })}
        />
        <Badge variant="secondary">
          {isLlm ? 'OpenAI-compatible' : 'Google Translate'}
        </Badge>
        {isLlm && (
          <Badge variant={hasKey ? 'outline' : 'destructive'}>
            <KeyRound /> {hasKey ? 'Key Saved' : 'No Key'}
          </Badge>
        )}
        <div className="ml-auto flex items-center gap-1">
          <Button
            variant="ghost"
            size="sm"
            disabled={testing}
            onClick={() => void test()}
          >
            <PendingLabel pending={testing}>
              <FlaskConical /> Test
            </PendingLabel>
          </Button>
          {isLlm && (
            <>
              <Button
                variant="ghost"
                size="icon-sm"
                aria-label={`Remove ${provider.name}`}
                onClick={onRemove}
              >
                <Trash2 />
              </Button>
              <CollapsibleTrigger
                render={
                  <Button
                    variant="ghost"
                    size="icon-sm"
                    aria-label="Configure Provider"
                    className="[&[data-panel-open]>svg]:rotate-180"
                  />
                }
              >
                <ChevronDown className="transition-transform duration-200" />
              </CollapsibleTrigger>
            </>
          )}
          <Switch
            className="ml-2"
            checked={provider.enabled}
            onCheckedChange={(enabled) => onUpdate({ enabled })}
            aria-label={`Enable ${provider.name}`}
          />
        </div>
      </div>

      {isLlm && (
        <CollapsibleContent>
          <LlmSettings
            provider={provider}
            hasKey={hasKey}
            onUpdateOpenAi={onUpdateOpenAi}
            onKeyChange={onKeyChange}
          />
        </CollapsibleContent>
      )}
    </Collapsible>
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
  const [key, setKey] = useState('');
  const id = (field: string) => `${provider.id}-${field}`;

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
    <div className="grid grid-cols-1 gap-4 border-t border-border/40 p-4 md:grid-cols-2">
      <StackedField id={id('url')} label="Base URL">
        <Input
          id={id('url')}
          value={provider.openai.baseUrl}
          placeholder="https://api.openai.com/v1"
          onChange={(event) => onUpdateOpenAi({ baseUrl: event.target.value })}
        />
      </StackedField>
      <StackedField id={id('model')} label="Model">
        <Input
          id={id('model')}
          value={provider.openai.model}
          placeholder="gpt-4o-mini"
          onChange={(event) => onUpdateOpenAi({ model: event.target.value })}
        />
      </StackedField>
      <StackedField id={id('key')} label="API Key" className="md:col-span-2">
        <div className="flex gap-2">
          <Input
            id={id('key')}
            type="password"
            value={key}
            placeholder={
              hasKey ? 'Saved — enter a new key to replace it' : 'sk-…'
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
            <Button variant="ghost" onClick={() => void saveKey(null)}>
              Remove
            </Button>
          )}
        </div>
      </StackedField>
      <div className="grid grid-cols-2 gap-4 md:col-span-2 lg:grid-cols-4">
        <StackedField id={id('context')} label="Context Lines">
          <NumberInput
            id={id('context')}
            value={provider.openai.contextTurns}
            min={0}
            max={20}
            className="w-full"
            onChange={(contextTurns) => onUpdateOpenAi({ contextTurns })}
          />
        </StackedField>
        <StackedField id={id('temperature')} label="Temperature">
          <NumberInput
            id={id('temperature')}
            value={provider.openai.temperature}
            min={0}
            max={2}
            step={0.1}
            className="w-full"
            onChange={(temperature) => onUpdateOpenAi({ temperature })}
          />
        </StackedField>
        <StackedField id={id('tokens')} label="Max Tokens">
          <NumberInput
            id={id('tokens')}
            value={provider.openai.maxTokens}
            min={16}
            max={32768}
            step={64}
            fallback={1024}
            className="w-full"
            onChange={(maxTokens) => onUpdateOpenAi({ maxTokens })}
          />
        </StackedField>
        <StackedField id={id('stream')} label="Stream Output">
          <div className="flex h-9 items-center">
            <Switch
              id={id('stream')}
              checked={provider.openai.stream}
              onCheckedChange={(stream) => onUpdateOpenAi({ stream })}
            />
          </div>
        </StackedField>
      </div>
      <StackedField
        id={id('system')}
        label="System Prompt"
        className="md:col-span-2"
      >
        <Textarea
          id={id('system')}
          rows={3}
          value={provider.openai.systemPrompt}
          placeholder="Leave blank to use the default prompt"
          onChange={(event) =>
            onUpdateOpenAi({ systemPrompt: event.target.value })
          }
        />
      </StackedField>
      <StackedField
        id={id('user')}
        label="User Prompt"
        className="md:col-span-2"
      >
        <Textarea
          id={id('user')}
          rows={3}
          value={provider.openai.userPrompt}
          placeholder="Leave blank to use the default. Supports {sentence}, {srclang}, {tgtlang}, {contextOriginal[N]}, {DictWithPrompt[…]}"
          onChange={(event) =>
            onUpdateOpenAi({ userPrompt: event.target.value })
          }
        />
      </StackedField>
    </div>
  );
}
