import { Loader2, RotateCcw, TriangleAlert } from 'lucide-react';
import type { ReactNode } from 'react';

import { Button } from '@/components/ui/button';
import { cn } from '@/lib/utils';

export function Page({
  title,
  subtitle,
  actions,
  children,
  className = ''
}: {
  title: string;
  subtitle: string;
  actions?: ReactNode;
  children: ReactNode;
  className?: string;
}) {
  return (
    <section className={cn('flex h-full flex-col', className)}>
      <header className="w-full space-y-2 p-8 pb-0">
        <div className="flex items-start justify-between gap-4">
          <div>
            <h1 className="bg-linear-to-r from-primary to-accent-foreground bg-clip-text text-3xl font-bold text-transparent">
              {title}
            </h1>
            <p className="mt-2 text-muted-foreground">{subtitle}</p>
          </div>
          {actions && <div className="flex items-center gap-2">{actions}</div>}
        </div>
      </header>
      <div className="min-h-0 w-full flex-1 p-8">{children}</div>
    </section>
  );
}

export function LoadingState({ label = 'Loading…' }: { label?: string }) {
  return (
    <output className="flex h-full min-h-48 items-center justify-center gap-2 text-sm text-muted-foreground">
      <Loader2 className="size-5 animate-spin text-primary" />
      <span>{label}</span>
    </output>
  );
}

export function ErrorState({
  message,
  retry
}: {
  message: string;
  retry?: () => void;
}) {
  return (
    <div
      className="flex h-full min-h-48 flex-col items-center justify-center gap-4 p-6 text-center"
      role="alert"
    >
      <span className="flex size-14 items-center justify-center rounded-full bg-destructive/10 text-destructive">
        <TriangleAlert className="size-6" aria-hidden="true" />
      </span>
      <div className="space-y-1.5">
        <strong className="block text-base font-semibold">
          Couldn’t load this view
        </strong>
        <p className="max-w-md text-sm text-muted-foreground">{message}</p>
      </div>
      {retry && (
        <Button variant="outline" onClick={retry}>
          <RotateCcw />
          Try again
        </Button>
      )}
    </div>
  );
}
