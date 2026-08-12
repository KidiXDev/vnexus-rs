import { ImageOff } from 'lucide-react';
import { RemoteImage } from '@/components/RemoteImage';
import { coverSources } from '@/lib/covers';
import { cn } from '@/lib/utils';

export function CoverImage({
  title,
  cover320,
  cover640,
  eager = false,
  displayWidth = 300,
  className = ''
}: {
  title: string;
  cover320: string | null;
  cover640: string | null;
  eager?: boolean;
  displayWidth?: number;
  className?: string;
}) {
  const sources = coverSources(cover320, cover640);

  if (!sources.src) {
    return (
      <div
        className={cn(
          'flex h-full w-full flex-col items-center justify-center gap-2 bg-muted/30 text-muted-foreground',
          className
        )}
        aria-label={`No cover for ${title}`}
      >
        <ImageOff className="size-8 opacity-60" aria-hidden="true" />
        <span className="text-3xl font-semibold opacity-40">
          {title.slice(0, 1).toUpperCase()}
        </span>
      </div>
    );
  }

  return (
    <RemoteImage
      className="h-full w-full"
      imageClassName={cn('h-full w-full object-cover', className)}
      src={sources.src}
      srcSet={sources.srcSet}
      sizes={`${displayWidth}px`}
      alt={`${title} cover`}
      loading={eager ? 'eager' : 'lazy'}
      fetchPriority={eager ? 'high' : 'auto'}
      decoding="async"
      width={320}
      height={480}
      fallback={
        <span className="flex flex-col items-center gap-2">
          <ImageOff className="size-8 opacity-60" aria-hidden="true" />
          <span className="text-3xl font-semibold opacity-40">
            {title.slice(0, 1).toUpperCase()}
          </span>
        </span>
      }
    />
  );
}
