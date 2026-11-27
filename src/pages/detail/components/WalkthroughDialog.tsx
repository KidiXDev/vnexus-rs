import { skipToken, useQuery } from '@tanstack/react-query';
import { ArrowLeft, ExternalLink, Languages } from 'lucide-react';
import { useMemo, useState } from 'react';
import { toast } from 'sonner';

import { ErrorState } from '@/components/Page';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import {
  Combobox,
  ComboboxContent,
  ComboboxEmpty,
  ComboboxInput,
  ComboboxItem,
  ComboboxList,
  ComboboxTrigger,
  ComboboxValue
} from '@/components/ui/combobox';
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle
} from '@/components/ui/dialog';
import { Field, FieldLabel } from '@/components/ui/field';
import { Separator } from '@/components/ui/separator';
import { Skeleton } from '@/components/ui/skeleton';
import { api, errorMessage } from '@/lib/api';
import { queryKeys } from '@/lib/query';
import { cn } from '@/lib/utils';
import {
  isSeiyaWalkthrough,
  translateWalkthroughPage
} from '@/lib/walkthrough';
import type {
  WalkthroughCell,
  WalkthroughLine,
  WalkthroughPage,
  WalkthroughSpan,
  WalkthroughTone
} from '@/types/models';
import { TRANSLATOR_LANGUAGES } from '@/types/translator';

const translationOptions = [
  { value: '', label: 'Original (Japanese)' },
  ...TRANSLATOR_LANGUAGES.filter(({ code }) => code !== 'ja').map(
    ({ code, name }) => ({ value: code, label: name })
  )
];

const toneClasses: Record<WalkthroughTone, string> = {
  red: 'text-red-400',
  orange: 'text-orange-400',
  yellow: 'text-yellow-300',
  green: 'text-emerald-400',
  cyan: 'text-cyan-300',
  blue: 'text-sky-400',
  purple: 'text-violet-300',
  pink: 'text-pink-400',
  muted: 'text-muted-foreground'
};

function storageKey(url: string) {
  return `vnexus:walkthrough-checks:${url}`;
}

function readChecks(url: string): Set<number> {
  try {
    const parsed: unknown = JSON.parse(
      localStorage.getItem(storageKey(url)) ?? '[]'
    );
    return new Set(
      Array.isArray(parsed)
        ? parsed.filter((value): value is number => typeof value === 'number')
        : []
    );
  } catch {
    return new Set();
  }
}

function useChecklist(url: string) {
  const [checked, setChecked] = useState(() => readChecks(url));
  const toggle = (index: number, value: boolean) => {
    const next = new Set(checked);
    if (value) next.add(index);
    else next.delete(index);
    setChecked(next);
    try {
      localStorage.setItem(storageKey(url), JSON.stringify([...next]));
    } catch {}
  };
  return { checked, toggle };
}

function choiceIndexes(page: WalkthroughPage) {
  const choices = page.tables
    .flatMap((table) => table.rows.flat())
    .flatMap((cell) => cell.lines)
    .filter((line) => line.kind === 'text' && line.choice);
  return new Map<WalkthroughLine, number>(
    choices.map((line, index) => [line, index])
  );
}

function Spans({
  spans,
  onLink
}: {
  spans: WalkthroughSpan[];
  onLink: (href: string) => void;
}) {
  return spans.map((span, index) => {
    const className = cn(
      span.bold && 'font-semibold',
      span.tone && toneClasses[span.tone]
    );
    const { href } = span;
    return href ? (
      <button
        key={index}
        type="button"
        className={cn(
          className,
          'cursor-pointer text-primary underline-offset-4 hover:underline'
        )}
        onClick={() => onLink(href)}
      >
        {span.text}
      </button>
    ) : (
      <span key={index} className={className}>
        {span.text}
      </span>
    );
  });
}

function Cell({
  cell,
  indexes,
  checked,
  onCheck,
  onLink
}: {
  cell: WalkthroughCell;
  indexes: Map<WalkthroughLine, number>;
  checked: Set<number>;
  onCheck: (index: number, value: boolean) => void;
  onLink: (href: string) => void;
}) {
  const Tag = cell.header ? 'th' : 'td';
  return (
    <Tag
      colSpan={cell.colSpan}
      rowSpan={cell.rowSpan}
      className={cn(
        'border border-border/40 px-3 py-2 align-top font-normal',
        cell.header && 'bg-primary/10 font-semibold text-foreground',
        cell.centered ? 'text-center' : 'text-left'
      )}
    >
      <div className="flex flex-col gap-1 leading-relaxed">
        {cell.lines.map((line, index) => {
          if (line.kind === 'gap')
            return <div key={index} className="h-2" aria-hidden="true" />;
          if (line.kind === 'rule')
            return <Separator key={index} className="my-2" />;
          if (!line.choice)
            return (
              <p key={index}>
                <Spans spans={line.spans} onLink={onLink} />
              </p>
            );
          const choice = indexes.get(line) ?? -1;
          const done = checked.has(choice);
          return (
            <Field key={index} orientation="horizontal">
              <Checkbox
                id={`walkthrough-choice-${choice}`}
                checked={done}
                onCheckedChange={(value) => onCheck(choice, value)}
              />
              <FieldLabel
                htmlFor={`walkthrough-choice-${choice}`}
                className={cn(
                  'leading-relaxed font-normal',
                  done &&
                    'text-muted-foreground line-through decoration-muted-foreground/60'
                )}
              >
                <span className="cursor-text select-text">
                  <Spans spans={line.spans} onLink={onLink} />
                </span>
              </FieldLabel>
            </Field>
          );
        })}
      </div>
    </Tag>
  );
}

function WalkthroughContent({
  page,
  onLink
}: {
  page: WalkthroughPage;
  onLink: (href: string) => void;
}) {
  const { checked, toggle } = useChecklist(page.url);
  const indexes = useMemo(() => choiceIndexes(page), [page]);
  if (page.tables.length === 0)
    return (
      <p className="py-12 text-center text-sm text-muted-foreground">
        This page has no walkthrough content to show.
      </p>
    );
  return (
    <div className="flex flex-col gap-6">
      {page.tables.map((table, tableIndex) => (
        <div
          key={tableIndex}
          className="overflow-x-auto rounded-lg border border-border/40"
        >
          <table className="w-full border-collapse border-hidden text-sm">
            <tbody>
              {table.rows.map((row, rowIndex) => (
                <tr key={rowIndex}>
                  {row.map((cell, cellIndex) => (
                    <Cell
                      key={cellIndex}
                      cell={cell}
                      indexes={indexes}
                      checked={checked}
                      onCheck={toggle}
                      onLink={onLink}
                    />
                  ))}
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      ))}
    </div>
  );
}

function WalkthroughLoading() {
  return (
    <div className="flex flex-col gap-6" aria-label="Loading walkthrough">
      <Skeleton className="h-28 w-full" />
      <Skeleton className="h-10 w-full" />
      <Skeleton className="h-96 w-full" />
    </div>
  );
}

function openExternal(url: string) {
  void api
    .openExternalUrl(url)
    .catch((error) => toast.error(errorMessage(error)));
}

export function WalkthroughDialog({
  url,
  open,
  onOpenChange
}: {
  url: string;
  open: boolean;
  onOpenChange: (open: boolean) => void;
}) {
  const [history, setHistory] = useState([url]);
  const [language, setLanguage] = useState(translationOptions[0]);
  const target = language.value;
  const current = history.at(-1) ?? url;
  const page = useQuery({
    queryKey: queryKeys.walkthroughPage(current),
    queryFn: () => api.getWalkthroughPage(current),
    enabled: open,
    staleTime: 60 * 60_000,
    retry: 1
  });
  const original = page.data;
  const translation = useQuery({
    queryKey: queryKeys.walkthroughTranslation(
      current,
      target,
      page.dataUpdatedAt
    ),
    queryFn:
      original && target
        ? () => translateWalkthroughPage(original, target)
        : skipToken,
    enabled: open,
    staleTime: Infinity,
    retry: false
  });
  const displayed = translation.data ?? original;
  const followLink = (href: string) => {
    if (isSeiyaWalkthrough(href)) setHistory((items) => [...items, href]);
    else openExternal(href);
  };

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="glassmorphism flex h-[85vh] flex-col gap-0 border-border/30 bg-popover/95 p-0 sm:max-w-6xl">
        <DialogHeader className="flex-row items-center gap-3 border-b border-border/40 p-6 pr-14">
          {history.length > 1 && (
            <Button
              variant="ghost"
              size="icon-sm"
              aria-label="Back"
              onClick={() => setHistory((items) => items.slice(0, -1))}
            >
              <ArrowLeft />
            </Button>
          )}
          <div className="flex min-w-0 flex-1 flex-col gap-1">
            <DialogTitle className="truncate">
              {displayed?.title ?? 'Walkthrough'}
            </DialogTitle>
            <DialogDescription>Walkthrough from Seiya Saiga</DialogDescription>
          </div>
          <Combobox
            items={translationOptions}
            value={language}
            itemToStringLabel={(option) => option.label}
            onValueChange={(option) =>
              setLanguage(option ?? translationOptions[0])
            }
            disabled={!original}
          >
            <ComboboxTrigger
              render={<Button size="sm" variant="outline" />}
              aria-label="Translate walkthrough"
            >
              <Languages />
              <ComboboxValue />
            </ComboboxTrigger>
            <ComboboxContent>
              <ComboboxInput
                aria-label="Search languages"
                placeholder="Search languages…"
                showTrigger={false}
              />
              <ComboboxEmpty>No matching languages.</ComboboxEmpty>
              <ComboboxList>
                {(option: (typeof translationOptions)[number]) => (
                  <ComboboxItem key={option.value} value={option}>
                    {option.label}
                  </ComboboxItem>
                )}
              </ComboboxList>
            </ComboboxContent>
          </Combobox>
          <Button
            variant="outline"
            size="sm"
            onClick={() => openExternal(current)}
          >
            <ExternalLink /> Open in Browser
          </Button>
        </DialogHeader>
        <div key={current} className="min-h-0 flex-1 overflow-y-auto p-6">
          {translation.isFetching ? (
            <output className="mb-4 block text-sm text-muted-foreground">
              Translating with Google…
            </output>
          ) : translation.isError ? (
            <div className="mb-4 flex items-center gap-3">
              <output className="text-sm text-destructive">
                {errorMessage(translation.error)}
              </output>
              <Button
                size="sm"
                variant="outline"
                onClick={() => void translation.refetch()}
              >
                Retry translation
              </Button>
            </div>
          ) : null}
          {page.isPending ? (
            <WalkthroughLoading />
          ) : page.isError ? (
            <ErrorState
              message={errorMessage(page.error)}
              retry={() => void page.refetch()}
            />
          ) : displayed ? (
            <WalkthroughContent page={displayed} onLink={followLink} />
          ) : null}
        </div>
      </DialogContent>
    </Dialog>
  );
}
