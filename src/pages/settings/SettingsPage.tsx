import { useMutation, useQuery } from '@tanstack/react-query';
import {
  Camera,
  Clock,
  FolderOpen,
  Gamepad2,
  Gauge,
  Link,
  Radio,
  RotateCcw,
  ShieldCheck,
  SlidersHorizontal,
  Trash2,
  TriangleAlert
} from 'lucide-react';
import { useState } from 'react';
import { toast } from 'sonner';

import { useConfirm } from '@/components/ConfirmProvider';
import { ErrorState, LoadingState, Page } from '@/components/Page';
import { ShortcutInput } from '@/components/ShortcutInput';
import { Button } from '@/components/ui/button';
import { Switch } from '@/components/ui/switch';
import { useModal } from '@/hooks/use-modal';
import { api, dialogs, errorMessage } from '@/lib/api';
import {
  bootstrapQueryOptions,
  queryClient,
  queryKeys,
  refreshGameQueries
} from '@/lib/query';
import { withMinimumDuration } from '@/lib/utils';
import { OptionSelect } from '@/pages/translator/components/fields';
import { useUiStore } from '@/stores/ui-store';
import type {
  AppConfig,
  BootstrapData,
  ConflictPolicy,
  PackagePreview,
  TransferProgress,
  TransferReport
} from '@/types/models';

import { PackageImportDialog } from './components/PackageImportDialog';
import { RemotePlaySection } from './components/RemotePlaySection';
import { SettingsInfoPanel } from './components/SettingsInfoPanel';
import {
  SegmentedChoice,
  SettingRow,
  SettingsSection
} from './components/SettingsSection';
import {
  TransferProgressDialog,
  type TransferResult
} from './components/TransferProgressDialog';

const selectOptions = {
  startup: [
    ['off', 'Off'],
    ['window', 'Open Window'],
    ['tray', 'Minimized to Tray']
  ] as ReadonlyArray<readonly [AppConfig['startup'], string]>,
  gameLaunch: [
    ['none', 'Do Nothing'],
    ['minimize', 'Minimize'],
    ['hide', 'Hide to Tray']
  ] as ReadonlyArray<readonly [AppConfig['onGameLaunch'], string]>,
  explicit: [
    ['safe', 'Safe'],
    ['suggestive', 'Suggestive'],
    ['explicit', 'Explicit']
  ] as ReadonlyArray<readonly [AppConfig['vndbContent']['explicit'], string]>,
  violence: [
    ['safe', 'Safe'],
    ['mild', 'Mild'],
    ['graphic', 'Graphic']
  ] as ReadonlyArray<readonly [AppConfig['vndbContent']['violence'], string]>,
  filtered: [
    ['hide', 'Hide'],
    ['show', 'Show']
  ] as ReadonlyArray<readonly [AppConfig['vndbContent']['filtered'], string]>,
  spoiler: [
    ['none', 'No Spoilers'],
    ['minor', 'Minor'],
    ['major', 'Major']
  ] as ReadonlyArray<readonly [AppConfig['vndbContent']['spoiler'], string]>
};

const TRANSFER_MIN_MS = 1200;

function initialProgress(phase: string): TransferProgress {
  return { phase, completed: 0, total: 0 };
}

function reportResult(verb: string, report: TransferReport): TransferResult {
  const parts = [
    `${verb} ${report.imported} game${report.imported === 1 ? '' : 's'}`
  ];
  if (report.replaced > 0) parts.push(`${report.replaced} replaced`);
  if (report.skipped > 0) parts.push(`${report.skipped} skipped`);
  return {
    status: 'success',
    message: `${parts.join(', ')}.`,
    warnings: report.warnings
  };
}

function errorResult(error: unknown): TransferResult {
  return { status: 'error', message: errorMessage(error), warnings: [] };
}

export default function SettingsPage() {
  const bootstrap = useQuery(bootstrapQueryOptions);
  const setView = useUiStore((state) => state.setView);
  const confirm = useConfirm();
  const [packagePath, setPackagePath] = useState<string | null>(null);
  const packageModal = useModal<PackagePreview>();
  const packagePreview = packageModal.data;
  const progressModal = useModal<TransferProgress>();
  const progress = progressModal.data;
  const setProgress = (next: TransferProgress | null) =>
    next ? progressModal.show(next) : progressModal.close();
  const [activeTransfer, setActiveTransfer] = useState<
    'export' | 'import' | null
  >(null);
  const [transferResult, setTransferResult] = useState<TransferResult | null>(
    null
  );
  const [inspectingPackage, setInspectingPackage] = useState(false);

  const updateConfig = useMutation({
    scope: { id: 'settings-config' },
    mutationFn: api.updateConfig,
    onError: (error) => {
      void bootstrap.refetch();
      toast.error(errorMessage(error));
    }
  });

  const reset = useMutation({
    scope: { id: 'settings-config' },
    mutationFn: () => withMinimumDuration(api.resetConfig()),
    onSuccess: (config) => {
      if (bootstrap.data) {
        queryClient.setQueryData(queryKeys.bootstrap, {
          ...bootstrap.data,
          config
        });
      }
      setView(config.libraryView);
      toast.success('Settings have been reset to default values.');
    },
    onError: (error) => toast.error(errorMessage(error))
  });

  const clear = useMutation({
    mutationFn: () => withMinimumDuration(api.clearLibrary()),
    onSuccess: async () => {
      await refreshGameQueries();
      toast.success('All games have been removed from your library.');
    },
    onError: (error) => toast.error(errorMessage(error))
  });

  const importing = useMutation({
    mutationFn: ({ path, policy }: { path: string; policy: ConflictPolicy }) =>
      withMinimumDuration(
        api.importLibraryPackage(path, policy, setProgress),
        TRANSFER_MIN_MS
      ),
    onSuccess: async (report) => {
      setTransferResult(reportResult('Imported', report));
      await refreshGameQueries();
    },
    onError: (error) => setTransferResult(errorResult(error))
  });

  const exporting = useMutation({
    mutationFn: (path: string) =>
      withMinimumDuration(
        api.exportLibraryPackage(path, setProgress),
        TRANSFER_MIN_MS
      ),
    onSuccess: () =>
      setTransferResult({
        status: 'success',
        message: 'Your library has been exported successfully.',
        warnings: []
      }),
    onError: (error) => setTransferResult(errorResult(error))
  });

  const finishTransfer = (open: boolean) => {
    if (open) return;
    setTransferResult(null);
    setActiveTransfer(null);
  };

  const config = bootstrap.data?.config;
  const save = (changes: Parameters<typeof api.updateConfig>[0]) => {
    const current = queryClient.getQueryData<BootstrapData>(
      queryKeys.bootstrap
    );
    if (!current) return;
    const next = { ...current.config, ...changes };
    queryClient.setQueryData(queryKeys.bootstrap, { ...current, config: next });
    updateConfig.mutate(changes);
  };

  async function setIdleDetection(enabled: boolean) {
    if (
      enabled &&
      !(await confirm({
        title: 'Enable Idle Detection?',
        description:
          'This feature is not recommended. VNexus stops counting playtime after 5 minutes without keyboard or mouse input anywhere in Windows. It may not work for you if you regularly use auto-play in visual novels or play with a controller, because that time will not be counted.',
        confirmLabel: 'Enable Anyway',
        destructive: false
      }))
    )
      return;
    save({ idleDetection: enabled });
  }

  async function chooseImport() {
    try {
      const path = await dialogs.package();
      if (typeof path !== 'string') return;
      setInspectingPackage(true);
      setPackagePath(path);
      packageModal.show(
        await withMinimumDuration(api.inspectLibraryPackage(path))
      );
    } catch (error) {
      setPackagePath(null);
      packageModal.close();
      toast.error(errorMessage(error));
    } finally {
      setInspectingPackage(false);
    }
  }

  async function chooseExport() {
    try {
      const path = await dialogs.exportPackage();
      if (!path) return;
      setActiveTransfer('export');
      setProgress(initialProgress('Preparing library package'));
      exporting.mutate(
        path.toLowerCase().endsWith('.vnxpkg') ? path : `${path}.vnxpkg`
      );
    } catch (error) {
      toast.error(errorMessage(error));
    }
  }

  if (bootstrap.isPending) {
    return (
      <Page title="Settings" subtitle="Customize your VNexus experience">
        <LoadingState label="Loading settings..." />
      </Page>
    );
  }

  if (bootstrap.isError || !bootstrap.data || !config) {
    return (
      <Page title="Settings" subtitle="Customize your VNexus experience">
        <ErrorState
          message={errorMessage(bootstrap.error)}
          retry={() => void bootstrap.refetch()}
        />
      </Page>
    );
  }

  const transferBusy =
    importing.isPending || exporting.isPending || inspectingPackage;
  return (
    <Page title="Settings" subtitle="Customize your VNexus experience">
      <div className="grid grid-cols-1 items-start gap-6 pb-8 lg:grid-cols-[minmax(0,1fr)_20rem] xl:grid-cols-[minmax(0,1fr)_22rem]">
        <div className="min-w-0 space-y-6">
          <SettingsSection
            icon={SlidersHorizontal}
            title="General"
            description="Control how VNexus starts, closes, and checks for updates."
            divided
          >
            <SettingRow
              id="startup-mode"
              title="Start with Windows"
              description="Open VNexus automatically when you sign in to Windows."
            >
              <OptionSelect
                id="startup-mode"
                value={config.startup}
                options={selectOptions.startup}
                onChange={(startup) => save({ startup })}
              />
            </SettingRow>
            <SettingRow
              id="close-to-tray"
              title="Close to Tray"
              description="Keep VNexus running in the tray when the window is closed."
            >
              <Switch
                id="close-to-tray"
                checked={config.closeToTray}
                onCheckedChange={(checked) => save({ closeToTray: checked })}
              />
            </SettingRow>
            <SettingRow
              id="game-launch-action"
              title="When a Game Launches"
              description="VNexus comes back once the last running game exits."
            >
              <OptionSelect
                id="game-launch-action"
                value={config.onGameLaunch}
                options={selectOptions.gameLaunch}
                onChange={(onGameLaunch) => save({ onGameLaunch })}
              />
            </SettingRow>
            <SettingRow
              id="check-updates"
              title="Automatic Update Check"
              description="Look for a new release when VNexus starts and offer to install it."
            >
              <Switch
                id="check-updates"
                checked={config.checkUpdates}
                onCheckedChange={(checked) => save({ checkUpdates: checked })}
              />
            </SettingRow>
          </SettingsSection>

          <SettingsSection
            icon={Gamepad2}
            title="Gameplay & Display"
            description="Adjust playtime tracking, external integrations, and on-screen indicators."
            divided
          >
            <SettingRow
              id="idle-detection"
              icon={Clock}
              title="Idle Detection"
              description="Pause playtime after 5 minutes without keyboard or mouse input. Not recommended if you use auto-play."
            >
              <Switch
                id="idle-detection"
                checked={config.idleDetection}
                onCheckedChange={(checked) => void setIdleDetection(checked)}
              />
            </SettingRow>
            <SettingRow
              id="discord-rpc"
              icon={Radio}
              title="Discord Rich Presence"
              description="Show your currently playing visual novel in your Discord status."
            >
              <Switch
                id="discord-rpc"
                checked={config.discordRpc}
                onCheckedChange={(checked) => save({ discordRpc: checked })}
              />
            </SettingRow>
            <SettingRow
              id="discord-buttons"
              icon={Link}
              title="Rich Presence Buttons"
              description="Show the official site and GitHub buttons in your Discord status."
            >
              <Switch
                id="discord-buttons"
                checked={config.discordButtons}
                disabled={!config.discordRpc}
                onCheckedChange={(checked) => save({ discordButtons: checked })}
              />
            </SettingRow>
            <SettingRow
              id="fps-counter"
              icon={Gauge}
              title="FPS Counter"
              description="Show the current frame rate in the bottom-right corner."
            >
              <Switch
                id="fps-counter"
                checked={config.showFpsCounter}
                onCheckedChange={(checked) => save({ showFpsCounter: checked })}
              />
            </SettingRow>
          </SettingsSection>

          <SettingsSection
            icon={Camera}
            title="Screenshots"
            description="Save a picture of only the game. Games launched through Steam use Steam's own shortcut."
            divided
          >
            <SettingRow id="screenshot-hotkey" title="Shortcut">
              <ShortcutInput
                id="screenshot-hotkey"
                label="Screenshot"
                value={config.screenshotHotkey}
                onChange={(hotkey) => save({ screenshotHotkey: hotkey ?? '' })}
              />
            </SettingRow>
            <SettingRow id="screenshots-folder" title="Folder">
              <Button
                id="screenshots-folder"
                variant="outline"
                onClick={() =>
                  void api
                    .openScreenshotsFolder()
                    .catch((error) => toast.error(errorMessage(error)))
                }
              >
                <FolderOpen />
                Open Screenshots Folder
              </Button>
            </SettingRow>
          </SettingsSection>

          <RemotePlaySection
            config={config.remotePlay}
            onChange={(remotePlay) => save({ remotePlay })}
          />

          <SettingsSection
            icon={ShieldCheck}
            title="VNDB Content"
            description="Configure content filtering and spoiler visibility for VNDB metadata."
            divided
          >
            <SettingRow
              id="explicit-content"
              title="Explicit Content"
              description="Filter games and screenshots based on explicit content level."
            >
              <SegmentedChoice
                id="explicit-content"
                value={config.vndbContent.explicit}
                options={selectOptions.explicit}
                onChange={(explicit) =>
                  save({
                    vndbContent: { ...config.vndbContent, explicit }
                  })
                }
              />
            </SettingRow>
            <SettingRow
              id="violence-content"
              title="Violence Content"
              description="Filter games and screenshots based on violence level."
            >
              <SegmentedChoice
                id="violence-content"
                value={config.vndbContent.violence}
                options={selectOptions.violence}
                onChange={(violence) =>
                  save({
                    vndbContent: { ...config.vndbContent, violence }
                  })
                }
              />
            </SettingRow>
            <SettingRow
              id="filtered-content"
              title="Content Filter"
              description="Choose whether filtered VNDB media is hidden or shown."
            >
              <SegmentedChoice
                id="filtered-content"
                value={config.vndbContent.filtered}
                options={selectOptions.filtered}
                onChange={(filtered) =>
                  save({
                    vndbContent: { ...config.vndbContent, filtered }
                  })
                }
              />
            </SettingRow>
            <SettingRow
              id="spoiler-level"
              title="Spoiler Level"
              description="Control spoiler visibility across tags and character details."
            >
              <SegmentedChoice
                id="spoiler-level"
                value={config.vndbContent.spoiler}
                options={selectOptions.spoiler}
                onChange={(spoiler) =>
                  save({
                    vndbContent: { ...config.vndbContent, spoiler }
                  })
                }
              />
            </SettingRow>
          </SettingsSection>

          <SettingsSection
            icon={TriangleAlert}
            iconClassName="bg-destructive/10 text-destructive"
            className="border-destructive/30 bg-destructive/5"
            title="Danger Zone"
            description="Irreversible actions affecting your preferences or library records."
            divided
          >
            <SettingRow
              id="reset-settings"
              title="Reset Settings"
              description="Restore all preferences, including translator settings, to their default values."
            >
              <Button
                id="reset-settings"
                variant="outline"
                size="sm"
                onClick={() =>
                  void confirm({
                    title: 'Reset Settings',
                    description:
                      'Reset all settings, including translator settings, to their default values? This cannot be undone.',
                    confirmLabel: 'Reset',
                    destructive: false,
                    action: () => reset.mutateAsync()
                  })
                }
              >
                <RotateCcw />
                Reset Settings
              </Button>
            </SettingRow>
            <SettingRow
              id="clear-library"
              title="Clear All Games"
              description="Remove every game record and VNexus-managed cover file. Installed game folders stay untouched."
            >
              <Button
                id="clear-library"
                variant="destructive"
                size="sm"
                onClick={() =>
                  void confirm({
                    title: 'Clear All Games',
                    description:
                      'Remove every game record and all VNexus-managed cover files? Installed game folders will not be deleted.',
                    confirmLabel: 'Delete All',
                    action: () => clear.mutateAsync()
                  })
                }
              >
                <Trash2 />
                Clear All Games
              </Button>
            </SettingRow>
          </SettingsSection>
        </div>

        <SettingsInfoPanel
          version={bootstrap.data.appVersion}
          gameCount={bootstrap.data.stats.gameCount}
          totalPlaytimeSeconds={bootstrap.data.stats.totalPlaytimeSeconds}
          isExporting={exporting.isPending}
          isImporting={importing.isPending || inspectingPackage}
          transferBusy={transferBusy}
          onExport={() => void chooseExport()}
          onImport={() => void chooseImport()}
        />
      </div>

      <PackageImportDialog
        open={packageModal.open}
        preview={packagePreview}
        progress={activeTransfer === 'import' ? progress : null}
        result={activeTransfer === 'import' ? transferResult : null}
        busy={importing.isPending}
        onImport={(policy) => {
          if (!packagePath) return;
          setTransferResult(null);
          setActiveTransfer('import');
          setProgress(initialProgress('Preparing library package'));
          importing.mutate({ path: packagePath, policy });
        }}
        onClose={() => {
          if (!importing.isPending) {
            packageModal.close();
            setPackagePath(null);
          }
        }}
        onOpenChangeComplete={(open) => {
          packageModal.dialogProps.onOpenChangeComplete(open);
          finishTransfer(open);
        }}
      />

      <TransferProgressDialog
        open={progressModal.open && activeTransfer === 'export'}
        title="Exporting Library"
        progress={activeTransfer === 'export' ? progress : null}
        result={transferResult}
        onClose={progressModal.close}
        onOpenChangeComplete={(open) => {
          progressModal.dialogProps.onOpenChangeComplete(open);
          finishTransfer(open);
        }}
      />
    </Page>
  );
}
