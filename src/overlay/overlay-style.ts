import type { CSSProperties } from 'react';

import type { OverlayConfig } from '@/types/translator';

export function hexToRgba(hex: string, alpha: number): string {
  const value = hex.replace('#', '');
  const full =
    value.length === 3
      ? value
          .split('')
          .map((c) => c + c)
          .join('')
      : value.padEnd(6, '0').slice(0, 6);
  const r = parseInt(full.slice(0, 2), 16) || 0;
  const g = parseInt(full.slice(2, 4), 16) || 0;
  const b = parseInt(full.slice(4, 6), 16) || 0;
  return `rgba(${r}, ${g}, ${b}, ${Math.min(Math.max(alpha, 0), 1)})`;
}

export function effectStyle(config: OverlayConfig): CSSProperties {
  if (config.effect === 'shadow') {
    const shadow = `0 0 ${config.effectWidth}em ${config.effectColor}`;
    return { textShadow: Array.from({ length: 6 }, () => shadow).join(', ') };
  }
  if (config.effect === 'stroke') {
    return {
      WebkitTextStroke: `${config.effectWidth}em ${config.effectColor}`,
      paintOrder: 'stroke'
    } as CSSProperties;
  }
  return {};
}

export function panelStyle(config: OverlayConfig): CSSProperties {
  return {
    background: hexToRgba(
      config.backgroundColor,
      config.backgroundOpacity / 100
    ),
    textAlign: config.centered ? 'center' : 'left'
  };
}

export function originalStyle(config: OverlayConfig): CSSProperties {
  return {
    fontFamily: config.originalFont,
    fontSize: `${config.originalSize}px`,
    color: config.originalColor,
    ...effectStyle(config)
  };
}

export function translationStyle(
  config: OverlayConfig,
  color: string
): CSSProperties {
  return {
    fontFamily: config.translationFont,
    fontSize: `${config.translationSize}px`,
    color,
    ...effectStyle(config)
  };
}
