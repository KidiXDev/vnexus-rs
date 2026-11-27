import type { ReactNode } from 'react';

import {
  Card,
  CardAction,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle
} from '@/components/ui/card';
import { cn } from '@/lib/utils';

export function StatisticsPanel({
  title,
  description,
  action,
  className,
  children
}: {
  title: string;
  description: string;
  action?: ReactNode;
  className?: string;
  children: ReactNode;
}) {
  return (
    <Card className={cn('glassmorphism border-border/30', className)}>
      <CardHeader>
        <CardTitle>{title}</CardTitle>
        <CardDescription>{description}</CardDescription>
        {action && <CardAction>{action}</CardAction>}
      </CardHeader>
      <CardContent className="flex-1">{children}</CardContent>
    </Card>
  );
}

export function EmptyHistory() {
  return (
    <p className="flex h-48 items-center justify-center text-center text-sm text-muted-foreground">
      No sessions recorded yet. Play a game from VNexus to start building your
      history.
    </p>
  );
}
