import { useCallback, useEffect, useReducer, useRef, useState } from 'react';
import { getCurrentWindow } from '@tauri-apps/api/window';
import {
  api,
  disposeListeners,
  onTranslatorAction,
  onTranslatorConfig,
  onTranslatorLine,
  onTranslatorResult,
  onTranslatorStatus
} from '@/lib/api';
import type {
  OverlayConfig,
  ProviderResult,
  TranslatorConfig,
  TranslatorStatus
} from '@/types/translator';
import { displayReducer, initialDisplay } from '@/overlay/display-state';
import { OverlayToolbar } from '@/overlay/OverlayToolbar';
import { cn } from '@/lib/utils';
import {
  originalStyle,
  panelStyle,
  translationStyle
} from '@/overlay/overlay-style';

const OVERLAY_LABEL = 'overlay';
const TOOLBAR_HEIGHT = 36;
const PANEL_PADDING = 24;
const PROMOTE_AFTER_MS = 6000;
const EMPTY_RESULTS = new Map<string, ProviderResult>();

interface ProviderView {
  id: string;
  name: string;
  color: string;
  result?: ProviderResult;
}

export default function OverlayApp() {
  const [config, setConfig] = useState<TranslatorConfig | null>(null);
  const [status, setStatus] = useState<TranslatorStatus | null>(null);
  const [display, dispatch] = useReducer(displayReducer, initialDisplay);
  const line = display.shown?.line ?? null;
  const results = display.shown?.results ?? EMPTY_RESULTS;
  const incomingId = display.incoming?.line.id;
  const [hovering, setHovering] = useState(false);
  const [hidden, setHidden] = useState(false);
  const hideTimer = useRef<number>(0);
  const contentRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const root = document.querySelector('#root');
    root?.classList.add('overlay-root');
    return () => root?.classList.remove('overlay-root');
  }, []);

  useEffect(() => {
    void api.getTranslatorConfig().then(setConfig);
    void api.translatorStatus().then(setStatus);
    return disposeListeners(
      onTranslatorConfig(({ source, config: next }) => {
        if (source !== OVERLAY_LABEL) setConfig(next);
      })
    );
  }, []);

  const autoHeight = config?.overlay.autoHeight ?? false;
  const growDelay = config?.overlay.growDelayMs ?? 0;
  const shrinkDelay = config?.overlay.shrinkDelayMs ?? 0;
  useEffect(() => {
    const content = contentRef.current;
    if (!autoHeight || !content) return;
    let requested = 0;
    let timer = 0;
    const request = (height: number) => {
      requested = height;
      void api.overlayFitHeight(height).catch(() => {});
    };
    const fit = () => {
      const height = Math.ceil(
        TOOLBAR_HEIGHT + PANEL_PADDING + content.offsetHeight
      );
      window.clearTimeout(timer);
      if (Math.abs(height - requested) < 2) return;
      const delay =
        requested === 0 ? 0 : height > requested ? growDelay : shrinkDelay;
      if (delay === 0) request(height);
      else timer = window.setTimeout(() => request(height), delay);
    };
    const observer = new ResizeObserver(fit);
    observer.observe(content);
    fit();
    return () => {
      observer.disconnect();
      window.clearTimeout(timer);
    };
  }, [autoHeight, growDelay, shrinkDelay]);

  useEffect(() => {
    return disposeListeners(
      onTranslatorLine((next) => {
        dispatch({ type: 'line', line: next });
        setHidden(false);
      }),
      onTranslatorResult((result) => dispatch({ type: 'result', result })),
      onTranslatorStatus(setStatus)
    );
  }, []);

  useEffect(() => {
    if (incomingId === undefined) return;
    const timer = window.setTimeout(
      () => dispatch({ type: 'promote', lineId: incomingId }),
      PROMOTE_AFTER_MS
    );
    return () => window.clearTimeout(timer);
  }, [incomingId]);

  const patchOverlay = useCallback(
    (patch: Partial<OverlayConfig>) => {
      if (!config) return;
      const next = { ...config, overlay: { ...config.overlay, ...patch } };
      setConfig(next);
      void api.updateTranslatorConfig(next).catch(() => {});
    },
    [config]
  );

  const copyOriginal = useCallback(() => {
    if (line?.original)
      void navigator.clipboard?.writeText(line.original).catch(() => {});
  }, [line]);

  useEffect(() => {
    return disposeListeners(
      onTranslatorAction((action) => {
        switch (action) {
          case 'toggleOriginal':
            patchOverlay({ showOriginal: !config?.overlay.showOriginal });
            break;
          case 'toggleClickThrough':
            patchOverlay({ clickThrough: !config?.overlay.clickThrough });
            break;
          case 'toggleLock':
            patchOverlay({ lockToolbar: !config?.overlay.lockToolbar });
            break;
          case 'copyOriginal':
            copyOriginal();
            break;
          case 'copyTranslation': {
            const first = results.values().next().value;
            if (first?.text)
              void navigator.clipboard?.writeText(first.text).catch(() => {});
            break;
          }
          case 'selectText':
            void api.openTranslatorPanel('threads');
            break;
          case 'selectProcess':
            void api.openTranslatorPanel('process');
            break;
          case 'openHistory':
            void api.openTranslatorPanel('history');
            break;
          default:
            break;
        }
      })
    );
  }, [config, results, patchOverlay, copyOriginal]);

  useEffect(() => {
    window.clearTimeout(hideTimer.current);
    const seconds = config?.overlay.autoHideSeconds ?? 0;
    if (seconds > 0 && !hovering && line) {
      hideTimer.current = window.setTimeout(
        () => setHidden(true),
        seconds * 1000
      );
    }
    return () => window.clearTimeout(hideTimer.current);
  }, [config?.overlay.autoHideSeconds, hovering, line]);

  if (!config) return null;
  const overlay = config.overlay;
  const providers: ProviderView[] = config.providers.map((provider) => ({
    id: provider.id,
    name: provider.name,
    color: provider.color,
    result: results.get(provider.id)
  }));

  const toolbarVisible = hovering || overlay.lockToolbar;
  const originalBlock =
    overlay.showOriginal && line ? (
      <p
        key="original"
        className="m-0 leading-snug"
        style={originalStyle(overlay)}
      >
        {line.original}
      </p>
    ) : null;
  const translationBlocks = providers
    .filter((provider) => provider.result)
    .map((provider) => (
      <p
        key={provider.id}
        className="m-0 leading-snug"
        style={translationStyle(overlay, provider.color)}
      >
        {overlay.showProviderName && (
          <span className="mr-1 opacity-60">{provider.name}:</span>
        )}
        {provider.result?.error ? (
          <span className="text-red-400">{provider.result.error}</span>
        ) : (
          provider.result?.text
        )}
      </p>
    ));

  const body = overlay.originalFirst
    ? [originalBlock, ...translationBlocks]
    : [...translationBlocks, originalBlock];

  return (
    <div
      className={cn(
        'flex h-full w-full',
        overlay.toolbarPosition === 'bottom' ? 'flex-col-reverse' : 'flex-col'
      )}
      onMouseEnter={() => setHovering(true)}
      onMouseLeave={() => setHovering(false)}
    >
      <div
        className={`flex h-9 shrink-0 items-center justify-center transition-opacity ${
          toolbarVisible ? 'opacity-100' : 'pointer-events-none opacity-0'
        }`}
      >
        <OverlayToolbar
          config={overlay}
          status={status}
          onPatch={patchOverlay}
          onCopy={copyOriginal}
        />
      </div>
      <div
        className="relative flex min-h-0 flex-1 flex-col overflow-hidden rounded-lg"
        style={panelStyle(overlay)}
      >
        <div className="flex-1 overflow-auto px-4 py-3">
          <div ref={contentRef} className="space-y-1">
            {hidden ? null : line ? (
              body
            ) : (
              <p
                className="m-0 text-sm text-white/50"
                style={{ textAlign: overlay.centered ? 'center' : 'left' }}
              >
                {status?.hasSelection
                  ? 'Waiting for text…'
                  : 'Select a text thread from the overlay toolbar.'}
              </p>
            )}
          </div>
        </div>
        <div
          aria-hidden
          onMouseDown={() =>
            void getCurrentWindow().startResizeDragging('SouthEast')
          }
          className="absolute bottom-0 right-0 size-4 cursor-nwse-resize"
        />
      </div>
    </div>
  );
}
