import { ImageOff } from 'lucide-react';
import { useState, type ImgHTMLAttributes, type ReactNode } from 'react';
import { Skeleton } from '@/components/ui/skeleton';
import { cn } from '@/lib/utils';

const loadedImages = new Set<string>();

export async function preloadImage(src: string) {
  if (loadedImages.has(src)) return;
  const image = new Image();
  image.src = src;
  try {
    await image.decode();
    loadedImages.add(src);
  } catch {}
}

export function RemoteImage({
  src,
  alt,
  className,
  imageClassName,
  fallback,
  onLoad,
  onError,
  ...props
}: ImgHTMLAttributes<HTMLImageElement> & {
  src: string;
  imageClassName?: string;
  fallback?: ReactNode;
}) {
  const [failedSrc, setFailedSrc] = useState<string | null>(null);
  const [loadedSrc, setLoadedSrc] = useState<string | null>(null);
  const failed = failedSrc === src;
  const loaded = loadedSrc === src || loadedImages.has(src);
  if (failed)
    return (
      <span
        className={cn(
          'flex items-center justify-center bg-muted/30 text-muted-foreground',
          className
        )}
        title={alt || 'Image unavailable'}
      >
        {fallback ?? <ImageOff className="size-8 opacity-60" />}
        <span className="sr-only">{alt || 'Image unavailable'}</span>
      </span>
    );
  return (
    <span className={cn('relative block shrink-0 overflow-hidden', className)}>
      {!loaded && (
        <Skeleton className="absolute inset-0 size-full animate-none" />
      )}
      <img
        {...props}
        className={cn(
          'opacity-0 transition-opacity duration-150 motion-reduce:transition-none',
          loaded && 'opacity-100',
          imageClassName
        )}
        src={src}
        alt={alt}
        onLoad={(event) => {
          loadedImages.add(src);
          loadedImages.add(event.currentTarget.currentSrc);
          setLoadedSrc(src);
          onLoad?.(event);
        }}
        onError={(event) => {
          setFailedSrc(src);
          onError?.(event);
        }}
      />
    </span>
  );
}
