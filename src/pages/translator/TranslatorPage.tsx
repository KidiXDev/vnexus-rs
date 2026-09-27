import { useQuery } from '@tanstack/react-query';
import { useEffect, useState } from 'react';
import { toast } from 'sonner';
import {
  BookA,
  CircleCheck,
  Download,
  Heart,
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
const SUBTITLE = 'Hook, translate, and overlay visual novel text';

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
        <ComponentsStatus
          installed={status.data?.installed}
          onInstalled={() => {
            queryClient.setQueryData<TranslatorStatus>(
              translatorStatusKey,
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
        <TranslatorCredits />
      </div>
    </Page>
  );
}

function CreditLink({ href, children }: { href: string; children: string }) {
  return (
    <button
      type="button"
      onClick={() => void api.openExternalUrl(href)}
      className="font-medium text-foreground/80 underline-offset-4 hover:text-primary hover:underline"
    >
      {children}
    </button>
  );
}

function TranslatorCredits() {
  return (
    <footer className="flex items-start gap-2 border-t border-border/30 pt-6 text-sm text-muted-foreground">
      <Heart className="mt-0.5 size-4 shrink-0 text-primary" />
      <p>
        Text hooking is powered by{' '}
        <CreditLink href="https://github.com/HIllya51/LunaTranslator">
          LunaTranslator
        </CreditLink>{' '}
        by HIllya51, and window upscaling by{' '}
        <CreditLink href="https://github.com/Blinue/Magpie">Magpie</CreditLink>{' '}
        by Blinue. Both are open source under the GNU GPL v3.0.
      </p>
    </footer>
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
        <CircleCheck className="text-emerald-500" /> Components Ready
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
        ? 'Install Components (66 MB)'
        : `Installing… ${progress}%`}
    </Button>
  );
}
