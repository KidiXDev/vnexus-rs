import type { ReactNode } from 'react';

import type { OverlayConfig } from '@/types/translator';

import { translationStyle } from './overlay-style';

export function TranslationLine({
  overlay,
  provider,
  children
}: {
  overlay: OverlayConfig;
  provider: { name: string; color: string };
  children: ReactNode;
}) {
  return (
    <p
      className="m-0 leading-snug"
      style={translationStyle(overlay, provider.color)}
    >
      {overlay.showProviderName && (
        <span className="mr-1 opacity-60">{provider.name}:</span>
      )}
      {children}
    </p>
  );
}
