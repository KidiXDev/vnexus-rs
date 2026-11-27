import { useQuery } from '@tanstack/react-query';
import {
  BookA,
  Download,
  Keyboard,
  Languages,
  PanelsTopLeft,
  Play,
  Settings2,
  Square,
  Wand2
} from 'lucide-react';
import { useEffect, useState } from 'react';
import { toast } from 'sonner';

import { ErrorState, LoadingState, Page } from '@/components/Page';
import { SegmentedTabs, type SegmentedTab } from '@/components/SegmentedTabs';
import { Button } from '@/components/ui/button';
import {
  api,
  disposeListeners,
  errorMessage,
  onTranslatorStatus
} from '@/lib/api';
import { queryClient } from '@/lib/query';
import { DictionariesTab } from '@/pages/translator/components/DictionariesTab';
import { GeneralTab } from '@/pages/translator/components/GeneralTab';
import { OverlaySection } from '@/pages/translator/components/OverlaySection';
import { ProcessingSection } from '@/pages/translator/components/ProcessingSection';
import { ProvidersSection } from '@/pages/translator/components/ProvidersSection';
import { ShortcutsTab } from '@/pages/translator/components/ShortcutsTab';
import {
  translatorStatusKey,
  useTranslatorConfig
} from '@/pages/translator/use-translator-settings';
import type { TranslatorStatus } from '@/types/translator';

type TranslatorTab =
  | 'general'
  | 'providers'
  | 'processing'
  | 'dictionaries'
  | 'overlay'
  | 'shortcuts';

const TABS: SegmentedTab<TranslatorTab>[] = [
  { value: 'general', label: 'General', icon: Settings2 },
  { value: 'providers', label: 'Providers', icon: Languages },
  { value: 'processing', label: 'Processing', icon: Wand2 },
  { value: 'dictionaries', label: 'Dictionaries', icon: BookA },
  { value: 'overlay', label: 'Overlay', icon: PanelsTopLeft },
  { value: 'shortcuts', label: 'Shortcuts', icon: Keyboard }
];

const TITLE = 'Translator';
const SUBTITLE = 'Configure your translation setting';

export default function TranslatorPage() {
  const { query, config, commit } = useTranslatorConfig();
  const keyStatuses = useQuery({
    queryKey: ['translator-keys'],
    queryFn: api.providerKeyStatus
  });
  const status = useQuery({
    queryKey: translatorStatusKey,
    queryFn: api.translatorStatus
  });
  const [tab, setTab] = useState<TranslatorTab>('general');

  useEffect(
    () =>
      disposeListeners(
        onTranslatorStatus((next) =>
          queryClient.setQueryData<TranslatorStatus>(
            translatorStatusKey,
            (current) => ({
              ...next,
              hotkeyErrors: current?.hotkeyErrors ?? []
            })
          )
        )
      ),
    []
  );

  if (query.isPending)
    return (
      <Page title={TITLE} subtitle={SUBTITLE}>
        <LoadingState label="Loading translator settings..." />
      </Page>
    );
  if (query.isError || !config)
    return (
      <Page title={TITLE} subtitle={SUBTITLE}>
        <ErrorState
          message={errorMessage(query.error)}
          retry={() => void query.refetch()}
        />
      </Page>
    );

  return (
    <Page
      title={TITLE}
      subtitle={SUBTITLE}
      actions={
        status.data?.installed ? (
          <div className="flex items-center gap-3">
            <span className="text-sm text-muted-foreground">
              LunaTranslator {status.data.components?.installedVersion}
            </span>
            <TranslatorToggle status={status.data} />
          </div>
        ) : (
          <ComponentsStatus
            components={status.data?.components}
            onInstalled={() => void status.refetch()}
          />
        )
      }
    >
      <div className="flex flex-col gap-8 pb-8">
        <SegmentedTabs tabs={TABS} value={tab} onChange={setTab} />
        <div
          key={tab}
          className="animate-in duration-200 fade-in slide-in-from-bottom-1 motion-reduce:animate-none"
        >
          {tab === 'general' && (
            <GeneralTab config={config} onChange={commit} />
          )}
          {tab === 'providers' && (
            <ProvidersSection
              providers={config.providers}
              keyStatuses={keyStatuses.data ?? []}
              onChange={(providers) => commit({ ...config, providers })}
              onKeyChange={() => void keyStatuses.refetch()}
            />
          )}
          {tab === 'processing' && (
            <ProcessingSection
              processors={config.processors}
              onChange={(processors) => commit({ ...config, processors })}
            />
          )}
          {tab === 'dictionaries' && (
            <DictionariesTab config={config} onChange={commit} />
          )}
          {tab === 'overlay' && (
            <OverlaySection
              overlay={config.overlay}
              providers={config.providers}
              onChange={(overlay) => commit({ ...config, overlay })}
            />
          )}
          {tab === 'shortcuts' && (
            <ShortcutsTab
              config={config}
              hotkeyErrors={status.data?.hotkeyErrors ?? []}
              onChange={commit}
            />
          )}
        </div>
      </div>
    </Page>
  );
}

function TranslatorToggle({ status }: { status: TranslatorStatus }) {
  const [pending, setPending] = useState(false);
  const running = status.gameId !== null;

  const toggle = async () => {
    setPending(true);
    try {
      await api.translatorAction('toggleTranslator');
    } catch (error) {
      toast.error(errorMessage(error));
    } finally {
      setPending(false);
    }
  };

  return (
    <Button
      variant={running ? 'outline' : 'default'}
      disabled={pending}
      title={
        running
          ? `Translating ${status.gameTitle ?? 'the running game'}`
          : 'Detect the running game and attach the translator'
      }
      onClick={() => void toggle()}
    >
      {running ? <Square /> : <Play />}
      {running ? 'Stop Translator' : 'Start Translator'}
    </Button>
  );
}

function ComponentsStatus({
  components,
  onInstalled
}: {
  components: TranslatorStatus['components'] | undefined;
  onInstalled: () => void;
}) {
  const [progress, setProgress] = useState<number | null>(null);

  const install = async () => {
    setProgress(0);
    try {
      await api.installTranslatorComponents((update) =>
        setProgress(
          update.total > 0
            ? Math.round((update.completed / update.total) * 100)
            : 0
        )
      );
      toast.success('Translation components installed');
      onInstalled();
    } catch (error) {
      toast.error(errorMessage(error));
    } finally {
      setProgress(null);
    }
  };

  if (!components) return null;

  const action = {
    missing: 'Install Components',
    current: 'Install Components',
    updateAvailable: 'Update Components',
    reinstall: 'Reinstall Components'
  }[components.state];
  const detectedVersion = components.installedVersion
    ? `Detected ${components.installedVersion}. `
    : components.state === 'reinstall'
      ? 'Existing components could not be verified. '
      : '';

  return (
    <Button
      disabled={progress !== null}
      title={`${detectedVersion}LunaTranslator ${components.targetVersion} hook engine and Magpie. Verified after download.`}
      onClick={() => void install()}
    >
      <Download />
      {progress === null
        ? `${action} (${components.targetVersion})`
        : `Installing… ${progress}%`}
    </Button>
  );
}
