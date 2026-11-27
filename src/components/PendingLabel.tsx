import type { ReactNode } from 'react';

import { Spinner } from '@/components/ui/spinner';
import { cn } from '@/lib/utils';

export function PendingLabel({
  pending,
  children
}: {
  pending: boolean;
  children: ReactNode;
}) {
  return (
    <span className="relative inline-flex items-center justify-center">
      <span
        className={cn(
          'inline-flex items-center gap-1.5',
          pending && 'invisible'
        )}
      >
        {children}
      </span>
      {pending && <Spinner className="absolute" />}
    </span>
  );
}
