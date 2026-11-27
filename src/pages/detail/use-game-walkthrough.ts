import { useQuery } from '@tanstack/react-query';
import { useState } from 'react';
import { toast } from 'sonner';

import { api, errorMessage } from '@/lib/api';
import { queryKeys } from '@/lib/query';
import { isSeiyaWalkthrough } from '@/lib/walkthrough';
import type { GameDetail } from '@/types/models';

export function useGameWalkthrough(game: GameDetail | undefined) {
  const lookup = useQuery({
    queryKey: queryKeys.walkthrough(game?.id ?? '', [
      game?.title ?? null,
      game?.alternateTitle ?? null
    ]),
    queryFn: () => api.findWalkthrough(game?.id ?? ''),
    enabled: Boolean(game) && !game?.walkthroughUrl,
    staleTime: 12 * 60 * 60_000,
    retry: false
  });
  const [open, setOpen] = useState(false);
  const url = game?.walkthroughUrl ?? lookup.data?.url ?? null;
  const readable = url !== null && isSeiyaWalkthrough(url);

  const show = () => {
    if (!url) return;
    if (readable) setOpen(true);
    else
      void api
        .openExternalUrl(url)
        .catch((error) => toast.error(errorMessage(error)));
  };

  return {
    url,
    searching: lookup.isFetching,
    retry: !url && lookup.isError ? () => void lookup.refetch() : null,
    show,
    reader: readable ? { url, open, onOpenChange: setOpen } : null
  };
}
