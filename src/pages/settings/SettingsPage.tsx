import { withMinimumDuration } from '@/lib/utils';
import { useMutation, useQuery } from '@tanstack/react-query';
import { toast } from 'sonner';
import {
  DatabaseBackup,
  FolderSearch,
  HardDriveDownload,
  Loader2
} from 'lucide-react';
import { useState } from 'react';
import { ConfirmDialog } from '@/components/Modal';
import { ErrorState, LoadingState, Page } from '@/components/Page';
import { Button } from '@/components/ui/button';
import {
  Field,
  FieldContent,
  FieldDescription,
  FieldTitle
} from '@/components/ui/field';
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue
} from '@/components/ui/select';
import { Switch } from '@/components/ui/switch';
import { api, dialogs, errorMessage } from '@/lib/api';
import {
  bootstrapQueryOptions,
  queryClient,
  queryKeys,
  refreshGameQueries
} from '@/lib/query';
import { useUiStore } from '@/stores/ui-store';
import { useModal } from '@/hooks/use-modal';
import type {
  AppConfig,
  BootstrapData,
  ConflictPolicy,
  PackagePreview,
  TransferProgress,
  TransferReport
} from '@/types/models';
import { PackageImportDialog } from './components/PackageImportDialog';
import { SettingRow, SettingsSection } from './components/SettingsSection';
import { SettingsInfoPanel } from './components/SettingsInfoPanel';
import {
  TransferProgressDialog,
  type TransferResult
} from './components/TransferProgressDialog';

const selectOptions = {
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
  const confirmModal = useModal<'clear' | 'reset'>();
  const confirm = confirmModal.data;
  const [packagePath, setPackagePath] = useState<string | null>(null);
  const packageModal = useModal<PackagePreview>();
  const packagePreview = packageModal.data;
  const progressModal = useModal<TransferProgress>();
  const progress = progressModal.data;
  const setProgress = (next: TransferProgress | null) =>
    next ? progressModal.show(next) : progressModal.close();
  const [activeTransfer, setActiveTransfer] = useState<
    'export' | 'import' | 'migration' | null
  >(null);
  const [transferResult, setTransferResult] = useState<TransferResult | null>(
    null
  );
  const [inspectingPackage, setInspectingPackage] = useState(false);
  const [selectingMigration, setSelectingMigration] = useState(false);

  const updateConfig = useMutation({
    scope: { id: 'settings-config' },
    mutationFn: (config: AppConfig) => api.updateConfig(config),
    onError: (error) => {
      void bootstrap.refetch();
      toast.error(errorMessage(error));
    }
  });

  const reset = useMutation({
    mutationFn: () => withMinimumDuration(api.resetConfig()),
    onSuccess: (config) => {
      if (bootstrap.data) {
        queryClient.setQueryData(queryKeys.bootstrap, {
          ...bootstrap.data,
          config
        });
      }
      setView(config.libraryView);
      confirmModal.close();
      toast.success('Settings have been reset to default values.');
    },
    onError: (error) => toast.error(errorMessage(error))
  });

  const clear = useMutation({
    mutationFn: () => withMinimumDuration(api.clearLibrary()),
    onSuccess: async () => {
      confirmModal.close();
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

  const migration = useMutation({
    mutationFn: (sourceDir: string | null) =>
      withMinimumDuration(
        api.migrateLegacyLibrary(sourceDir ?? undefined, setProgress),
        TRANSFER_MIN_MS
      ),
    onSuccess: async (report) => {
      setTransferResult(reportResult('Migrated', report));
      await refreshGameQueries();
    },
    onError: (error) => setTransferResult(errorResult(error))
  });

  const finishTransfer = (open: boolean) => {
    if (open) return;
    setTransferResult(null);
    setActiveTransfer(null);
  };

  const config = bootstrap.data?.config;
  const save = (changes: Partial<AppConfig>) => {
    const current = queryClient.getQueryData<BootstrapData>(
      queryKeys.bootstrap
    );
    if (!current) return;
    const next = { ...current.config, ...changes };
    queryClient.setQueryData(queryKeys.bootstrap, { ...current, config: next });
    updateConfig.mutate(next);
  };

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

  function runMigration(sourceDir: string | null) {
    setActiveTransfer('migration');
    setProgress(initialProgress('Preparing Electron library'));
    migration.mutate(sourceDir);
  }

  async function migrateDetectedLibrary() {
    setSelectingMigration(true);
    try {
      const detected = await api.detectLegacyLibrary();
      if (detected.detected) {
        runMigration(null);
        return;
      }
      const folder = await dialogs.migrationFolder();
      if (typeof folder === 'string') runMigration(folder);
    } catch (error) {
      toast.error(errorMessage(error));
    } finally {
      setSelectingMigration(false);
    }
  }

  async function chooseMigrationFolder() {
    setSelectingMigration(true);
    try {
      const folder = await dialogs.migrationFolder();
      if (typeof folder === 'string') runMigration(folder);
    } catch (error) {
      toast.error(errorMessage(error));
    } finally {
      setSelectingMigration(false);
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
    importing.isPending ||
    exporting.isPending ||
    migration.isPending ||
    inspectingPackage ||
    selectingMigration;
  const legacy = bootstrap.data.legacyMigration;
  const migrationTitle = legacy.completed
    ? 'Electron library migration recorded'
    : legacy.detected
      ? 'Electron library detected'
      : 'No Electron library detected automatically';
  const migrationDescription = legacy.error
    ? legacy.error
    : legacy.detected && legacy.gameCount !== null
      ? `${legacy.gameCount} game${legacy.gameCount === 1 ? '' : 's'} found in the current Electron data folder.`
      : 'Choose the Electron data folder to migrate a library from another location.';

  return (
    <Page title="Settings" subtitle="Customize your VNexus experience">
      <div className="grid grid-cols-1 gap-8 pb-8 lg:grid-cols-3">
        <div className="space-y-6 lg:col-span-2">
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

          <SettingsSection
            title="Electron Library Migration"
            description="Move library data into VNexus without changing the original Electron files"
          >
            <Field>
              <div className="flex items-start gap-3 rounded-lg border border-border/40 bg-background/30 p-4">
                <HardDriveDownload className="mt-0.5 size-5 shrink-0 text-primary" />
                <FieldContent>
                  <FieldTitle>{migrationTitle}</FieldTitle>
                  <FieldDescription>{migrationDescription}</FieldDescription>
                </FieldContent>
              </div>
              <FieldDescription>
                Close Electron VNexus before starting. Migration copies data and
                leaves the source untouched.
              </FieldDescription>
              <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
                <Button
                  variant="outline"
                  onClick={() => void migrateDetectedLibrary()}
                  disabled={transferBusy}
                >
                  {migration.isPending || selectingMigration ? (
                    <Loader2 className="size-4 animate-spin" />
                  ) : (
                    <DatabaseBackup />
                  )}
                  Migrate Electron Library
                </Button>
                <Button
                  variant="outline"
                  onClick={() => void chooseMigrationFolder()}
                  disabled={transferBusy}
                >
                  <FolderSearch />
                  Choose Migration Folder
                </Button>
              </div>
            </Field>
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
          onReset={() => confirmModal.show('reset')}
          onClearLibrary={() => confirmModal.show('clear')}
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
        open={
          progressModal.open &&
          (activeTransfer === 'export' || activeTransfer === 'migration')
        }
        title={
          activeTransfer === 'export'
            ? 'Exporting Library'
            : 'Migrating Library'
        }
        progress={
          activeTransfer === 'export' || activeTransfer === 'migration'
            ? progress
            : null
        }
        result={transferResult}
        onClose={progressModal.close}
        onOpenChangeComplete={(open) => {
          progressModal.dialogProps.onOpenChangeComplete(open);
          finishTransfer(open);
        }}
      />

      <ConfirmDialog
        open={confirmModal.open}
        title={confirm === 'clear' ? 'Clear All Games' : 'Reset Settings'}
        description={
          confirm === 'clear'
            ? 'Remove every game record and all VNexus-managed cover files? Installed game folders will not be deleted.'
            : 'Are you sure you want to reset all settings to their default values? This action cannot be undone.'
        }
        confirmLabel={confirm === 'clear' ? 'Delete All' : 'Reset'}
        destructive={confirm === 'clear'}
        busy={confirm === 'clear' ? clear.isPending : reset.isPending}
        onClose={confirmModal.close}
        onOpenChangeComplete={confirmModal.dialogProps.onOpenChangeComplete}
        onConfirm={() =>
          confirm === 'clear' ? clear.mutate() : reset.mutate()
        }
      />
    </Page>
  );
}
