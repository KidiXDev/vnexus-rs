import {
  ChevronDown,
  Keyboard,
  Network,
  Radio,
  Shield,
  SlidersHorizontal
} from 'lucide-react';
import { useState } from 'react';

import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import {
  Collapsible,
  CollapsibleContent,
  CollapsibleTrigger
} from '@/components/ui/collapsible';
import { Input } from '@/components/ui/input';
import { Switch } from '@/components/ui/switch';
import { cn } from '@/lib/utils';
import type { RemotePlayConfig, RemotePlayInputMode } from '@/types/models';

import { SegmentedChoice, SettingRow } from './SettingsSection';

const MIN_PORT = 1024;
const MAX_PORT = 65_534;
const MAX_SERVER_NAME = 64;

const inputModeOptions: ReadonlyArray<readonly [RemotePlayInputMode, string]> =
  [
    ['sendInput', 'SendInput'],
    ['postMessage', 'PostMessage']
  ];

export function RemotePlayAdvancedPanel({
  config,
  defaultHostName,
  onChange
}: {
  config: RemotePlayConfig;
  defaultHostName: string | null | undefined;
  onChange: (next: RemotePlayConfig) => void;
}) {
  const [open, setOpen] = useState(false);
  const [nameDraft, setNameDraft] = useState<string | null>(null);
  const [portDraft, setPortDraft] = useState<string | null>(null);

  const displayedName = nameDraft ?? config.serverName ?? '';
  const normalizedDraftName = displayedName.trim() || null;
  const nameDirty = normalizedDraftName !== (config.serverName?.trim() || null);

  const displayedPort = portDraft ?? String(config.port);
  const parsedPort = Number(displayedPort);
  const portValid =
    Number.isInteger(parsedPort) &&
    parsedPort >= MIN_PORT &&
    parsedPort <= MAX_PORT;
  const portDirty = portValid && parsedPort !== config.port;

  function commitName() {
    if (!nameDirty) {
      setNameDraft(null);
      return;
    }
    const nextName = displayedName.trim().slice(0, MAX_SERVER_NAME) || null;
    setNameDraft(null);
    onChange({ ...config, serverName: nextName });
  }

  function commitPort() {
    if (!portValid) return;
    setPortDraft(null);
    if (parsedPort !== config.port) {
      onChange({ ...config, port: parsedPort });
    }
  }

  return (
    <div className="py-4">
      <Collapsible
        open={open}
        onOpenChange={setOpen}
        className="rounded-xl border border-border/50 bg-background/40"
      >
        <CollapsibleTrigger className="flex w-full items-center justify-between gap-3 rounded-xl px-4 py-3 text-left transition-colors hover:bg-muted/30">
          <div className="flex min-w-0 items-center gap-3">
            <span className="grid size-8 shrink-0 place-items-center rounded-lg border border-border/40 bg-muted/40 text-muted-foreground">
              <SlidersHorizontal className="size-4" aria-hidden="true" />
            </span>
            <div className="min-w-0">
              <p className="text-sm font-medium">Host & Network</p>
              <div className="mt-1 flex flex-wrap items-center gap-1.5">
                <Badge variant="secondary" className="font-mono tabular-nums">
                  Port {config.port}
                </Badge>
                <Badge variant="secondary">
                  {config.discovery ? 'Discovery On' : 'Discovery Off'}
                </Badge>
                <Badge variant="secondary">
                  {config.inputMode === 'sendInput'
                    ? 'SendInput'
                    : 'PostMessage'}
                </Badge>
              </div>
            </div>
          </div>
          <ChevronDown
            className={cn(
              'size-4 shrink-0 text-muted-foreground transition-transform duration-200',
              open && 'rotate-180'
            )}
            aria-hidden="true"
          />
        </CollapsibleTrigger>

        <CollapsibleContent className="border-t border-border/40 px-4 pb-2">
          <div className="divide-y divide-border/30 *:data-[slot=field]:py-3.5">
            <SettingRow
              id="remote-play-server-name"
              icon={Network}
              title="Host Display Name"
              description="Shown in VNexus Play discovery and pairing screens. Leave blank for your Windows PC name."
            >
              <div className="flex items-center gap-2">
                <Input
                  id="remote-play-server-name"
                  value={displayedName}
                  maxLength={MAX_SERVER_NAME}
                  placeholder={defaultHostName || 'Windows PC name'}
                  className="h-8 w-44 text-sm"
                  onChange={(event) => setNameDraft(event.target.value)}
                  onKeyDown={(event) => {
                    if (event.key === 'Enter') commitName();
                    if (event.key === 'Escape') setNameDraft(null);
                  }}
                  onBlur={commitName}
                />
                {nameDirty && (
                  <Button
                    size="sm"
                    variant="secondary"
                    onMouseDown={(event) => event.preventDefault()}
                    onClick={commitName}
                  >
                    Save
                  </Button>
                )}
              </div>
            </SettingRow>

            <SettingRow
              id="remote-play-port"
              icon={Network}
              title="Stream Port"
              description="TCP port used for streaming (1024–65534). Discovery listens on port + 1."
            >
              <div className="flex items-center gap-2">
                <Input
                  id="remote-play-port"
                  type="number"
                  min={MIN_PORT}
                  max={MAX_PORT}
                  value={displayedPort}
                  aria-invalid={!portValid}
                  className="h-8 w-28 font-mono text-sm tabular-nums"
                  onChange={(event) => setPortDraft(event.target.value)}
                  onKeyDown={(event) => {
                    if (event.key === 'Enter') commitPort();
                    if (event.key === 'Escape') setPortDraft(null);
                  }}
                />
                {portDirty && (
                  <Button size="sm" variant="secondary" onClick={commitPort}>
                    Apply
                  </Button>
                )}
              </div>
            </SettingRow>

            <SettingRow
              id="remote-play-discovery"
              icon={Radio}
              title="LAN Auto-Discovery"
              description="Broadcast this PC on your local network so VNexus Play detects it automatically."
            >
              <Switch
                id="remote-play-discovery"
                checked={config.discovery}
                onCheckedChange={(discovery) =>
                  onChange({ ...config, discovery })
                }
              />
            </SettingRow>

            <SettingRow
              id="remote-play-input-mode"
              icon={Keyboard}
              title="Input Injection"
              description="SendInput works for most games while PostMessage helps with background windows."
            >
              <SegmentedChoice
                id="remote-play-input-mode"
                value={config.inputMode}
                options={inputModeOptions}
                onChange={(inputMode) => onChange({ ...config, inputMode })}
              />
            </SettingRow>

            <SettingRow
              id="remote-play-keyboard"
              icon={Keyboard}
              title="Remote Keyboard Input"
              description="Allow paired phones to send keyboard shortcuts and text input to the active game."
            >
              <Switch
                id="remote-play-keyboard"
                checked={config.allowKeyboard}
                onCheckedChange={(allowKeyboard) =>
                  onChange({
                    ...config,
                    allowKeyboard,
                    allowSystemKeys: allowKeyboard
                      ? config.allowSystemKeys
                      : false
                  })
                }
              />
            </SettingRow>

            <SettingRow
              id="remote-play-system-keys"
              icon={Shield}
              title="Allow System Keys"
              description="Permit Windows shortcuts like Alt+Tab or Win key from a connected device."
            >
              <Switch
                id="remote-play-system-keys"
                checked={config.allowSystemKeys}
                disabled={!config.allowKeyboard}
                onCheckedChange={(allowSystemKeys) =>
                  onChange({ ...config, allowSystemKeys })
                }
              />
            </SettingRow>
          </div>
        </CollapsibleContent>
      </Collapsible>
    </div>
  );
}
