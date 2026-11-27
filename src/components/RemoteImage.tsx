import { ImageOff } from 'lucide-react';
import { useState, type ImgHTMLAttributes, type ReactNode } from 'react';

import { Skeleton } from '@/components/ui/skeleton';
import { isImageReady, markImageReady } from '@/lib/image-cache';
import { cn } from '@/lib/utils';

type Phase = 'loading' | 'revealing' | 'settled' | 'failed';

function initialPhase(src: string): Phase {
  return isImageReady(src) ? 'settled' : 'loading';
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
  const [state, setState] = useState(() => ({ src, phase: initialPhase(src) }));
  if (state.src !== src) setState({ src, phase: initialPhase(src) });
  const phase = state.src === src ? state.phase : initialPhase(src);
  const setPhase = (next: Phase) =>
    setState((current) =>
      current.src === src ? { src, phase: next } : current
    );

  if (phase === 'failed')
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
      {phase !== 'settled' && (
        <Skeleton className="absolute inset-0 size-full animate-none" />
      )}
      <img
        decoding={phase === 'settled' ? 'sync' : 'async'}
        {...props}
        className={cn(
          'relative',
          phase !== 'settled' && 'transition-opacity duration-200 ease-out',
          phase === 'loading' && 'opacity-0',
          imageClassName
        )}
        src={src}
        alt={alt}
        onLoad={(event) => {
          markImageReady(src);
          if (phase === 'loading') setPhase('revealing');
          onLoad?.(event);
        }}
        onTransitionEnd={(event) => {
          if (event.propertyName === 'opacity') setPhase('settled');
        }}
        onError={(event) => {
          setPhase('failed');
          onError?.(event);
        }}
      />
    </span>
  );
}
