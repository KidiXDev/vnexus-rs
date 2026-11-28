import { useMutation } from '@tanstack/react-query';
import {
  Archive,
  Clock,
  FolderOpen,
  Gamepad2,
  PackageOpen,
  PackagePlus,
  RefreshCw,
  type LucideIcon
} from 'lucide-react';
import { toast } from 'sonner';

import { PendingLabel } from '@/components/PendingLabel';
import { TitledCard } from '@/components/TitledCard';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent } from '@/components/ui/card';
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger
} from '@/components/ui/tooltip';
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
    onSuccess: (update) => {
      if (update) notifyUpdate(update);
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

function SnapshotMetric({
  icon: Icon,
  label,
  value
}: {
  icon: LucideIcon;
  label: string;
  value: string;
}) {
  return (
    <div className="rounded-lg border border-border/40 bg-background/40 p-3">
      <dt className="flex items-center gap-1.5 text-xs text-muted-foreground">
        <Icon className="size-3.5 shrink-0" aria-hidden="true" />
        <span>{label}</span>
      </dt>
      <dd className="mt-1 truncate text-base font-semibold tabular-nums">
        {value}
      </dd>
    </div>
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
      <CardContent className="gap-4">
        <div className="flex items-start gap-3.5">
          <img
            className="size-14 shrink-0 rounded-xl shadow-sm ring-1 ring-border/40"
            src={appIcon}
            alt="VNexus app icon"
            width={56}
            height={56}
          />
          <div className="min-w-0 flex-1">
            <div className="flex items-center gap-2">
              <h2 className="font-heading text-base font-semibold">VNexus</h2>
              <Badge variant="secondary" className="font-mono tabular-nums">
                {version === 'dev' ? version : `v${version}`}
              </Badge>
            </div>
            <p className="mt-0.5 text-sm text-muted-foreground">
              Visual Novel Game Launcher
            </p>
            <p className="mt-0.5 text-xs text-muted-foreground">
              Developed by KidiXDev
            </p>
          </div>
          <Tooltip>
            <TooltipTrigger
              render={
                <Button
                  variant="ghost"
                  size="icon-sm"
                  aria-label="Open GitHub repository"
                  onClick={() => openExternal(REPOSITORY_URL)}
                />
              }
            >
              <GitHubIcon />
            </TooltipTrigger>
            <TooltipContent>GitHub repository</TooltipContent>
          </Tooltip>
        </div>

        <dl className="grid grid-cols-2 gap-2.5">
          <SnapshotMetric
            icon={Gamepad2}
            label="Games"
            value={String(gameCount)}
          />
          <SnapshotMetric
            icon={Clock}
            label="Playtime"
            value={formatPlaytime(totalPlaytimeSeconds)}
          />
        </dl>

        <div className="flex flex-col gap-2">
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
        </div>
      </CardContent>
    </Card>
  );
}

function LibraryBackupCard(
  props: Pick<
    SettingsInfoPanelProps,
    'isExporting' | 'isImporting' | 'transferBusy' | 'onExport' | 'onImport'
  >
) {
  return (
    <TitledCard
      icon={Archive}
      title="Library Backup"
      description="Export or restore your library metadata and covers as a .vnxpkg archive."
      headerClassName="border-b border-border/40 pb-5"
      contentClassName="gap-2"
    >
      <Button
        variant="outline"
        className="w-full"
        onClick={props.onExport}
        disabled={props.transferBusy}
      >
        <PendingLabel pending={props.isExporting}>
          <PackagePlus />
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
          <PackageOpen />
          Import Library
        </PendingLabel>
      </Button>
    </TitledCard>
  );
}

export function SettingsInfoPanel(props: SettingsInfoPanelProps) {
  return (
    <aside className="space-y-6 lg:sticky lg:top-8">
      <AboutCard {...props} />
      <LibraryBackupCard {...props} />
    </aside>
  );
}
