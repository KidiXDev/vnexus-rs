import { useQuery } from '@tanstack/react-query';
import { Check, Database, FolderSearch, Search, Star } from 'lucide-react';
import { useState, type ReactNode } from 'react';
import { RemoteImage } from '@/components/RemoteImage';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Skeleton } from '@/components/ui/skeleton';
import { Spinner } from '@/components/ui/spinner';
import { api, errorMessage } from '@/lib/api';
import { remoteImage } from '@/lib/covers';
import { cn } from '@/lib/utils';
import type { VndbSearchItem } from '@/types/models';

const resultGrid =
  'grid grid-cols-[repeat(auto-fill,minmax(9.5rem,1fr))] gap-x-3 gap-y-5';

function ResultCard({
  item,
  selected,
  pending,
  disabled,
  onSelect
}: {
  item: VndbSearchItem;
  selected: boolean;
  pending: boolean;
  disabled: boolean;
  onSelect: () => void;
}) {
  const year = item.released?.slice(0, 4);
  return (
    <button
      type="button"
      onClick={onSelect}
      disabled={disabled}
      aria-pressed={selected}
      className="group flex min-w-0 flex-col gap-2.5 rounded-xl p-1.5 text-left transition-colors hover:bg-muted/60 focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:outline-none disabled:pointer-events-none"
    >
      <span
        className={cn(
          'relative block aspect-2/3 overflow-hidden rounded-lg bg-muted ring-1 ring-border/60 transition-shadow',
          selected && 'ring-2 ring-primary'
        )}
      >
        {item.image ? (
          <RemoteImage
            src={remoteImage(item.image)}
            alt={item.title}
            className="h-full w-full"
            imageClassName="h-full w-full object-cover transition-transform duration-300 ease-out group-hover:scale-[1.03]"
            loading="lazy"
          />
        ) : (
          <span className="grid h-full place-items-center text-muted-foreground">
            <Database className="size-6" />
          </span>
        )}
        {item.rating !== null && (
          <span className="absolute top-2 left-2 flex items-center gap-1 rounded-md bg-black/70 px-1.5 py-0.5 text-xs font-medium text-white tabular-nums">
            <Star className="size-3 fill-amber-400 text-amber-400" />
            {item.rating.toFixed(2)}
          </span>
        )}
        {selected && !pending && (
          <span className="absolute top-2 right-2 grid size-6 place-items-center rounded-full bg-primary text-primary-foreground shadow-md">
            <Check className="size-3.5" strokeWidth={3} />
          </span>
        )}
        {pending && (
          <span className="absolute inset-0 grid place-items-center bg-black/55">
            <Spinner className="size-6 text-white" />
          </span>
        )}
      </span>
      <span className="min-w-0 px-0.5">
        <span className="line-clamp-2 text-sm leading-snug font-medium">
          {item.title}
        </span>
        <span className="mt-0.5 block truncate text-xs text-muted-foreground">
          {[item.developers.join(', ') || 'Unknown developer', year]
            .filter(Boolean)
            .join(' · ')}
        </span>
      </span>
    </button>
  );
}

function Message({ children }: { children: ReactNode }) {
  return (
    <div className="flex flex-col items-center gap-3 px-6 py-14 text-center text-sm text-muted-foreground">
      {children}
    </div>
  );
}

export function VndbSearch({
  query,
  selectedId = null,
  pendingId = null,
  empty,
  onSearch,
  onPickExecutable,
  onSelect,
  resultsClassName
}: {
  query: string;
  selectedId?: string | null;
  pendingId?: string | null;
  empty?: ReactNode;
  onSearch: (query: string) => void;
  onPickExecutable?: () => void;
  onSelect: (item: VndbSearchItem) => void;
  resultsClassName?: string;
}) {
  const [draft, setDraft] = useState(query);
  const results = useQuery({
    queryKey: ['vndb', 'search', query],
    queryFn: () => api.searchVndb(query),
    enabled: query.length >= 2,
    staleTime: 5 * 60_000
  });
  const submit = () => {
    const clean = draft.trim();
    if (clean.length >= 2) onSearch(clean);
  };

  return (
    <div className="flex min-h-0 flex-col gap-5">
      <form
        className="flex flex-wrap gap-2"
        onSubmit={(event) => {
          event.preventDefault();
          event.stopPropagation();
          submit();
        }}
      >
        <div className="relative min-w-60 flex-1">
          <Search className="pointer-events-none absolute top-1/2 left-3 size-4 -translate-y-1/2 text-muted-foreground" />
          <Input
            value={draft}
            onChange={(event) => setDraft(event.target.value)}
            placeholder="Search by title, in English or Japanese…"
            aria-label="Search VNDB"
            className="h-10 pl-9"
          />
        </div>
        <Button
          type="submit"
          className="h-10 px-5"
          disabled={results.isFetching || draft.trim().length < 2}
        >
          {results.isFetching ? <Spinner /> : <Search />}
          Search
        </Button>
        {onPickExecutable && (
          <Button
            type="button"
            variant="outline"
            className="h-10"
            onClick={onPickExecutable}
          >
            <FolderSearch />
            Search from .exe
          </Button>
        )}
      </form>

      <div className={resultsClassName}>
        {results.isFetching && (
          <div className={resultGrid} aria-busy>
            {Array.from({ length: 8 }, (_, index) => (
              <div key={index} className="flex flex-col gap-2.5 p-1.5">
                <Skeleton className="aspect-2/3 rounded-lg" />
                <Skeleton className="h-4 w-4/5" />
                <Skeleton className="h-3 w-1/2" />
              </div>
            ))}
          </div>
        )}
        {!results.isFetching && results.isError && (
          <Message>
            <span className="text-destructive">
              {errorMessage(results.error)}
            </span>
            <Button variant="outline" onClick={() => void results.refetch()}>
              Try again
            </Button>
          </Message>
        )}
        {!results.isFetching && !results.isError && !query && empty}
        {!results.isFetching && results.data?.length === 0 && (
          <Message>
            <strong className="text-base font-medium text-foreground">
              No matches for “{query}”
            </strong>
            Try the romanized or Japanese title, or fewer words.
          </Message>
        )}
        {!results.isFetching && results.data && results.data.length > 0 && (
          <div className="flex flex-col gap-3">
            <p className="text-sm text-muted-foreground">
              {results.data.length} result{results.data.length === 1 ? '' : 's'}{' '}
              for “{query}”
            </p>
            <div className={resultGrid}>
              {results.data.map((item) => (
                <ResultCard
                  key={item.vndbId}
                  item={item}
                  selected={item.vndbId === selectedId}
                  pending={item.vndbId === pendingId}
                  disabled={pendingId !== null}
                  onSelect={() => onSelect(item)}
                />
              ))}
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
