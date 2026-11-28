import { useMutation, useQuery } from '@tanstack/react-query';
import { useState } from 'react';
import { toast } from 'sonner';

import { useConfirm } from '@/components/ConfirmProvider';
import { ErrorState, LoadingState, Page } from '@/components/Page';
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue
} from '@/components/ui/select';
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
import { SettingsInfoPanel } from './components/SettingsInfoPanel';
import { SettingRow, SettingsSection } from './components/SettingsSection';
import {
  TransferProgressDialog,
  type TransferResult
} from './components/TransferProgressDialog';

const selectOptions = {
  startup: [
    ['off', 'Off'],
    ['window', 'Open Window'],
    ['tray', 'Minimized to Tray']
  ],
  gameLaunch: [
    ['none', 'Do Nothing'],
    ['minimize', 'Minimize'],
    ['hide', 'Hide to Tray']
  ],
  explicit: [
    ['safe', 'Safe'],
    ['suggestive', 'Suggestive'],
    ['explicit', 'Explicit']
  ],
  violence: [
    ['safe', 'Safe'],
    ['mild', 'Mild'],
    ['graphic', 'Graphic']
  ],
  filtered: [
    ['hide', 'Hide'],
    ['show', 'Show']
  ],
  spoiler: [
    ['none', 'No Spoilers'],
    ['minor', 'Minor'],
    ['major', 'Major']
  ]
} as const;

function ContentSelect({
  id,
  value,
  options,
  onChange
}: {
  id: string;
  value: string;
  options: ReadonlyArray<readonly [string, string]>;
  onChange: (value: string) => void;
}) {
  return (
    <Select
      value={value}
      onValueChange={(nextValue) => {
        if (nextValue) onChange(nextValue);
      }}
    >
      <SelectTrigger id={id} className="w-45">
        <SelectValue>
          {options.find(([optionValue]) => optionValue === value)?.[1] ?? value}
        </SelectValue>
      </SelectTrigger>
      <SelectContent>
        {options.map(([optionValue, label]) => (
          <SelectItem key={optionValue} value={optionValue}>
            {label}
          </SelectItem>
        ))}
      </SelectContent>
    </Select>
  );
}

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
      <div className="grid grid-cols-1 gap-8 pb-8 lg:grid-cols-3">
        <div className="space-y-6 lg:col-span-2">
          <SettingsSection
            title="General"
            description="Control how VNexus starts, closes, and updates"
          >
            <SettingRow
              id="startup-mode"
              title="Start with Windows"
              description="Open VNexus automatically when you sign in to Windows."
            >
              <ContentSelect
                id="startup-mode"
                value={config.startup}
                options={selectOptions.startup}
                onChange={(startup) =>
                  save({ startup: startup as AppConfig['startup'] })
                }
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
              <ContentSelect
                id="game-launch-action"
                value={config.onGameLaunch}
                options={selectOptions.gameLaunch}
                onChange={(onGameLaunch) =>
                  save({
                    onGameLaunch: onGameLaunch as AppConfig['onGameLaunch']
                  })
                }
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
            title="Playtime"
            description="Adjust how VNexus tracks time spent in games"
          >
            <SettingRow
              id="idle-detection"
              title="Idle Detection"
              description="Pause playtime after 5 minutes without keyboard or mouse input. Not recommended if you use auto-play."
            >
              <Switch
                id="idle-detection"
                checked={config.idleDetection}
                onCheckedChange={(checked) => void setIdleDetection(checked)}
              />
            </SettingRow>
          </SettingsSection>

          <SettingsSection
            title="Apps Integration"
            description="Connect VNexus with other apps"
          >
            <SettingRow
              id="discord-rpc"
              title="Discord Rich Presence"
              description="Enable to show currently playing game in your Discord status."
            >
              <Switch
                id="discord-rpc"
                checked={config.discordRpc}
                onCheckedChange={(checked) => save({ discordRpc: checked })}
              />
            </SettingRow>
          </SettingsSection>

          <SettingsSection
            title="Display"
            description="Adjust what VNexus shows on screen"
          >
            <SettingRow
              id="fps-counter"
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
            title="VNDB Content Settings"
            description="Configure content filtering for VNDB integration"
          >
            <SettingRow
              id="explicit-content"
              title="Explicit Content"
              description="Filter games based on explicit content level"
            >
              <ContentSelect
                id="explicit-content"
                value={config.vndbContent.explicit}
                options={selectOptions.explicit}
                onChange={(explicit) =>
                  save({
                    vndbContent: {
                      ...config.vndbContent,
                      explicit: explicit as AppConfig['vndbContent']['explicit']
                    }
                  })
                }
              />
            </SettingRow>
            <SettingRow
              id="violence-content"
              title="Violence Content"
              description="Filter games based on violence level"
            >
              <ContentSelect
                id="violence-content"
                value={config.vndbContent.violence}
                options={selectOptions.violence}
                onChange={(violence) =>
                  save({
                    vndbContent: {
                      ...config.vndbContent,
                      violence: violence as AppConfig['vndbContent']['violence']
                    }
                  })
                }
              />
            </SettingRow>
            <SettingRow
              id="filtered-content"
              title="Content Filter"
              description="Show or hide filtered content"
            >
              <ContentSelect
                id="filtered-content"
                value={config.vndbContent.filtered}
                options={selectOptions.filtered}
                onChange={(filtered) =>
                  save({
                    vndbContent: {
                      ...config.vndbContent,
                      filtered: filtered as AppConfig['vndbContent']['filtered']
                    }
                  })
                }
              />
            </SettingRow>
            <SettingRow
              id="spoiler-level"
              title="Spoiler Level"
              description="Control spoiler visibility in game information"
            >
              <ContentSelect
                id="spoiler-level"
                value={config.vndbContent.spoiler}
                options={selectOptions.spoiler}
                onChange={(spoiler) =>
                  save({
                    vndbContent: {
                      ...config.vndbContent,
                      spoiler: spoiler as AppConfig['vndbContent']['spoiler']
                    }
                  })
                }
              />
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
          onReset={() =>
            void confirm({
              title: 'Reset Settings',
              description:
                'Reset all settings, including translator settings, to their default values? This cannot be undone.',
              confirmLabel: 'Reset',
              destructive: false,
              action: () => reset.mutateAsync()
            })
          }
          onClearLibrary={() =>
            void confirm({
              title: 'Clear All Games',
              description:
                'Remove every game record and all VNexus-managed cover files? Installed game folders will not be deleted.',
              confirmLabel: 'Delete All',
              action: () => clear.mutateAsync()
            })
          }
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
