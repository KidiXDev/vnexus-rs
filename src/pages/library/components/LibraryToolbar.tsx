import { motion, useReducedMotion } from 'framer-motion';
import {
  ArrowUpDown,
  Filter,
  Grid3X3,
  List,
  RotateCcw,
  Search,
  SortAsc,
  X
} from 'lucide-react';
import { useEffect, useRef } from 'react';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger
} from '@/components/ui/dropdown-menu';
import { Input } from '@/components/ui/input';
import { Slider } from '@/components/ui/slider';
import type {
  GameSort,
  LibraryFilter,
  LibraryViewConfig,
  SortDirection
} from '@/types/models';

const filters: { value: LibraryFilter; label: string }[] = [
  { value: 'all', label: 'All Games' },
  { value: 'recent', label: 'Recently Played' },
  { value: 'favorite', label: 'Favorite Games' },
  { value: 'highPlaytime', label: 'High Playtime (1000+ mins)' }
];
const sorts: { value: GameSort; label: string }[] = [
  { value: 'lastPlayed', label: 'Last Played' },
  { value: 'title', label: 'Title' },
  { value: 'playtime', label: 'Playtime' },
  { value: 'dateAdded', label: 'Date Added' },
  { value: 'releaseDate', label: 'Release Date' }
];

function directionLabel(sort: GameSort, direction: SortDirection) {
  if (sort === 'title') return direction === 'asc' ? 'A-Z' : 'Z-A';
  if (sort === 'playtime')
    return direction === 'asc' ? 'Low to High' : 'High to Low';
  return direction === 'asc' ? 'Oldest' : 'Newest';
}

export function LibraryToolbar({
  view,
  search,
  count,
  total,
  onSearch,
  onView
}: {
  view: LibraryViewConfig;
  search: string;
  count: number | null;
  total: number | null;
  onSearch: (value: string) => void;
  onView: (value: Partial<LibraryViewConfig>) => void;
}) {
  const searchRef = useRef<HTMLInputElement>(null);
  const reducedMotion = useReducedMotion();
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      const target = event.target as HTMLElement;
      if (event.key === '/' && !target.matches('input, textarea, select')) {
        event.preventDefault();
        searchRef.current?.focus();
      }
      if (
        event.key === 'Escape' &&
        document.activeElement === searchRef.current
      ) {
        onSearch('');
        searchRef.current?.blur();
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [onSearch]);

  const hasActiveFilters = Boolean(search) || view.filter !== 'all';
  const reset = () => {
    onSearch('');
    onView({
      filter: 'all',
      sort: 'lastPlayed',
      direction: 'desc',
      gridSize: 150
    });
  };

  return (
    <>
      <motion.div
        initial={reducedMotion ? false : { opacity: 0, y: -20 }}
        animate={{ opacity: 1, y: 0 }}
        className="glassmorphism shrink-0 rounded-xl border-border/20 p-4"
      >
        <div className="space-y-4">
          <div className="flex items-center gap-4">
            <div className="relative max-w-md flex-1">
              <Search className="absolute top-1/2 left-3 size-4 -translate-y-1/2 text-muted-foreground" />
              <Input
                ref={searchRef}
                value={search}
                onChange={(event) => onSearch(event.target.value)}
                placeholder="Search by title, developer, or tags..."
                aria-label="Search library"
                className="border-border/30 bg-input/80 pr-10 pl-10 backdrop-blur-sm transition-colors focus:border-primary/50"
              />
              {search && (
                <Button
                  variant="ghost"
                  size="icon-xs"
                  className="absolute top-1/2 right-2 -translate-y-1/2 hover:bg-muted/50"
                  onClick={() => onSearch('')}
                  aria-label="Clear search"
                >
                  <X />
                </Button>
              )}
            </div>
            <div
              className="flex items-center rounded-lg bg-muted/30 p-1"
              aria-label="Library view"
            >
              <Button
                variant={view.mode === 'grid' ? 'default' : 'ghost'}
                size="sm"
                className="h-8 px-3"
                onClick={() => onView({ mode: 'grid' })}
                aria-label="Grid view"
              >
                <Grid3X3 />
              </Button>
              <Button
                variant={view.mode === 'list' ? 'default' : 'ghost'}
                size="sm"
                className="h-8 px-3"
                onClick={() => onView({ mode: 'list' })}
                aria-label="List view"
              >
                <List />
              </Button>
            </div>
            {view.mode === 'grid' && (
              <div className="size-control flex min-w-50 items-center gap-2 rounded-lg bg-muted/30 p-2">
                <span className="text-xs whitespace-nowrap text-muted-foreground">
                  Size:
                </span>
                <Slider
                  value={[view.gridSize]}
                  min={100}
                  max={300}
                  step={10}
                  className="flex-1"
                  onValueChange={(value) =>
                    onView({
                      gridSize: Array.isArray(value) ? value[0] : value
                    })
                  }
                />
                <output className="sr-only">{view.gridSize}px</output>
                <Button
                  variant="ghost"
                  size="icon-xs"
                  className="hover:bg-muted/50"
                  onClick={() => onView({ gridSize: 150 })}
                  title="Reset to default size"
                >
                  <RotateCcw className="size-3" />
                </Button>
              </div>
            )}
          </div>
          <div className="flex items-center justify-between gap-4">
            <div className="flex items-center gap-2">
              <DropdownMenu>
                <DropdownMenuTrigger
                  render={
                    <Button
                      variant="outline"
                      size="sm"
                      className="gap-2 bg-background/50"
                    />
                  }
                >
                  <Filter />
                  Filter
                  {view.filter !== 'all' && (
                    <Badge
                      variant="secondary"
                      className="ml-1 h-4 px-1.5 text-xs"
                    >
                      1
                    </Badge>
                  )}
                </DropdownMenuTrigger>
                <DropdownMenuContent className="glassmorphism border-border/30 w-full">
                  {filters.map((item) => (
                    <DropdownMenuItem
                      key={item.value}
                      onClick={() => onView({ filter: item.value })}
                    >
                      {item.label}
                      {item.value === 'all' && total !== null
                        ? ` (${total})`
                        : ''}
                    </DropdownMenuItem>
                  ))}
                </DropdownMenuContent>
              </DropdownMenu>
              <DropdownMenu>
                <DropdownMenuTrigger
                  render={
                    <Button
                      variant="outline"
                      size="sm"
                      className="gap-2 bg-background/50"
                    />
                  }
                >
                  <ArrowUpDown />
                  Sort: {sorts.find((item) => item.value === view.sort)?.label}
                </DropdownMenuTrigger>
                <DropdownMenuContent className="glassmorphism border-border/30">
                  {sorts.map((item) => (
                    <DropdownMenuItem
                      key={item.value}
                      onClick={() => onView({ sort: item.value })}
                    >
                      {item.label}
                    </DropdownMenuItem>
                  ))}
                </DropdownMenuContent>
              </DropdownMenu>
              <DropdownMenu>
                <DropdownMenuTrigger
                  render={
                    <Button
                      variant="outline"
                      size="sm"
                      className="gap-2 bg-background/50"
                    />
                  }
                >
                  <SortAsc
                    className={view.direction === 'desc' ? 'rotate-180' : ''}
                  />
                  {directionLabel(view.sort, view.direction)}
                </DropdownMenuTrigger>
                <DropdownMenuContent className="glassmorphism border-border/30">
                  <DropdownMenuItem
                    onClick={() => onView({ direction: 'asc' })}
                  >
                    <SortAsc />
                    {directionLabel(view.sort, 'asc')}
                  </DropdownMenuItem>
                  <DropdownMenuItem
                    onClick={() => onView({ direction: 'desc' })}
                  >
                    <SortAsc className="rotate-180" />
                    {directionLabel(view.sort, 'desc')}
                  </DropdownMenuItem>
                </DropdownMenuContent>
              </DropdownMenu>
            </div>
            <div className="flex items-center gap-4 text-sm text-muted-foreground">
              <span>
                {count === null ? '…' : `${count} of ${total ?? count} games`}
                {search && (
                  <small className="ml-2 text-xs">
                    for &quot;
                    {search.length > 32 ? `${search.slice(0, 32)}...` : search}
                    &quot;
                  </small>
                )}
              </span>
              <div className="hidden items-center gap-1 text-xs text-muted-foreground/60 md:flex">
                <kbd className="rounded bg-muted/50 px-1.5 py-0.5">/</kbd>
                <span>to search</span>
                <span className="mx-2">•</span>
                <kbd className="rounded bg-muted/50 px-1.5 py-0.5">ESC</kbd>
                <span>to clear</span>
              </div>
            </div>
          </div>
        </div>
      </motion.div>
      {hasActiveFilters && (
        <motion.div
          initial={reducedMotion ? false : { opacity: 0, y: -10 }}
          animate={{ opacity: 1, y: 0 }}
          className="flex shrink-0 flex-wrap items-center gap-2"
        >
          <span className="text-sm text-muted-foreground">Active filters:</span>
          {search && (
            <Badge
              variant="secondary"
              className="cursor-pointer gap-1 transition-colors hover:bg-destructive hover:text-destructive-foreground"
              onClick={() => onSearch('')}
            >
              Search: &quot;
              {search.length > 32 ? `${search.slice(0, 32)}...` : search}&quot;
              <X />
            </Badge>
          )}
          {view.filter !== 'all' && (
            <Badge
              variant="secondary"
              className="cursor-pointer gap-1 transition-colors hover:bg-destructive hover:text-destructive-foreground"
              onClick={() => onView({ filter: 'all' })}
            >
              {filters.find((item) => item.value === view.filter)?.label}
              <X />
            </Badge>
          )}
          <Button
            variant="ghost"
            size="sm"
            className="h-6 px-2 text-xs text-muted-foreground"
            onClick={reset}
          >
            Clear all
          </Button>
        </motion.div>
      )}
    </>
  );
}
