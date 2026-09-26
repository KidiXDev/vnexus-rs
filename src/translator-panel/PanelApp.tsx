import { useCallback, useEffect, useState } from 'react';
import { listen } from '@tauri-apps/api/event';
import { Copy, RefreshCw } from 'lucide-react';
import { api, onTranslatorThreads } from '@/lib/api';
import type {
  AttachCandidate,
  HookThread,
  TranslatorLine
} from '@/types/translator';

type Tab = 'threads' | 'process' | 'history';

export default function PanelApp() {
  const [tab, setTab] = useState<Tab>('threads');
  const [threads, setThreads] = useState<HookThread[]>([]);
  const [selected, setSelected] = useState<string[]>([]);
  const [hookCode, setHookCode] = useState('');
  const [candidates, setCandidates] = useState<AttachCandidate[]>([]);
  const [history, setHistory] = useState<TranslatorLine[]>([]);

  useEffect(() => {
    document.querySelector('#root')?.classList.add('window-flush');
    const unlisten = listen<string>('translator-panel-tab', ({ payload }) => {
      if (
        payload === 'threads' ||
        payload === 'process' ||
        payload === 'history'
      ) {
        setTab(payload);
      }
    });
    return () => void unlisten.then((fn) => fn());
  }, []);

  useEffect(() => {
    void api.translatorThreads().then((next) => {
      setThreads(next);
      setSelected(
        next.filter((thread) => thread.selected).map((thread) => thread.key)
      );
    });
    const unlisten = onTranslatorThreads((next) => setThreads(next));
    return () => void unlisten.then((fn) => fn());
  }, []);

  const loadCandidates = useCallback(() => {
    void api.listAttachCandidates().then(setCandidates);
  }, []);
  const loadHistory = useCallback(() => {
    void api.translatorHistory().then(setHistory);
  }, []);

  useEffect(() => {
    if (tab === 'process') loadCandidates();
    if (tab === 'history') loadHistory();
  }, [tab, loadCandidates, loadHistory]);

  const toggle = (key: string) =>
    setSelected((current) =>
      current.includes(key)
        ? current.filter((entry) => entry !== key)
        : [...current, key]
    );

  return (
    <div className="flex h-full flex-col bg-background text-foreground">
      <nav className="flex shrink-0 gap-1 border-b border-border/60 px-2 pt-2">
        {(['threads', 'process', 'history'] as Tab[]).map((entry) => (
          <button
            key={entry}
            type="button"
            onClick={() => setTab(entry)}
            className={`rounded-t-md px-3 py-1.5 text-sm capitalize ${
              tab === entry
                ? 'bg-muted font-medium text-foreground'
                : 'text-muted-foreground hover:text-foreground'
            }`}
          >
            {entry}
          </button>
        ))}
      </nav>

      <div className="min-h-0 flex-1 overflow-auto p-3">
        {tab === 'threads' && (
          <div className="space-y-3">
            <div className="flex gap-2">
              <input
                value={hookCode}
                onChange={(event) => setHookCode(event.target.value)}
                placeholder="Manual H-code, e.g. /HQN@0"
                className="flex-1 rounded-md border border-border bg-input/40 px-2 py-1 text-sm"
              />
              <button
                type="button"
                disabled={!hookCode.trim()}
                onClick={() => {
                  void api.insertHookCode(hookCode.trim());
                  setHookCode('');
                }}
                className="rounded-md bg-primary px-3 py-1 text-sm text-primary-foreground disabled:opacity-50"
              >
                Insert
              </button>
            </div>
            <div className="flex items-center justify-between">
              <span className="text-xs text-muted-foreground">
                {selected.length} selected
              </span>
              <button
                type="button"
                onClick={() => void api.selectHookThreads(selected)}
                className="rounded-md border border-border px-3 py-1 text-sm hover:bg-muted"
              >
                Use selected
              </button>
            </div>
            <ul className="space-y-1.5">
              {threads.map((thread) => {
                const order = selected.indexOf(thread.key);
                return (
                  <li key={thread.key}>
                    <button
                      type="button"
                      onClick={() => toggle(thread.key)}
                      className={`flex w-full items-start gap-2 rounded-md border p-2 text-left ${
                        order >= 0
                          ? 'border-primary/60 bg-primary/10'
                          : 'border-border/60 hover:bg-muted/50'
                      }`}
                    >
                      <span className="mt-0.5 flex size-5 shrink-0 items-center justify-center rounded-full border border-border text-[10px]">
                        {order >= 0 ? order + 1 : ''}
                      </span>
                      <span className="min-w-0 flex-1">
                        <span className="block truncate font-mono text-xs text-muted-foreground">
                          {thread.name} · {thread.hookCode}
                        </span>
                        <span className="block truncate text-sm">
                          {thread.text || '—'}
                        </span>
                      </span>
                    </button>
                  </li>
                );
              })}
              {threads.length === 0 && (
                <li className="text-sm text-muted-foreground">
                  No text threads yet. Advance the game text.
                </li>
              )}
            </ul>
          </div>
        )}

        {tab === 'process' && (
          <div className="space-y-3">
            <button
              type="button"
              onClick={loadCandidates}
              className="flex items-center gap-1.5 rounded-md border border-border px-3 py-1 text-sm hover:bg-muted"
            >
              <RefreshCw className="size-3.5" /> Refresh
            </button>
            <ul className="space-y-1.5">
              {candidates.map((candidate) => (
                <li
                  key={candidate.pid}
                  className="flex items-center gap-2 rounded-md border border-border/60 p-2"
                >
                  <span className="min-w-0 flex-1">
                    <span className="block truncate text-sm">
                      {candidate.title}
                    </span>
                    <span className="block truncate text-xs text-muted-foreground">
                      {candidate.processName} · pid {candidate.pid}
                      {candidate.inSession ? ' · in session' : ''}
                    </span>
                  </span>
                  <button
                    type="button"
                    onClick={() => void api.attachProcess(candidate.pid)}
                    className={`rounded-md px-3 py-1 text-sm ${
                      candidate.attached
                        ? 'bg-primary/20 text-primary'
                        : 'bg-primary text-primary-foreground'
                    }`}
                  >
                    {candidate.attached ? 'Attached' : 'Attach'}
                  </button>
                </li>
              ))}
            </ul>
          </div>
        )}

        {tab === 'history' && (
          <ul className="space-y-2">
            {history.map((entry) => (
              <li
                key={entry.id}
                className="rounded-md border border-border/60 p-2"
              >
                <div className="flex items-start justify-between gap-2">
                  <p className="m-0 text-sm text-muted-foreground">
                    {entry.original}
                  </p>
                  <button
                    type="button"
                    aria-label="Copy original"
                    onClick={() =>
                      void navigator.clipboard?.writeText(entry.original)
                    }
                    className="text-muted-foreground hover:text-foreground"
                  >
                    <Copy className="size-3.5" />
                  </button>
                </div>
                {entry.results.map((result) => (
                  <p key={result.providerId} className="m-0 mt-1 text-sm">
                    {result.text}
                  </p>
                ))}
              </li>
            ))}
            {history.length === 0 && (
              <li className="text-sm text-muted-foreground">No history yet.</li>
            )}
          </ul>
        )}
      </div>
    </div>
  );
}
