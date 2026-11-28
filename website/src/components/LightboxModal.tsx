import { X } from 'lucide-react';
import { useEffect, useRef } from 'react';

import type { ScreenshotItem } from '../data/site-data';

interface LightboxModalProps {
  screenshot: ScreenshotItem | null;
  onClose: () => void;
}

export function LightboxModal({ screenshot, onClose }: LightboxModalProps) {
  const dialogRef = useRef<HTMLDialogElement>(null);

  useEffect(() => {
    const dialog = dialogRef.current;
    if (!dialog) return;
    if (screenshot && !dialog.open) dialog.showModal();
    if (!screenshot && dialog.open) dialog.close();
  }, [screenshot]);

  return (
    <dialog
      ref={dialogRef}
      onClose={onClose}
      onClick={(event) => event.target === event.currentTarget && onClose()}
      aria-label={screenshot?.title}
      className="lightbox m-auto max-h-[94vh] w-[min(96vw,1400px)] bg-transparent p-0 text-foreground backdrop:bg-black/85"
    >
      {screenshot ? (
        <figure className="overflow-hidden rounded-xl border border-border-strong bg-panel">
          <div className="flex items-center justify-between gap-4 px-4 py-2.5">
            <p className="text-sm font-semibold">{screenshot.title}</p>
            <button
              type="button"
              onClick={onClose}
              aria-label="Close"
              className="inline-flex size-8 items-center justify-center rounded-lg text-muted-foreground hover:bg-accent hover:text-accent-foreground"
            >
              <X className="size-4" aria-hidden="true" />
            </button>
          </div>
          <img src={screenshot.src} alt={screenshot.alt} className="block max-h-[80vh] w-full object-contain" />
          <figcaption className="px-4 py-3 text-sm text-muted-foreground">{screenshot.caption}</figcaption>
        </figure>
      ) : null}
    </dialog>
  );
}
