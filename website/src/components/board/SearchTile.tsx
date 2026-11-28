import { Search } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';

import { SAMPLE_SHELF, type ShelfGame } from '../../data/site-data';
import { Tile } from './Tile';

const SUGGESTIONS = ['yuzu', 'romance', '2018'] as const;

function matches(game: ShelfGame, query: string) {
  const haystack = [game.title, game.developer, String(game.year), ...game.tags].join(' ').toLowerCase();
  return haystack.includes(query);
}

function Highlighted({ text, query }: { text: string; query: string }) {
  const start = query ? text.toLowerCase().indexOf(query) : -1;
  if (start < 0) return <>{text}</>;
  const end = start + query.length;
  return (
    <>
      {text.slice(0, start)}
      <mark className="rounded-sm bg-accent text-accent-foreground">{text.slice(start, end)}</mark>
      {text.slice(end)}
    </>
  );
}

export function SearchTile() {
  const [query, setQuery] = useState('');
  const inputRef = useRef<HTMLInputElement>(null);
  const normalized = query.trim().toLowerCase();
  const results = SAMPLE_SHELF.filter((game) => matches(game, normalized));

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      const target = event.target as HTMLElement;
      if (event.key !== '/' || target.closest('input, textarea')) return;
      const input = inputRef.current;
      if (!input || input.getBoundingClientRect().bottom < 0 || input.getBoundingClientRect().top > window.innerHeight) return;
      event.preventDefault();
      input.focus();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, []);

  return (
    <Tile
      row={0}
      className="lg:col-span-5"
      title="Find any title as you type"
      description="Searches titles, developers, tags, and years at once."
      note="Sample shelf with example playtimes."
    >
      <label className="flex items-center gap-2.5 rounded-lg border border-border-strong bg-background px-3 py-2.5 focus-within:border-primary">
        <Search className="size-4 shrink-0 text-muted-foreground" aria-hidden="true" />
        <span className="sr-only">Search the sample library</span>
        <input
          ref={inputRef}
          type="search"
          value={query}
          onChange={(event) => setQuery(event.target.value)}
          onKeyDown={(event) => event.key === 'Escape' && setQuery('')}
          placeholder="Search by title, developer, or tags…"
          className="min-w-0 flex-1 bg-transparent text-sm text-foreground outline-none"
        />
        <kbd className="hidden rounded border border-border-strong px-1.5 text-xs text-muted-foreground sm:inline">/</kbd>
      </label>

      <div className="mt-3 flex items-center justify-between gap-2 text-xs text-muted-foreground">
        <span className="flex flex-wrap items-center gap-1.5">
          Try
          {SUGGESTIONS.map((word) => (
            <button
              key={word}
              type="button"
              onClick={() => setQuery(word)}
              className="rounded-md bg-panel-raised px-2 py-0.5 font-medium text-foreground hover:bg-accent hover:text-accent-foreground"
            >
              {word}
            </button>
          ))}
        </span>
        <span className="tabular shrink-0" aria-live="polite">
          {results.length} of {SAMPLE_SHELF.length} games
        </span>
      </div>

      <ul className="mt-3 divide-y divide-border">
        {results.map((game) => (
          <li key={game.title} className="flex items-baseline justify-between gap-3 py-2">
            <div className="min-w-0">
              <p className="truncate text-sm font-medium text-foreground">
                <Highlighted text={game.title} query={normalized} />
              </p>
              <p className="truncate text-xs text-muted-foreground">
                <Highlighted text={game.developer} query={normalized} /> · {game.year} · {game.tags.join(', ')}
              </p>
            </div>
            <span className="tabular shrink-0 text-xs text-muted-foreground">{game.hours}h</span>
          </li>
        ))}
      </ul>
      {results.length === 0 ? (
        <p className="py-6 text-center text-sm text-muted-foreground">
          Nothing matches “{query.trim()}”. Try a developer like Yuzusoft.
        </p>
      ) : null}
    </Tile>
  );
}
