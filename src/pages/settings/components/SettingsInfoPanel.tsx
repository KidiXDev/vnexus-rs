import { useMutation } from '@tanstack/react-query';
import { FolderOpen, RefreshCw } from 'lucide-react';
import { toast } from 'sonner';

import { PendingLabel } from '@/components/PendingLabel';
import { Button } from '@/components/ui/button';
import {
  Card,
  CardAction,
  CardContent,
  CardHeader,
  CardTitle
} from '@/components/ui/card';
import { Separator } from '@/components/ui/separator';
import { api, errorMessage } from '@/lib/api';
import { appIcon } from '@/lib/app-icon';
import { formatPlaytime } from '@/lib/format';
import { notifyUpdate, openExternal, REPOSITORY_URL } from '@/lib/updates';
import { withMinimumDuration } from '@/lib/utils';

function GitHubIcon() {
  return (
    <svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
      <path d="M12 .3a12 12 0 0 0-3.8 23.38c.6.12.83-.26.83-.57L9 21.07c-3.34.72-4.04-1.61-4.04-1.61-.55-1.39-1.34-1.76-1.34-1.76-1.08-.74.09-.73.09-.73 1.2.09 1.83 1.24 1.83 1.24 1.07 1.83 2.81 1.3 3.5 1 .1-.78.42-1.31.76-1.61-2.67-.3-5.47-1.33-5.47-5.93 0-1.31.47-2.38 1.24-3.22-.14-.3-.54-1.52.1-3.18 0 0 1-.32 3.3 1.23a11.5 11.5 0 0 1 6 0c2.28-1.55 3.29-1.23 3.29-1.23.64 1.66.24 2.88.12 3.18a4.65 4.65 0 0 1 1.23 3.22c0 4.61-2.8 5.63-5.48 5.92.42.36.81 1.1.81 2.22l-.01 3.29c0 .31.2.69.82.57A12 12 0 0 0 12 .3" />
    </svg>
  );
}

function UpdateButton() {
  const check = useMutation({
    mutationFn: () => withMinimumDuration(api.checkForUpdate()),
    onSuccess: (version) => {
      if (version) notifyUpdate(version);
      else toast.success('VNexus is up to date.');
    },
    onError: (error) => toast.error(errorMessage(error))
  });
  return (
    <Button
      variant="outline"
      className="w-full"
      onClick={() => check.mutate()}
      disabled={check.isPending}
    >
      <PendingLabel pending={check.isPending}>
        <RefreshCw />
        Check for Updates
      </PendingLabel>
    </Button>
  );
}

interface SettingsInfoPanelProps {
  version: string;
  gameCount: number;
  totalPlaytimeSeconds: number;
  isExporting: boolean;
  isImporting: boolean;
  transferBusy: boolean;
  onExport: () => void;
  onImport: () => void;
  onReset: () => void;
  onClearLibrary: () => void;
}

function AboutCard({
  version,
  gameCount,
  totalPlaytimeSeconds
}: Pick<
  SettingsInfoPanelProps,
  'version' | 'gameCount' | 'totalPlaytimeSeconds'
>) {
  return (
    <Card className="glassmorphism border-border/30">
      <CardHeader>
        <CardTitle>About VNexus</CardTitle>
        <CardAction>
          <Button
            variant="ghost"
            size="icon-sm"
            aria-label="Open GitHub repository"
            title="GitHub repository"
            onClick={() => openExternal(REPOSITORY_URL)}
          >
            <GitHubIcon />
          </Button>
        </CardAction>
      </CardHeader>
      <CardContent>
        <div className="flex items-center justify-start gap-4">
          <img
            className="size-16 rounded-xl"
            src={appIcon}
            alt="VNexus app icon"
            width={64}
            height={64}
          />
          <div className="text-left">
            <h3 className="font-semibold">
              VNexus {version === 'dev' ? version : `v${version}`}
            </h3>
            <p className="text-sm text-muted-foreground">
              Visual Novel Game Launcher
            </p>
            <p className="text-sm text-muted-foreground italic">
              Developed by: KidiXDev
            </p>
          </div>
        </div>
        <Separator />
        <dl className="space-y-2 text-sm">
          <div className="flex justify-between gap-4">
            <dt className="text-muted-foreground">Games in library:</dt>
            <dd className="tabular-nums">{gameCount}</dd>
          </div>
          <div className="flex justify-between gap-4">
            <dt className="text-muted-foreground">Total playtime:</dt>
            <dd className="tabular-nums">
              {formatPlaytime(totalPlaytimeSeconds)}
            </dd>
          </div>
        </dl>
        <UpdateButton />
        <Button
          variant="outline"
          className="w-full"
          onClick={() =>
            void api
              .openLogsFolder()
              .catch((error) => toast.error(errorMessage(error)))
          }
        >
          <FolderOpen />
          Open Logs Folder
        </Button>
      </CardContent>
    </Card>
  );
}

function TransferCard(
  props: Pick<
    SettingsInfoPanelProps,
    | 'isExporting'
    | 'isImporting'
    | 'transferBusy'
    | 'onExport'
    | 'onImport'
    | 'onReset'
  >
) {
  return (
    <Card className="glassmorphism border-border/30">
      <CardHeader>
        <CardTitle>Export &amp; Import</CardTitle>
      </CardHeader>
      <CardContent>
        <Button
          variant="outline"
          className="w-full"
          onClick={props.onExport}
          disabled={props.transferBusy}
        >
          <PendingLabel pending={props.isExporting}>
            Export Library
          </PendingLabel>
        </Button>
        <Button
          variant="outline"
          className="w-full"
          onClick={props.onImport}
          disabled={props.transferBusy}
        >
          <PendingLabel pending={props.isImporting}>
            Import Library
          </PendingLabel>
        </Button>
        <Button variant="outline" className="w-full" onClick={props.onReset}>
          Reset Settings
        </Button>
      </CardContent>
    </Card>
  );
}

function DangerCard({
  onClearLibrary
}: Pick<SettingsInfoPanelProps, 'onClearLibrary'>) {
  return (
    <Card className="glassmorphism border-red-500/30 bg-red-500/5">
      <CardHeader>
        <CardTitle className="text-red-400">Danger Zone</CardTitle>
      </CardHeader>
      <CardContent>
        <p className="text-sm text-muted-foreground">
          These actions are irreversible. Please proceed with caution.
        </p>
        <Button
          variant="destructive"
          className="w-full"
          onClick={onClearLibrary}
        >
          Clear All Games
        </Button>
      </CardContent>
    </Card>
  );
}

export function SettingsInfoPanel(props: SettingsInfoPanelProps) {
  return (
    <aside className="space-y-6">
      <AboutCard {...props} />
      <TransferCard {...props} />
      <DangerCard {...props} />
    </aside>
  );
}
