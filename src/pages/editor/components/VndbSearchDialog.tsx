import { withMinimumDuration } from '@/lib/utils';
import { useQuery } from '@tanstack/react-query';
import { Database, Search } from 'lucide-react';
import { useState } from 'react';
import { ConfirmDialog } from '@/components/Modal';
import { RemoteImage } from '@/components/RemoteImage';
import { Button } from '@/components/ui/button';
import {
  Dialog,
  DialogContent,
  DialogHeader,
  DialogTitle
} from '@/components/ui/dialog';
import { Input } from '@/components/ui/input';
import { ScrollArea } from '@/components/ui/scroll-area';
import { Skeleton } from '@/components/ui/skeleton';
import { api, errorMessage } from '@/lib/api';
import { remoteImage } from '@/lib/covers';
import { useModal } from '@/hooks/use-modal';
import type { VndbOverview, VndbSearchItem } from '@/types/models';

export function VndbSearchDialog({
  open,
  onOpenChange,
  onOpenChangeComplete,
  onSelect
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onOpenChangeComplete: (open: boolean) => void;
  onSelect: (overview: VndbOverview) => void;
}) {
  const [search, setSearch] = useState('');
  const [submitted, setSubmitted] = useState('');
  const pending = useModal<VndbSearchItem>();
  const [selecting, setSelecting] = useState(false);
  const [selectError, setSelectError] = useState<string | null>(null);
  const query = useQuery({
    queryKey: ['vndb', 'search', submitted],
    queryFn: () => api.searchVndb(submitted),
    enabled: open && submitted.length >= 2,
    staleTime: 5 * 60_000
  });
  const runSearch = () => {
    const clean = search.trim();
    if (clean.length >= 2) setSubmitted(clean);
  };

  async function confirmSelection() {
    if (!pending.data) return;
    setSelecting(true);
    setSelectError(null);
    try {
      onSelect(
        await withMinimumDuration(api.getVndbOverview(pending.data.vndbId))
      );
      pending.close();
      onOpenChange(false);
    } catch (error) {
      setSelectError(errorMessage(error));
      pending.close();
      onOpenChange(true);
    } finally {
      setSelecting(false);
    }
  }

  return (
    <>
      <Dialog
        open={open}
        onOpenChange={onOpenChange}
        onOpenChangeComplete={onOpenChangeComplete}
      >
        <DialogContent className="min-w-175 max-h-[80vh] gap-6 border-border/50 bg-background/95 py-8 pr-6 pl-8 backdrop-blur-xl">
          <DialogHeader>
            <DialogTitle className="text-lg font-semibold">
              Search Visual Novels
            </DialogTitle>
          </DialogHeader>
          <div className="space-y-4">
            <div className="flex gap-2">
              <Input
                value={search}
                onChange={(event) => setSearch(event.target.value)}
                onKeyDown={(event) => {
                  if (event.key === 'Enter') runSearch();
                }}
                placeholder="Search for visual novels..."
                className="flex-1"
              />
              <Button
                onClick={runSearch}
                disabled={query.isFetching || search.trim().length < 2}
                aria-label="Search VNDB"
              >
                <Search />
              </Button>
            </div>
            {query.data && query.data.length > 0 && (
              <p className="text-sm text-muted-foreground">
                Showing {query.data.length} result
                {query.data.length === 1 ? '' : 's'}
              </p>
            )}
            {selectError && (
              <p className="text-sm text-destructive">{selectError}</p>
            )}
            <ScrollArea className="h-96 pr-6">
              {query.isFetching && (
                <div className="space-y-4">
                  {Array.from({ length: 5 }, (_, index) => (
                    <div
                      key={index}
                      className="flex items-start gap-4 rounded-lg border p-4"
                    >
                      <Skeleton className="h-36 w-28 shrink-0 rounded-md" />
                      <div className="flex-1 space-y-2">
                        <Skeleton className="h-6 w-3/4" />
                        <Skeleton className="h-4 w-1/2" />
                        <Skeleton className="h-4 w-2/3" />
                      </div>
                    </div>
                  ))}
                </div>
              )}
              {!query.isFetching && !query.isError && !submitted && (
                <div className="py-8 text-center text-muted-foreground">
                  Start typing in search box above
                </div>
              )}
              {query.isError && (
                <div className="py-8 text-center text-destructive">
                  {errorMessage(query.error)}
                </div>
              )}
              {!query.isFetching && query.data?.length === 0 && (
                <div className="py-8 text-center text-muted-foreground">
                  No results found for &quot;{submitted}&quot;
                </div>
              )}
              {!query.isFetching && query.data && query.data.length > 0 && (
                <div className="space-y-4">
                  {query.data.map((item) => (
                    <button
                      key={item.vndbId}
                      type="button"
                      className="flex w-full items-start gap-4 rounded-lg border p-4 text-left transition-colors hover:bg-accent"
                      onClick={() => {
                        pending.show(item);
                        onOpenChange(false);
                      }}
                    >
                      <div className="relative h-36 w-28 shrink-0 overflow-hidden rounded-md">
                        {item.image ? (
                          <RemoteImage
                            src={remoteImage(item.image)}
                            alt={item.title}
                            className="h-full w-full"
                            imageClassName="h-full w-full object-cover"
                            loading="lazy"
                          />
                        ) : (
                          <span className="flex h-full w-full items-center justify-center bg-muted/30 text-muted-foreground">
                            <Database />
                          </span>
                        )}
                      </div>
                      <div className="min-w-0 max-w-md flex-1 space-y-2">
                        <div>
                          <h3
                            className="truncate text-lg font-semibold"
                            title={item.title}
                          >
                            {item.title}
                          </h3>
                          {item.alternateTitle && (
                            <p className="truncate text-sm text-muted-foreground">
                              {item.alternateTitle}
                            </p>
                          )}
                        </div>
                        <div className="flex flex-wrap gap-4 text-sm">
                          {item.rating !== null && (
                            <span>
                              <strong>Rating:</strong> {item.rating.toFixed(1)}
                            </span>
                          )}
                          {item.developers.length > 0 && (
                            <span className="truncate">
                              <strong>Developers:</strong>{' '}
                              {item.developers.join(', ')}
                            </span>
                          )}
                        </div>
                      </div>
                    </button>
                  ))}
                </div>
              )}
            </ScrollArea>
          </div>
        </DialogContent>
      </Dialog>
      <ConfirmDialog
        open={pending.open}
        title="Link to VNDB?"
        description="Selecting this visual novel will overwrite the current game data and lock it to VNDB. This action cannot be undone. Do you want to continue?"
        confirmLabel="Yes"
        busy={selecting}
        onConfirm={() => void confirmSelection()}
        onClose={() => {
          pending.close();
          onOpenChange(true);
        }}
        onOpenChangeComplete={pending.dialogProps.onOpenChangeComplete}
      />
    </>
  );
}
