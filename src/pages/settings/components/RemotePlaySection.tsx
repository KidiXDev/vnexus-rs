import { Radio as RadioPrimitive } from '@base-ui/react/radio';
import { RadioGroup as RadioGroupPrimitive } from '@base-ui/react/radio-group';
import { useMutation, useQuery } from '@tanstack/react-query';
import {
  Check,
  Cpu,
  ExternalLink,
  Gauge,
  MonitorSmartphone,
  QrCode,
  ShieldCheck,
  Signal,
  Smartphone,
  Trash2,
  Volume2,
  Wifi,
  Zap,
  type LucideIcon
} from 'lucide-react';
import { useState } from 'react';
import { toast } from 'sonner';

import { useConfirm } from '@/components/ConfirmProvider';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Switch } from '@/components/ui/switch';
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger
} from '@/components/ui/tooltip';
import { api, errorMessage } from '@/lib/api';
import { formatDate } from '@/lib/format';
import { queryClient, queryKeys } from '@/lib/query';
import { shortFingerprint } from '@/lib/remote-play';
import { openExternal } from '@/lib/updates';
import { cn } from '@/lib/utils';
import type {
  PairedDevice,
  PairingCode,
  RemotePlayConfig,
  RemotePlayQuality
} from '@/types/models';

import { RemotePlayAdvancedPanel } from './RemotePlayAdvancedPanel';
import { RemotePlayDiagnosticsPanel } from './RemotePlayDiagnosticsPanel';
import { RemotePlayPairingDialog } from './RemotePlayPairingDialog';
import {
  RemotePlayStatusCard,
  remotePlayAddress
} from './RemotePlayStatusCard';
import {
  SegmentedChoice,
  SettingRow,
  SettingsSection
} from './SettingsSection';

const qualityPresets: ReadonlyArray<{
  value: RemotePlayQuality;
  label: string;
  bitrate: string;
  summary: string;
}> = [
  {
    value: 'low',
    label: 'Data Saver',
    bitrate: '6 Mbps',
    summary: 'Lighter Wi-Fi load'
  },
  {
    value: 'medium',
    label: 'Balanced',
    bitrate: '12 Mbps',
    summary: 'Recommended default'
  },
  {
    value: 'high',
    label: 'High',
    bitrate: '20 Mbps',
    summary: 'Crisp text & CGs'
  },
  {
    value: 'ultra',
    label: 'Ultra',
    bitrate: '35 Mbps',
    summary: '5 GHz / Ethernet'
  }
];

const fpsOptions: ReadonlyArray<readonly ['30' | '60', string]> = [
  ['30', '30 fps'],
  ['60', '60 fps']
];

const featureHighlights: ReadonlyArray<{
  icon: LucideIcon;
  title: string;
  description: string;
}> = [
  {
    icon: Wifi,
    title: 'Low-Latency Stream',
    description: 'Hardware-accelerated H.264 video and audio over local Wi-Fi.'
  },
  {
    icon: Smartphone,
    title: 'Companion Control',
    description:
      'Browse your library, launch games, and read live translations on Android.'
  },
  {
    icon: ShieldCheck,
    title: 'Encrypted Pairing',
    description:
      'Device-pinned TLS sessions paired quickly with a one-time QR code or PIN.'
  }
];

const XENON_REPOSITORY_URL = 'https://github.com/KidiXDev/xenon';

function refreshDevices() {
  void queryClient.invalidateQueries({ queryKey: queryKeys.remotePlayDevices });
}

function XenonWatermark() {
  return (
    <div className="flex items-center justify-end pt-3">
      <button
        type="button"
        onClick={() => openExternal(XENON_REPOSITORY_URL)}
        className="group inline-flex items-center gap-1.5 rounded-full border border-border/40 bg-muted/25 px-3 py-1 text-xs text-muted-foreground transition-colors hover:border-primary/40 hover:bg-primary/10 hover:text-foreground"
      >
        <Zap
          className="size-3.5 text-primary/80 transition-transform group-hover:scale-110 group-hover:text-primary"
          aria-hidden="true"
        />
        <span>
          Powered by{' '}
          <strong className="font-semibold text-foreground/90">Xenon</strong>
        </span>
        <ExternalLink
          className="size-3 opacity-60 transition-opacity group-hover:opacity-100"
          aria-hidden="true"
        />
      </button>
    </div>
  );
}

function DisabledPreview({ onEnable }: { onEnable: () => void }) {
  return (
    <div className="space-y-4 py-4">
      <div className="grid grid-cols-1 gap-2.5 sm:grid-cols-3">
        {featureHighlights.map(({ icon: Icon, title, description }) => (
          <div
            key={title}
            className="rounded-xl border border-border/40 bg-background/40 p-3.5"
          >
            <span className="grid size-8 place-items-center rounded-lg bg-primary/10 text-primary">
              <Icon className="size-4" aria-hidden="true" />
            </span>
            <p className="mt-2.5 text-sm font-medium">{title}</p>
            <p className="mt-1 text-xs leading-relaxed text-muted-foreground">
              {description}
            </p>
          </div>
        ))}
      </div>
      <div className="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-border/40 bg-muted/20 px-4 py-3">
        <p className="text-xs text-muted-foreground sm:text-sm">
          Turn on Remote Play to listen for VNexus Play devices on your LAN.
        </p>
        <Button size="sm" onClick={onEnable}>
          <MonitorSmartphone />
          Enable Remote Play
        </Button>
      </div>
    </div>
  );
}

function QualityPresetPicker({
  value,
  onChange
}: {
  value: RemotePlayQuality;
  onChange: (next: RemotePlayQuality) => void;
}) {
  return (
    <div className="space-y-3 py-4">
      <div className="flex items-start gap-3">
        <span className="grid size-8 shrink-0 place-items-center rounded-lg border border-border/40 bg-muted/40 text-muted-foreground">
          <Signal className="size-4" aria-hidden="true" />
        </span>
        <div className="min-w-0">
          <span
            id="remote-play-quality-label"
            className="text-sm leading-snug font-medium"
          >
            Default Stream Quality
          </span>
          <p className="mt-0.5 text-xs text-muted-foreground sm:text-sm">
            Starting bitrate profile for launched games. Connected phones can
            adjust quality live in-stream.
          </p>
        </div>
      </div>

      <RadioGroupPrimitive
        id="remote-play-quality"
        aria-labelledby="remote-play-quality-label"
        value={value}
        onValueChange={(next) => {
          if (typeof next === 'string') onChange(next as RemotePlayQuality);
        }}
        className="grid grid-cols-2 gap-2.5 sm:grid-cols-4"
      >
        {qualityPresets.map((preset) => (
          <RadioPrimitive.Root
            key={preset.value}
            value={preset.value}
            className="group relative flex flex-col items-start gap-1.5 rounded-xl border border-border/50 bg-background/40 p-3 text-left transition-all outline-none hover:border-border hover:bg-muted/30 focus-visible:ring-3 focus-visible:ring-ring/50 data-checked:border-primary/50 data-checked:bg-primary/10 data-checked:ring-1 data-checked:ring-primary/30"
          >
            <div className="flex w-full items-center justify-between gap-1.5">
              <span className="text-sm font-semibold text-foreground">
                {preset.label}
              </span>
              <span className="grid size-4 shrink-0 place-items-center rounded-full border border-border/60 bg-background text-primary-foreground transition-colors group-data-checked:border-primary group-data-checked:bg-primary">
                <Check
                  className="size-2.5 opacity-0 transition-opacity group-data-checked:opacity-100"
                  aria-hidden="true"
                />
              </span>
            </div>
            <Badge
              variant="secondary"
              className="font-mono tabular-nums group-data-checked:bg-primary/20 group-data-checked:text-accent-foreground"
            >
              {preset.bitrate}
            </Badge>
            <span className="text-xs text-muted-foreground">
              {preset.summary}
            </span>
          </RadioPrimitive.Root>
        ))}
      </RadioGroupPrimitive>
    </div>
  );
}

function PairedDeviceCard({
  device,
  connected,
  streaming,
  onForget
}: {
  device: PairedDevice;
  connected: boolean;
  streaming: boolean;
  onForget: () => void;
}) {
  return (
    <div
      className={cn(
        'flex items-center justify-between gap-3 rounded-xl border px-3.5 py-3 transition-colors',
        connected
          ? 'border-emerald-500/30 bg-emerald-500/5'
          : 'border-border/40 bg-background/40'
      )}
    >
      <div className="flex min-w-0 items-center gap-3">
        <span
          className={cn(
            'grid size-9 shrink-0 place-items-center rounded-lg border',
            connected
              ? 'border-emerald-500/30 bg-emerald-500/15 text-emerald-500 dark:text-emerald-400'
              : 'border-border/40 bg-muted/40 text-muted-foreground'
          )}
        >
          <Smartphone className="size-4" aria-hidden="true" />
        </span>
        <div className="min-w-0">
          <div className="flex flex-wrap items-center gap-2">
            <span className="truncate text-sm font-medium">{device.name}</span>
            {connected && (
              <Badge className="bg-emerald-500/15 text-emerald-600 dark:text-emerald-400">
                {streaming ? 'Streaming' : 'Connected'}
              </Badge>
            )}
          </div>
          <div className="mt-0.5 flex flex-wrap items-center gap-x-2 gap-y-0.5 text-xs text-muted-foreground">
            <span>Paired {formatDate(device.pairedAtUnix)}</span>
            {device.lastSeenUnix > 0 && (
              <>
                <span aria-hidden="true">·</span>
                <span>Last seen {formatDate(device.lastSeenUnix)}</span>
              </>
            )}
            <span aria-hidden="true">·</span>
            <span className="font-mono">
              {shortFingerprint(device.fingerprint)}
            </span>
          </div>
        </div>
      </div>

      <Tooltip>
        <TooltipTrigger
          render={
            <Button
              id={`remote-play-device-${device.fingerprint}`}
              variant="ghost"
              size="icon-sm"
              aria-label={`Forget ${device.name}`}
              onClick={onForget}
            />
          }
        >
          <Trash2 />
        </TooltipTrigger>
        <TooltipContent>Forget device</TooltipContent>
      </Tooltip>
    </div>
  );
}

export function RemotePlaySection({
  config,
  onChange
}: {
  config: RemotePlayConfig;
  onChange: (next: RemotePlayConfig) => void;
}) {
  const confirm = useConfirm();
  const [code, setCode] = useState<PairingCode | null>(null);
  const status = useQuery({
    queryKey: queryKeys.remotePlayStatus,
    queryFn: api.remotePlayStatus,
    enabled: config.enabled
  });
  const devices = useQuery({
    queryKey: queryKeys.remotePlayDevices,
    queryFn: api.remotePlayDevices,
    enabled: config.enabled
  });
  const pairing = useMutation({
    mutationFn: api.remotePlayStartPairing,
    onSuccess: setCode,
    onError: (error) => toast.error(errorMessage(error))
  });

  const forget = useMutation({
    mutationFn: api.remotePlayForgetDevice,
    onSuccess: () => {
      refreshDevices();
      toast.success('Device removed.');
    },
    onError: (error) => toast.error(errorMessage(error))
  });

  const forgetAll = useMutation({
    mutationFn: api.remotePlayForgetAllDevices,
    onSuccess: () => {
      refreshDevices();
      toast.success('All paired devices removed.');
    },
    onError: (error) => toast.error(errorMessage(error))
  });

  const finishPairing = () => {
    setCode(null);
    refreshDevices();
  };

  const restartPairing = () => {
    setCode(null);
    pairing.mutate();
  };

  const connectedDevice = status.data?.client?.fingerprint ?? null;
  const isStreaming =
    status.data?.hosting === 'game' && status.data?.state === 'streaming';
  const deviceList = devices.data ?? [];
  const fpsChoice: '30' | '60' = config.fps <= 30 ? '30' : '60';

  const cancelPairing = () => {
    finishPairing();
    void api
      .remotePlayStopPairing()
      .catch((error: unknown) => toast.error(errorMessage(error)));
  };

  return (
    <SettingsSection
      icon={MonitorSmartphone}
      title="Remote Play"
      description="Stream running games and companion features to VNexus Play on Android over your local network."
      action={
        <div className="flex items-center gap-2.5">
          {config.enabled && (
            <Badge
              variant="outline"
              className={
                connectedDevice
                  ? 'border-emerald-500/30 bg-emerald-500/15 text-emerald-600 dark:text-emerald-400'
                  : 'border-primary/30 bg-primary/10 text-primary'
              }
            >
              {isStreaming
                ? 'Streaming'
                : connectedDevice
                  ? 'Connected'
                  : 'Enabled'}
            </Badge>
          )}
          <Switch
            id="remote-play"
            aria-label="Remote Play"
            checked={config.enabled}
            onCheckedChange={(enabled) => onChange({ ...config, enabled })}
          />
        </div>
      }
      divided
    >
      {config.enabled ? (
        <>
          <RemotePlayStatusCard
            status={status.data}
            isRefreshing={status.isFetching}
            onRefresh={() => void status.refetch()}
          />

          <QualityPresetPicker
            value={config.quality}
            onChange={(quality) => onChange({ ...config, quality })}
          />

          <SettingRow
            id="remote-play-fps"
            icon={Gauge}
            title="Target Frame Rate"
            description="Default frame rate for streamed games. 30 fps saves bandwidth and battery on visual novels."
          >
            <SegmentedChoice
              id="remote-play-fps"
              value={fpsChoice}
              options={fpsOptions}
              onChange={(fps) => onChange({ ...config, fps: Number(fps) })}
            />
          </SettingRow>

          <SettingRow
            id="remote-play-audio"
            icon={Volume2}
            title="Stream Audio"
            description="Capture and forward game audio alongside the video stream."
          >
            <Switch
              id="remote-play-audio"
              checked={config.audio}
              onCheckedChange={(audio) => onChange({ ...config, audio })}
            />
          </SettingRow>

          <SettingRow
            id="remote-play-hw-encoder"
            icon={Cpu}
            title="Hardware Encoding"
            description="Use GPU H.264 acceleration (NVENC, AMF, QuickSync) with automatic software fallback."
          >
            <Switch
              id="remote-play-hw-encoder"
              checked={config.hardwareEncoder}
              onCheckedChange={(hardwareEncoder) =>
                onChange({ ...config, hardwareEncoder })
              }
            />
          </SettingRow>

          <RemotePlayDiagnosticsPanel
            port={status.data?.port ?? config.port}
            discovery={config.discovery}
            onPairDevice={() => pairing.mutate()}
          />

          <RemotePlayAdvancedPanel
            config={config}
            defaultHostName={status.data?.serverName}
            onChange={onChange}
          />

          <div className="space-y-3 pt-4">
            <div className="flex flex-wrap items-center justify-between gap-3">
              <div className="flex items-center gap-3">
                <span className="grid size-8 shrink-0 place-items-center rounded-lg border border-border/40 bg-muted/40 text-muted-foreground">
                  <Smartphone className="size-4" aria-hidden="true" />
                </span>
                <div>
                  <div className="flex items-center gap-2">
                    <h3 className="text-sm font-medium">Paired Devices</h3>
                    <Badge
                      variant="secondary"
                      className="font-mono tabular-nums"
                    >
                      {deviceList.length}
                    </Badge>
                  </div>
                  <p className="text-xs text-muted-foreground">
                    Authorized Android phones that can connect without
                    re-entering a PIN.
                  </p>
                </div>
              </div>

              <div className="flex items-center gap-2">
                {deviceList.length > 1 && (
                  <Button
                    variant="ghost"
                    size="sm"
                    className="text-destructive hover:text-destructive"
                    disabled={forgetAll.isPending}
                    onClick={() =>
                      void confirm({
                        title: 'Forget All Devices',
                        description:
                          'Remove all paired Android devices? Every phone will need to pair again with a new QR code or PIN.',
                        confirmLabel: 'Forget All',
                        action: () => forgetAll.mutateAsync()
                      })
                    }
                  >
                    Forget All
                  </Button>
                )}
                <Button
                  id="remote-play-pair"
                  variant={deviceList.length === 0 ? 'default' : 'outline'}
                  size="sm"
                  disabled={pairing.isPending}
                  onClick={() => pairing.mutate()}
                >
                  <QrCode />
                  Pair Device
                </Button>
              </div>
            </div>

            {devices.isError && (
              <p role="alert" className="text-sm text-destructive">
                {errorMessage(devices.error)}
              </p>
            )}

            {!devices.isError && deviceList.length === 0 && (
              <div className="flex flex-col items-center gap-2 rounded-xl border border-dashed border-border/60 bg-muted/15 px-4 py-6 text-center">
                <span className="grid size-10 place-items-center rounded-xl bg-muted/60 text-muted-foreground">
                  <QrCode className="size-5" aria-hidden="true" />
                </span>
                <p className="text-sm font-medium">No paired devices yet</p>
                <p className="max-w-sm text-xs text-muted-foreground">
                  Open VNexus Play on your Android device and scan a QR code or
                  enter a 6-digit PIN to pair over your local network.
                </p>
              </div>
            )}

            {deviceList.length > 0 && (
              <div className="space-y-2">
                {deviceList.map((device) => (
                  <PairedDeviceCard
                    key={device.fingerprint}
                    device={device}
                    connected={device.fingerprint === connectedDevice}
                    streaming={
                      device.fingerprint === connectedDevice && isStreaming
                    }
                    onForget={() =>
                      void confirm({
                        title: 'Forget Device',
                        description: `${device.name} will need to pair again to use Remote Play.`,
                        confirmLabel: 'Forget',
                        action: () => forget.mutateAsync(device.fingerprint)
                      })
                    }
                  />
                ))}
              </div>
            )}
          </div>
        </>
      ) : (
        <DisabledPreview
          onEnable={() => onChange({ ...config, enabled: true })}
        />
      )}

      <XenonWatermark />

      {code && (
        <RemotePlayPairingDialog
          key={code.pin}
          code={code}
          address={remotePlayAddress(status.data)}
          onCancel={cancelPairing}
          onClose={finishPairing}
          onRestart={restartPairing}
        />
      )}
    </SettingsSection>
  );
}
