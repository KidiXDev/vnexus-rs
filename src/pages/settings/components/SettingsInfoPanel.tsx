import { Loader2 } from 'lucide-react';
import appIcon from '@/assets/vnexus.png';
import { RemoteImage } from '@/components/RemoteImage';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Separator } from '@/components/ui/separator';
import { formatPlaytime } from '@/lib/format';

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

function PendingLabel({ label }: { label: string }) {
  return (
    <>
      <Loader2 className="mr-2 size-4 animate-spin" />
      {label}
    </>
  );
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
      </CardHeader>
      <CardContent className="space-y-4">
        <div className="flex items-center justify-start gap-4">
          <RemoteImage
            className="size-16 rounded-xl"
            imageClassName="size-16"
            src={appIcon}
            alt="VNexus app icon"
          />
          <div className="text-left">
            <h3 className="font-semibold">VNexus v{version}</h3>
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
            <dd>{formatPlaytime(totalPlaytimeSeconds)}</dd>
          </div>
        </dl>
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
      <CardContent className="space-y-3">
        <Button
          variant="outline"
          className="w-full"
          onClick={props.onExport}
          disabled={props.transferBusy}
        >
          {props.isExporting ? (
            <PendingLabel label="Exporting..." />
          ) : (
            'Export Library'
          )}
        </Button>
        <Button
          variant="outline"
          className="w-full"
          onClick={props.onImport}
          disabled={props.transferBusy}
        >
          {props.isImporting ? (
            <PendingLabel label="Importing..." />
          ) : (
            'Import Library'
          )}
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
      <CardContent className="space-y-3">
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
