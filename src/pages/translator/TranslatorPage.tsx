import { useQuery } from '@tanstack/react-query';
import { useDebouncedCallback } from 'use-debounce';
import { useEffect, useState } from 'react';
import { toast } from 'sonner';
import {
  BookA,
  CircleCheck,
  Download,
  Keyboard,
  Languages,
  PanelsTopLeft,
  Settings2,
  Wand2
} from 'lucide-react';
import { ErrorState, LoadingState, Page } from '@/components/Page';
import { SegmentedTabs, type SegmentedTab } from '@/components/SegmentedTabs';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { api, errorMessage } from '@/lib/api';
import { queryClient } from '@/lib/query';
import { DictionariesTab } from '@/pages/translator/components/DictionariesTab';
import { GeneralTab } from '@/pages/translator/components/GeneralTab';
import { OverlaySection } from '@/pages/translator/components/OverlaySection';
import { ProcessingSection } from '@/pages/translator/components/ProcessingSection';
import { ProvidersSection } from '@/pages/translator/components/ProvidersSection';
import { ShortcutsTab } from '@/pages/translator/components/ShortcutsTab';
import type { TranslatorConfig, TranslatorStatus } from '@/types/translator';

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

const CONFIG_KEY = ['translator-config'];
const STATUS_KEY = ['translator-status'];
const TITLE = 'Translator';
const SUBTITLE = 'Hook, translate, and overlay visual novel text';

export default function TranslatorPage() {
  const query = useQuery({
    queryKey: CONFIG_KEY,
    queryFn: api.getTranslatorConfig
  });
  const keyStatuses = useQuery({
    queryKey: ['translator-keys'],
    queryFn: api.providerKeyStatus
  });
  const status = useQuery({
    queryKey: STATUS_KEY,
    queryFn: api.translatorStatus,
    refetchInterval: 4000
  });

  const [config, setConfig] = useState<TranslatorConfig | null>(null);
  const [tab, setTab] = useState<TranslatorTab>('general');

  useEffect(() => {
    if (query.data && !config) setConfig(query.data);
  }, [query.data, config]);

  const persist = useDebouncedCallback((next: TranslatorConfig) => {
    void api
      .updateTranslatorConfig(next)
      .then(() => status.refetch())
      .catch((error) => toast.error(errorMessage(error)));
  }, 400);

  const commit = (next: TranslatorConfig) => {
    setConfig(next);
    queryClient.setQueryData(CONFIG_KEY, next);
    persist(next);
  };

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
        <ComponentsStatus
          installed={status.data?.installed}
          onInstalled={() => {
            queryClient.setQueryData<TranslatorStatus>(
              STATUS_KEY,
              (current) => current && { ...current, installed: true }
            );
            void status.refetch();
          }}
        />
      }
    >
      <div className="flex flex-col gap-8 pb-8">
        <SegmentedTabs tabs={TABS} value={tab} onChange={setTab} />
        <div
          key={tab}
          className="animate-in fade-in slide-in-from-bottom-1 duration-200 motion-reduce:animate-none"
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

function ComponentsStatus({
  installed,
  onInstalled
}: {
  installed: boolean | undefined;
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

  if (installed)
    return (
      <Badge variant="outline" className="h-7 gap-1.5 px-3 text-sm">
        <CircleCheck className="text-emerald-500" /> Components ready
      </Badge>
    );

  return (
    <Button
      disabled={progress !== null || installed === undefined}
      title="LunaTranslator hook engine and Magpie. About 66 MB, verified after download."
      onClick={() => void install()}
    >
      <Download />
      {progress === null
        ? 'Install components (66 MB)'
        : `Installing… ${progress}%`}
    </Button>
  );
}
