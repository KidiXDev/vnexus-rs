import { QueryClientProvider, useQuery } from '@tanstack/react-query';
import {
  ClipboardList,
  Code,
  Copy,
  Crosshair,
  Languages,
  Plus,
  RefreshCw,
  SquareCheck,
  SquareMinus
} from 'lucide-react';
import { useEffect, useState, type ReactNode } from 'react';
import { toast } from 'sonner';

import { ActionContextMenu } from '@/components/ActionContextMenu';
import { LoadingState } from '@/components/Page';
import { ToolWindow } from '@/components/ToolWindow';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import {
  InputGroup,
  InputGroupAddon,
  InputGroupButton,
  InputGroupInput
} from '@/components/ui/input-group';
import {
  api,
  disposeListeners,
  errorMessage,
  onTranslatorLine,
  onTranslatorResult,
  onTranslatorThreads
} from '@/lib/api';
import { queryClient } from '@/lib/query';
import { cn } from '@/lib/utils';
import { EmptyList } from '@/pages/translator/components/fields';
import {
  useTranslatorConfig,
  useTranslatorSync
} from '@/pages/translator/use-translator-settings';
import type {
  AttachCandidate,
  HookThread,
  TranslatorLine
} from '@/types/translator';

const HISTORY_KEY = ['translator-history'];
const CANDIDATES_KEY = ['translator-candidates'];

function translatedResults(line: TranslatorLine) {
  return line.results.filter((result) => result.text);
}

function copy(text: string) {
  void navigator.clipboard
    ?.writeText(text)
    .then(() => toast.success('Copied'))
    .catch((error) => toast.error(errorMessage(error)));
}

function reconcileOrder(order: string[], threads: HookThread[]): string[] {
  const selected = threads.filter((t) => t.selected).map((t) => t.key);
  const kept = order.filter((key) => selected.includes(key));
  return [...kept, ...selected.filter((key) => !kept.includes(key))];
}

function ThreadsTab() {
  const [threads, setThreads] = useState<HookThread[]>([]);
  const [order, setOrder] = useState<string[]>([]);
  const [hookCode, setHookCode] = useState('');

  useEffect(() => {
    const apply = (next: HookThread[]) => {
      setThreads(next);
      setOrder((current) => reconcileOrder(current, next));
    };
    void api.translatorThreads().then(apply);
    return disposeListeners(onTranslatorThreads(apply));
  }, []);

  const toggle = (key: string) => {
    const next = order.includes(key)
      ? order.filter((entry) => entry !== key)
      : [...order, key];
    setOrder(next);
    void api
      .selectHookThreads(next)
      .catch((error) => toast.error(errorMessage(error)));
  };

  const insert = () => {
    const code = hookCode.trim();
    if (!code) return;
    void api
      .insertHookCode(code)
      .then(() => setHookCode(''))
      .catch((error) => toast.error(errorMessage(error)));
  };

  return (
    <div className="flex flex-col gap-4">
      <InputGroup>
        <InputGroupInput
          value={hookCode}
          aria-label="Hook code"
          placeholder="Manual hook code, e.g. /HQN@0"
          className="font-mono"
          onChange={(event) => setHookCode(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === 'Enter') insert();
          }}
        />
        <InputGroupAddon align="inline-end">
          <InputGroupButton disabled={!hookCode.trim()} onClick={insert}>
            <Plus /> Insert
          </InputGroupButton>
        </InputGroupAddon>
      </InputGroup>
      <p className="text-sm text-muted-foreground">
        Click the threads that carry the game text. Selections apply right away
        and are remembered for this game. {order.length} selected.
      </p>
      {threads.length === 0 ? (
        <EmptyList>No text threads yet. Advance the game text.</EmptyList>
      ) : (
        <ul className="flex flex-col gap-2">
          {threads.map((thread) => {
            const position = order.indexOf(thread.key);
            return (
              <li key={thread.key}>
                <ActionContextMenu
                  actions={[
                    {
                      label:
                        position >= 0 ? 'Deselect Thread' : 'Select Thread',
                      icon: position >= 0 ? SquareMinus : SquareCheck,
                      onSelect: () => toggle(thread.key)
                    },
                    {
                      label: 'Copy Text',
                      icon: Copy,
                      disabled: !thread.text,
                      onSelect: () => copy(thread.text),
                      separated: true
                    },
                    {
                      label: 'Copy Hook Code',
                      icon: Code,
                      onSelect: () => copy(thread.hookCode)
                    }
                  ]}
                >
                  <button
                    type="button"
                    aria-pressed={position >= 0}
                    onClick={() => toggle(thread.key)}
                    className={cn(
                      'flex w-full items-start gap-3 rounded-lg border p-3 text-left transition-colors',
                      position >= 0
                        ? 'border-primary/50 bg-primary/10'
                        : 'border-border/40 bg-background/30 hover:bg-muted/50'
                    )}
                  >
                    <span
                      className={cn(
                        'mt-0.5 flex size-5 shrink-0 items-center justify-center rounded-full border text-[10px] tabular-nums',
                        position >= 0
                          ? 'border-primary bg-primary text-primary-foreground'
                          : 'border-border'
                      )}
                    >
                      {position >= 0 ? position + 1 : ''}
                    </span>
                    <span className="flex min-w-0 flex-1 flex-col gap-1">
                      <span className="truncate font-mono text-xs text-muted-foreground">
                        {thread.name} · {thread.hookCode}
                      </span>
                      <span className="line-clamp-2 text-sm">
                        {thread.text || '—'}
                      </span>
                    </span>
                  </button>
                </ActionContextMenu>
              </li>
            );
          })}
        </ul>
      )}
    </div>
  );
}

function markAttached(pid: number) {
  queryClient.setQueryData<AttachCandidate[]>(CANDIDATES_KEY, (current) =>
    current?.map((candidate) => ({
      ...candidate,
      attached: candidate.pid === pid
    }))
  );
}

function ProcessTab() {
  const [picking, setPicking] = useState(false);
  const candidates = useQuery({
    queryKey: CANDIDATES_KEY,
    queryFn: api.listAttachCandidates,
    select: (list) =>
      list.toSorted((a, b) => Number(b.inSession) - Number(a.inSession))
  });

  const attach = (pid: number) => {
    markAttached(pid);
    void api
      .attachProcess(pid)
      .catch((error) => toast.error(errorMessage(error)))
      .finally(() => void candidates.refetch());
  };

  const pick = async () => {
    setPicking(true);
    try {
      const pid = await api.pickWindowProcess();
      if (pid !== null) markAttached(pid);
      await candidates.refetch();
    } catch (error) {
      toast.error(errorMessage(error));
    } finally {
      setPicking(false);
    }
  };

  return (
    <div className="flex flex-col gap-3">
      <div className="flex gap-2">
        <Button
          className="flex-1"
          variant={picking ? 'secondary' : 'default'}
          disabled={picking}
          onClick={() => void pick()}
        >
          <Crosshair />
          {picking ? 'Click the Game Window… (Esc to Cancel)' : 'Pick Window'}
        </Button>
        {picking ? (
          <Button variant="outline" onClick={() => void api.cancelWindowPick()}>
            Cancel
          </Button>
        ) : (
          <Button
            variant="outline"
            size="icon"
            aria-label="Refresh"
            disabled={candidates.isFetching}
            onClick={() => void candidates.refetch()}
          >
            <RefreshCw />
          </Button>
        )}
      </div>
      {candidates.isPending ? (
        <LoadingState />
      ) : (candidates.data ?? []).length === 0 ? (
        <EmptyList>No windows found.</EmptyList>
      ) : (
        <ul
          aria-label="Windows"
          className="flex flex-col divide-y divide-border/40 overflow-hidden rounded-lg border border-border/40 bg-background/30"
        >
          {candidates.data?.map((candidate) => (
            <li key={candidate.pid}>
              <button
                type="button"
                aria-pressed={candidate.attached}
                onClick={() => attach(candidate.pid)}
                className={cn(
                  'flex w-full items-center gap-3 px-3 py-2 text-left transition-colors',
                  candidate.attached ? 'bg-primary/10' : 'hover:bg-muted/50'
                )}
              >
                <span
                  aria-hidden="true"
                  className={cn(
                    'flex size-4 shrink-0 items-center justify-center rounded-full border',
                    candidate.attached ? 'border-primary' : 'border-border'
                  )}
                >
                  {candidate.attached && (
                    <span className="size-2 rounded-full bg-primary" />
                  )}
                </span>
                <span className="flex min-w-0 flex-1 flex-col">
                  <span className="truncate text-sm">{candidate.title}</span>
                  <span className="truncate text-xs text-muted-foreground">
                    {candidate.processName} · {candidate.pid}
                  </span>
                </span>
                {candidate.inSession && <Badge variant="secondary">Game</Badge>}
              </button>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}

function HistoryTab() {
  const history = useQuery({
    queryKey: HISTORY_KEY,
    queryFn: api.translatorHistory
  });
  const { config } = useTranslatorConfig();
  const provider = (id: string) =>
    config?.providers.find((entry) => entry.id === id);

  useEffect(() => {
    const refresh = () =>
      void queryClient.invalidateQueries({ queryKey: HISTORY_KEY });
    return disposeListeners(
      onTranslatorLine(refresh),
      onTranslatorResult((result) => {
        if (result.done) refresh();
      })
    );
  }, []);

  if (history.isPending) return <LoadingState />;
  const entries = history.data ?? [];
  if (entries.length === 0)
    return <EmptyList>No translated lines yet.</EmptyList>;

  return (
    <ul className="flex flex-col gap-2">
      {entries.map((entry) => (
        <li key={entry.id}>
          <ActionContextMenu
            className="flex flex-col gap-2 rounded-lg border border-border/40 bg-background/30 p-3"
            actions={[
              {
                label: 'Copy Original',
                icon: Copy,
                onSelect: () => copy(entry.original)
              },
              ...translatedResults(entry).map((result) => ({
                label: `Copy ${provider(result.providerId)?.name ?? 'Translation'}`,
                icon: Languages,
                onSelect: () => copy(result.text)
              })),
              {
                label: 'Copy All',
                icon: ClipboardList,
                separated: true,
                onSelect: () =>
                  copy(
                    [
                      entry.original,
                      ...translatedResults(entry).map((result) => result.text)
                    ].join('\n')
                  )
              }
            ]}
          >
            <div className="flex items-start gap-2">
              <p className="m-0 flex-1 text-sm text-muted-foreground select-text">
                {entry.original}
              </p>
              <Button
                variant="ghost"
                size="icon-xs"
                aria-label="Copy original"
                onClick={() => copy(entry.original)}
              >
                <Copy />
              </Button>
            </div>
            {translatedResults(entry).map((result) => (
              <div key={result.providerId} className="flex items-start gap-2">
                <span
                  aria-hidden="true"
                  className="mt-1.5 size-2 shrink-0 rounded-full"
                  style={{
                    backgroundColor: provider(result.providerId)?.color
                  }}
                />
                <p className="m-0 flex-1 text-sm select-text">{result.text}</p>
                <Button
                  variant="ghost"
                  size="icon-xs"
                  aria-label={`Copy ${provider(result.providerId)?.name ?? ''} translation`}
                  onClick={() => copy(result.text)}
                >
                  <Copy />
                </Button>
              </div>
            ))}
          </ActionContextMenu>
        </li>
      ))}
    </ul>
  );
}

function PanelWindow({
  title,
  children
}: {
  title: string;
  children: ReactNode;
}) {
  useTranslatorSync();
  return (
    <QueryClientProvider client={queryClient}>
      <ToolWindow title={title}>
        <div className="px-6 py-5">{children}</div>
      </ToolWindow>
    </QueryClientProvider>
  );
}

export function ThreadsWindow() {
  return (
    <PanelWindow title="Text Threads">
      <ThreadsTab />
    </PanelWindow>
  );
}

export function ProcessWindow() {
  return (
    <PanelWindow title="Game Process">
      <ProcessTab />
    </PanelWindow>
  );
}

export function HistoryWindow() {
  return (
    <PanelWindow title="Translation History">
      <HistoryTab />
    </PanelWindow>
  );
}
