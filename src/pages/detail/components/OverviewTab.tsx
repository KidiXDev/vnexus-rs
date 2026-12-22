import { useQuery } from '@tanstack/react-query';
import { BookOpen, ExternalLink, RefreshCw } from 'lucide-react';
import { useState } from 'react';

import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { VndbText } from '@/components/VndbText';
import { api, errorMessage } from '@/lib/api';
import { formatBytes, formatReleaseDate } from '@/lib/format';
import { queryKeys } from '@/lib/query';
import type { GameDetail } from '@/types/models';

const COLLAPSED_TAGS = 12;

export function OverviewTab({
  game,
  walkthroughUrl,
  searchingWalkthrough,
  onRetryWalkthrough,
  refreshingSize,
  onRefreshSize,
  onOpenWalkthrough
}: {
  game: GameDetail;
  walkthroughUrl: string | null;
  searchingWalkthrough: boolean;
  onRetryWalkthrough: (() => void) | null;
  refreshingSize: boolean;
  onRefreshSize: () => void;
  onOpenWalkthrough: () => void;
}) {
  const [tagsExpanded, setTagsExpanded] = useState(false);
  const overview = useQuery({
    queryKey: queryKeys.vndbOverview(game.vndbId ?? ''),
    queryFn: () => api.getVndbOverview(game.vndbId as string),
    enabled: Boolean(game.vndbId),
    staleTime: 24 * 60 * 60_000
  });
  const links = overview.data?.externalLinks ?? [];
  const tags = [...new Set([...game.customTags, ...game.remoteTags])];
  const visibleTags = tagsExpanded ? tags : tags.slice(0, COLLAPSED_TAGS);

  return (
    <div className="grid grid-cols-1 items-start gap-6 lg:grid-cols-3">
      <div className="lg:col-span-2">
        <Card className="glassmorphism border-border/20">
          <CardHeader>
            <CardTitle>Description</CardTitle>
          </CardHeader>
          <CardContent>
            <div className="leading-relaxed wrap-break-word text-muted-foreground">
              <VndbText>
                {game.description || 'No description available.'}
              </VndbText>
            </div>
          </CardContent>
        </Card>
      </div>

      <div className="space-y-4">
        <Card className="glassmorphism border-border/20">
          <CardHeader>
            <CardTitle>Game Information</CardTitle>
          </CardHeader>
          <CardContent>
            <dl className="space-y-3">
              <Info label="Developer">{game.developer || 'Unknown'}</Info>
              <Info label="Release Date">
                {formatReleaseDate(game.releaseDate)}
              </Info>
              <Info label="Size">
                {formatBytes(game.installSizeBytes)}
                {game.executablePath && (
                  <Button
                    variant="ghost"
                    size="icon-xs"
                    aria-label="Refresh install size"
                    disabled={refreshingSize}
                    onClick={onRefreshSize}
                  >
                    <RefreshCw
                      className={refreshingSize ? 'animate-spin' : ''}
                    />
                  </Button>
                )}
              </Info>
            </dl>
          </CardContent>
        </Card>

        <Card className="glassmorphism border-border/20">
          <CardHeader>
            <CardTitle>Tags</CardTitle>
          </CardHeader>
          <CardContent>
            {tags.length > 0 ? (
              <div className="flex flex-wrap gap-2">
                {visibleTags.map((tag) => (
                  <Badge key={tag} variant="outline" className="text-xs">
                    {tag}
                  </Badge>
                ))}
                {tags.length > COLLAPSED_TAGS && (
                  <Button
                    variant="ghost"
                    size="xs"
                    className="h-5 rounded-4xl bg-accent px-2 text-accent-foreground"
                    aria-expanded={tagsExpanded}
                    onClick={() => setTagsExpanded(!tagsExpanded)}
                  >
                    {tagsExpanded
                      ? 'Show Less'
                      : `+${tags.length - COLLAPSED_TAGS} More`}
                  </Button>
                )}
              </div>
            ) : (
              <p className="text-sm text-muted-foreground">
                No tags available.
              </p>
            )}
          </CardContent>
        </Card>

        <Card className="glassmorphism border-border/20">
          <CardHeader>
            <CardTitle>External Resources</CardTitle>
          </CardHeader>
          <CardContent>
            {walkthroughUrl && (
              <Button
                variant="outline"
                size="sm"
                className="w-full justify-start"
                onClick={onOpenWalkthrough}
              >
                <BookOpen /> View Walkthrough
              </Button>
            )}
            {onRetryWalkthrough && (
              <div>
                <output className="block text-sm text-destructive">
                  Could not look up the walkthrough.
                </output>
                <Button
                  variant="outline"
                  size="sm"
                  disabled={searchingWalkthrough}
                  onClick={onRetryWalkthrough}
                >
                  Retry walkthrough lookup
                </Button>
              </div>
            )}
            {game.vndbId ? (
              <>
                <Button
                  variant="outline"
                  size="sm"
                  className="w-full justify-start"
                  onClick={() =>
                    void api.openExternalUrl(`https://vndb.org/${game.vndbId}`)
                  }
                >
                  <ExternalLink /> View on VNDB
                </Button>
                {links.map((link) => (
                  <Button
                    key={link.url}
                    variant="outline"
                    size="sm"
                    className="w-full justify-start"
                    onClick={() => void api.openExternalUrl(link.url)}
                  >
                    <ExternalLink /> {link.label}
                  </Button>
                ))}
                {overview.isError && (
                  <p className="text-sm text-destructive">
                    {errorMessage(overview.error)}
                  </p>
                )}
              </>
            ) : (
              !walkthroughUrl &&
              !onRetryWalkthrough &&
              !searchingWalkthrough && (
                <p className="text-sm text-muted-foreground">
                  No external resources available.
                </p>
              )
            )}
          </CardContent>
        </Card>
      </div>
    </div>
  );
}

function Info({
  label,
  children
}: {
  label: string;
  children: React.ReactNode;
}) {
  return (
    <div className="flex items-start justify-between gap-6">
      <dt className="shrink-0 text-muted-foreground">{label}</dt>
      <dd className="flex min-w-0 items-center gap-1 text-right font-medium wrap-anywhere">
        {children}
      </dd>
    </div>
  );
}
