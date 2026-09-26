import { useQuery } from '@tanstack/react-query';
import { convertFileSrc } from '@tauri-apps/api/core';
import { Image as ImageIcon } from 'lucide-react';
import { useEffect, useMemo } from 'react';
import { ErrorState } from '@/components/Page';
import { RemoteImage } from '@/components/RemoteImage';
import { preloadImage } from '@/lib/image-cache';
import { Badge } from '@/components/ui/badge';
import { Dialog, DialogContent, DialogTitle } from '@/components/ui/dialog';
import { Skeleton } from '@/components/ui/skeleton';
import { api, errorMessage } from '@/lib/api';
import { imageAllowed, remoteImage } from '@/lib/covers';
import { queryKeys } from '@/lib/query';
import { staggerStyle } from '@/lib/utils';
import { useModal } from '@/hooks/use-modal';
import type { VndbContentConfig, VndbImage } from '@/types/models';

const explicitLimit = { safe: 0, suggestive: 1, explicit: 2 } as const;
const violenceLimit = { safe: 0, mild: 1, graphic: 2 } as const;

function imageBlur(image: VndbImage, config: VndbContentConfig): string {
  if (image.sexual > explicitLimit[config.explicit] && image.sexual > 1)
    return 'blur-md';
  if (
    image.sexual > explicitLimit[config.explicit] ||
    image.violence > violenceLimit[config.violence]
  )
    return 'blur-sm';
  return '';
}

function ScreenshotThumbnail({
  image,
  index,
  blur
}: {
  image: VndbImage;
  index: number;
  blur: string;
}) {
  const thumbnail = useQuery({
    queryKey: queryKeys.screenshotThumbnail(image.url),
    queryFn: () => api.getScreenshotThumbnail(image.url),
    staleTime: Infinity,
    retry: false
  });
  if (thumbnail.isPending)
    return <Skeleton className="size-full animate-none rounded-none" />;
  return (
    <RemoteImage
      src={thumbnail.data ? convertFileSrc(thumbnail.data) : remoteImage(image)}
      alt={`Screenshot ${index + 1}`}
      decoding="async"
      width={image.width ?? 640}
      height={image.height ?? 360}
      className="h-full w-full"
      imageClassName={`h-full w-full object-cover transition-transform duration-300 group-hover:scale-105 ${blur}`}
    />
  );
}

function ScreenshotSkeleton() {
  return (
    <div
      className="grid grid-cols-2 gap-4 md:grid-cols-3 lg:grid-cols-4"
      aria-label="Loading VNDB screenshots"
    >
      {Array.from({ length: 8 }, (_, index) => (
        <Skeleton key={index} className="aspect-video w-full rounded-lg" />
      ))}
    </div>
  );
}

export function ScreenshotsTab({
  vndbId,
  config
}: {
  vndbId: string | null;
  config: VndbContentConfig;
}) {
  const viewer = useModal<number>();
  const showViewer = viewer.show;
  const selectedIndex = viewer.data;
  const screenshots = useQuery({
    queryKey: queryKeys.vndbScreenshots(vndbId ?? 'unlinked'),
    queryFn: () => api.getVndbScreenshots(vndbId as string),
    enabled: Boolean(vndbId),
    staleTime: 24 * 60 * 60_000
  });
  const visible = useMemo(
    () =>
      screenshots.data?.filter(({ image }) => imageAllowed(image, config)) ??
      [],
    [config, screenshots.data]
  );
  const selected =
    selectedIndex === null ? null : (visible[selectedIndex]?.image ?? null);
  const selectedAspect =
    selected?.width && selected.height
      ? selected.width / selected.height
      : null;

  useEffect(() => {
    if (selectedIndex === null) return;
    const adjacent = [-1, 0, 1]
      .map(
        (offset) =>
          visible[(selectedIndex + offset + visible.length) % visible.length]
      )
      .filter(Boolean);
    void Promise.all(
      adjacent.map(({ image }) => preloadImage(remoteImage(image, true)))
    );
    const move = (offset: number) =>
      showViewer((selectedIndex + offset + visible.length) % visible.length);
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'ArrowRight') {
        event.preventDefault();
        move(1);
      }
      if (event.key === 'ArrowLeft') {
        event.preventDefault();
        move(-1);
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [selectedIndex, showViewer, visible]);

  if (!vndbId) {
    return (
      <EmptyScreenshots label="Link this game to VNDB to view screenshots." />
    );
  }
  if (screenshots.isPending) return <ScreenshotSkeleton />;
  if (screenshots.isError)
    return (
      <ErrorState
        message={errorMessage(screenshots.error)}
        retry={() => void screenshots.refetch()}
      />
    );
  if (visible.length === 0)
    return (
      <EmptyScreenshots label="No screenshots match your content settings." />
    );

  return (
    <>
      <div className="grid grid-cols-2 gap-4 md:grid-cols-3 lg:grid-cols-4">
        {visible.map(({ image }, index) => {
          const blur = imageBlur(image, config);
          return (
            <button
              type="button"
              key={image.url}
              className="stagger-in group cursor-pointer text-left [content-visibility:auto] [contain-intrinsic-size:240px_135px]"
              style={staggerStyle(index)}
              aria-label={`Open screenshot ${index + 1}`}
              onClick={() => viewer.show(index)}
              onPointerEnter={() => void preloadImage(remoteImage(image, true))}
              onFocus={() => void preloadImage(remoteImage(image, true))}
            >
              <span className="relative block aspect-video overflow-hidden rounded-lg border border-border/30 bg-card transition-colors group-hover:border-primary/30">
                <ScreenshotThumbnail image={image} index={index} blur={blur} />
                {image.sexual > 0 && (
                  <Badge className="absolute right-3 top-3 z-10 bg-red-500 text-white shadow-lg hover:bg-red-600">
                    {image.sexual > 1 ? 'NSFW' : 'Suggestive'}
                  </Badge>
                )}
                {image.violence > 0 && (
                  <Badge className="absolute left-3 top-3 z-10 bg-orange-500 text-white shadow-lg hover:bg-orange-600">
                    Violence
                  </Badge>
                )}
                <span className="absolute inset-0 flex items-center justify-center bg-black/0 transition-colors group-hover:bg-black/20">
                  <ImageIcon className="size-6 text-white opacity-0 transition-opacity group-hover:opacity-100" />
                </span>
              </span>
            </button>
          );
        })}
      </div>

      <Dialog {...viewer.dialogProps}>
        <DialogContent
          showCloseButton={false}
          overlayClassName="bg-black/80 backdrop-blur-sm duration-200"
          className="w-auto border-0 bg-transparent p-0 shadow-none ring-0 duration-200 sm:max-w-none"
          style={
            selectedAspect
              ? {
                  width: `min(85vw, calc(85vh * ${selectedAspect}))`,
                  minWidth: `min(85vw, calc(85vh * ${selectedAspect}))`,
                  aspectRatio: selectedAspect
                }
              : undefined
          }
        >
          <DialogTitle className="sr-only">
            Screenshot {selectedIndex === null ? '' : selectedIndex + 1}
          </DialogTitle>
          {selected && (
            <RemoteImage
              key={selected.url}
              src={remoteImage(selected, true)}
              alt={`Screenshot ${(selectedIndex ?? 0) + 1}`}
              width={selected.width ?? undefined}
              height={selected.height ?? undefined}
              className="animate-in fade-in zoom-in-98 size-full rounded-lg shadow-2xl duration-200"
              imageClassName="size-full object-contain"
            />
          )}
        </DialogContent>
      </Dialog>
    </>
  );
}

function EmptyScreenshots({ label }: { label: string }) {
  return (
    <div className="flex h-100 flex-col items-center justify-center py-12 text-muted-foreground">
      <ImageIcon className="mb-4 size-12" />
      <span className="text-lg">{label}</span>
    </div>
  );
}
