import { useQuery } from '@tanstack/react-query';
import {
  BookOpen,
  Calendar,
  Clock,
  Download,
  ExternalLink,
  RefreshCw,
  UserRound
} from 'lucide-react';
import { useEffect, useRef, useState } from 'react';

import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { VndbText } from '@/components/VndbText';
import { api, errorMessage } from '@/lib/api';
import {
  formatBytes,
  formatDate,
  formatPlaytime,
  formatReleaseDate
} from '@/lib/format';
import { queryKeys } from '@/lib/query';
import type { GameDetail } from '@/types/models';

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
  const side = useRef<HTMLDivElement>(null);
  const [sideHeight, setSideHeight] = useState(0);
  const overview = useQuery({
    queryKey: queryKeys.vndbOverview(game.vndbId ?? ''),
    queryFn: () => api.getVndbOverview(game.vndbId as string),
    enabled: Boolean(game.vndbId),
    staleTime: 24 * 60 * 60_000
  });
  const links = overview.data?.externalLinks ?? [];
  const tags = [...new Set([...game.customTags, ...game.remoteTags])];

  useEffect(() => {
    const element = side.current;
    if (!element) return;
    const measure = () => setSideHeight(element.offsetHeight);
    const observer = new ResizeObserver(measure);
    observer.observe(element);
    measure();
    return () => observer.disconnect();
  }, [game.id, links.length, tags.length]);

  return (
    <div className="grid grid-cols-1 gap-6 lg:grid-cols-3">
      <div className="lg:col-span-2" style={{ height: sideHeight || 'auto' }}>
        <Card className="glassmorphism h-full border-border/20">
          <CardHeader>
            <CardTitle>Description</CardTitle>
          </CardHeader>
          <CardContent
            className="overflow-y-auto"
            style={{
              maxHeight: sideHeight ? Math.max(180, sideHeight - 100) : 500
            }}
          >
            <div className="leading-relaxed wrap-break-word text-muted-foreground">
              <VndbText>
                {game.description || 'No description available.'}
              </VndbText>
            </div>
          </CardContent>
        </Card>
      </div>

      <div ref={side} className="space-y-4">
        <Card className="glassmorphism border-border/20">
          <CardHeader>
            <CardTitle>Game Information</CardTitle>
          </CardHeader>
          <CardContent>
            <Info
              icon={<UserRound />}
              label="Developer"
              value={game.developer || 'Unknown'}
            />
            <Info
              icon={<Calendar />}
              label="Release Date"
              value={formatReleaseDate(game.releaseDate)}
            />
            <Info
              icon={<Clock />}
              label="Playtime"
              value={formatPlaytime(game.playtimeSeconds)}
            />
            <Info
              icon={<Calendar />}
              label="Last Played"
              value={
                game.lastPlayedAt
                  ? formatDate(game.lastPlayedAt)
                  : 'Never Played'
              }
            />
            <div className="flex items-center gap-3">
              <Download className="size-4 text-muted-foreground" />
              <div className="min-w-0 flex-1">
                <div className="font-medium">Size</div>
                <div className="text-sm text-muted-foreground">
                  {formatBytes(game.installSizeBytes)}
                </div>
              </div>
              {game.executablePath && (
                <Button
                  variant="ghost"
                  size="icon-xs"
                  aria-label="Refresh install size"
                  disabled={refreshingSize}
                  onClick={onRefreshSize}
                >
                  <RefreshCw className={refreshingSize ? 'animate-spin' : ''} />
                </Button>
              )}
            </div>
          </CardContent>
        </Card>

        <Card className="glassmorphism border-border/20">
          <CardHeader>
            <CardTitle>Tags</CardTitle>
          </CardHeader>
          <CardContent>
            {tags.length > 0 ? (
              <div className="flex flex-wrap gap-2">
                {tags.slice(0, 5).map((tag) => (
                  <Badge key={tag} variant="outline" className="text-xs">
                    {tag}
                  </Badge>
                ))}
                {tags.length > 5 && (
                  <Badge variant="outline" className="text-xs">
                    +{tags.length - 5}
                  </Badge>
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
  icon,
  label,
  value
}: {
  icon: React.ReactNode;
  label: string;
  value: string;
}) {
  return (
    <div className="flex items-center gap-3">
      <span className="text-muted-foreground [&>svg]:size-4">{icon}</span>
      <div>
        <div className="font-medium">{label}</div>
        <div className="text-sm text-muted-foreground">{value}</div>
      </div>
    </div>
  );
}
