import type { ComponentProps } from 'react';

import { TitledCard } from '@/components/TitledCard';

export function StatisticsPanel(
  props: Omit<ComponentProps<typeof TitledCard>, 'contentClassName'>
) {
  return <TitledCard {...props} contentClassName="flex-1" />;
}

export function EmptyHistory() {
  return (
    <p className="flex h-48 items-center justify-center text-center text-sm text-muted-foreground">
      No sessions recorded yet. Play a game from VNexus to start building your
      history.
    </p>
  );
}
