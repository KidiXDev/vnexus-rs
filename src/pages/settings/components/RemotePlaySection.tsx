import { useMutation, useQuery } from '@tanstack/react-query';
import {
  MonitorSmartphone,
  Signal,
  Smartphone,
  Trash2,
  Volume2
} from 'lucide-react';
import { useState } from 'react';
import { toast } from 'sonner';

import { useConfirm } from '@/components/ConfirmProvider';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Switch } from '@/components/ui/switch';
import { api, errorMessage } from '@/lib/api';
import { formatDate } from '@/lib/format';
import { queryClient, queryKeys } from '@/lib/query';
import { OptionSelect } from '@/pages/translator/components/fields';
import type {
  PairingCode,
  RemotePlayConfig,
  RemotePlayQuality
} from '@/types/models';

import { RemotePlayPairingDialog } from './RemotePlayPairingDialog';
import {
  RemotePlayStatusCard,
  remotePlayAddress
} from './RemotePlayStatusCard';
import { SettingRow, SettingsSection } from './SettingsSection';

const qualityOptions: ReadonlyArray<readonly [RemotePlayQuality, string]> = [
  ['low', 'Low (6 Mbps)'],
  ['medium', 'Medium (12 Mbps)'],
  ['high', 'High (20 Mbps)']
];

function refreshDevices() {
  void queryClient.invalidateQueries({ queryKey: queryKeys.remotePlayDevices });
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
    onSuccess: refreshDevices,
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

  const connectedDevice =
    status.data?.state === 'streaming' ? status.data.client?.fingerprint : null;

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
      description="Stream running games to a paired Android device on your local network."
      divided
    >
      <SettingRow
        id="remote-play"
        title="Remote Play"
        description="Stream each game you launch from VNexus."
      >
        <Switch
          id="remote-play"
          checked={config.enabled}
          onCheckedChange={(enabled) => onChange({ ...config, enabled })}
        />
      </SettingRow>
      {config.enabled && (
        <>
          <RemotePlayStatusCard status={status.data} />
          <SettingRow id="remote-play-audio" icon={Volume2} title="Audio">
            <Switch
              id="remote-play-audio"
              checked={config.audio}
              onCheckedChange={(audio) => onChange({ ...config, audio })}
            />
          </SettingRow>
          <SettingRow id="remote-play-quality" icon={Signal} title="Quality">
            <OptionSelect
              id="remote-play-quality"
              value={config.quality}
              options={qualityOptions}
              onChange={(quality) => onChange({ ...config, quality })}
            />
          </SettingRow>
          <SettingRow
            id="remote-play-pair"
            icon={Smartphone}
            title="Paired Devices"
          >
            <Button
              id="remote-play-pair"
              variant="outline"
              size="sm"
              disabled={pairing.isPending}
              onClick={() => pairing.mutate()}
            >
              Pair Device
            </Button>
          </SettingRow>
          {devices.isError && (
            <p role="alert" className="py-3 text-sm text-destructive">
              {errorMessage(devices.error)}
            </p>
          )}
          {devices.data?.map((device) => (
            <SettingRow
              key={device.fingerprint}
              id={`remote-play-device-${device.fingerprint}`}
              title={device.name}
              description={`Paired ${formatDate(device.pairedAtUnix)}`}
            >
              {device.fingerprint === connectedDevice && (
                <Badge className="mr-2 bg-emerald-500/15 text-emerald-400">
                  Connected
                </Badge>
              )}
              <Button
                id={`remote-play-device-${device.fingerprint}`}
                variant="ghost"
                size="icon-sm"
                aria-label={`Forget ${device.name}`}
                onClick={() =>
                  void confirm({
                    title: 'Forget Device',
                    description: `${device.name} will need to pair again to use Remote Play.`,
                    confirmLabel: 'Forget',
                    action: () => forget.mutateAsync(device.fingerprint)
                  })
                }
              >
                <Trash2 />
              </Button>
            </SettingRow>
          ))}
        </>
      )}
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
