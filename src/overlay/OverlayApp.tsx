import { useCallback, useEffect, useRef, useState } from 'react';
import { getCurrentWindow } from '@tauri-apps/api/window';
import {
  api,
  onTranslatorAction,
  onTranslatorLine,
  onTranslatorResult,
  onTranslatorStatus
} from '@/lib/api';
import type {
  OverlayConfig,
  ProviderResult,
  TranslatorConfig,
  TranslatorLine,
  TranslatorStatus
} from '@/types/translator';
import { OverlayToolbar } from '@/overlay/OverlayToolbar';
import {
  originalStyle,
  panelStyle,
  translationStyle
} from '@/overlay/overlay-style';

interface ProviderView {
  id: string;
  name: string;
  color: string;
  result?: ProviderResult;
}

export default function OverlayApp() {
  const [config, setConfig] = useState<TranslatorConfig | null>(null);
  const [status, setStatus] = useState<TranslatorStatus | null>(null);
  const [line, setLine] = useState<TranslatorLine | null>(null);
  const [results, setResults] = useState<Map<string, ProviderResult>>(
    new Map()
  );
  const [hovering, setHovering] = useState(false);
  const [hidden, setHidden] = useState(false);
  const hideTimer = useRef<number>(0);
  const lineRef = useRef<TranslatorLine | null>(null);

  useEffect(() => {
    const root = document.querySelector('#root');
    root?.classList.add('overlay-root');
    return () => root?.classList.remove('overlay-root');
  }, []);

  const refreshConfig = useCallback(() => {
    void api.getTranslatorConfig().then(setConfig);
    void api.translatorStatus().then(setStatus);
  }, []);

  useEffect(() => {
    refreshConfig();
    const unlisten = getCurrentWindow().onFocusChanged(({ payload }) => {
      if (payload) refreshConfig();
    });
    return () => void unlisten.then((fn) => fn());
  }, [refreshConfig]);

  useEffect(() => {
    const disposers: Promise<() => void>[] = [
      onTranslatorLine((next) => {
        lineRef.current = next;
        setLine(next);
        setResults(new Map());
        setHidden(false);
      }),
      onTranslatorResult((result) => {
        if (lineRef.current && result.lineId === lineRef.current.id) {
          setResults((current) =>
            new Map(current).set(result.providerId, result)
          );
        }
      }),
      onTranslatorStatus(setStatus)
    ];
    return () =>
      disposers.forEach((disposer) => void disposer.then((fn) => fn()));
  }, []);

  const patchOverlay = useCallback((patch: Partial<OverlayConfig>) => {
    setConfig((current) => {
      if (!current) return current;
      const overlay = { ...current.overlay, ...patch };
      if ('clickThrough' in patch) {
        void getCurrentWindow().setIgnoreCursorEvents(overlay.clickThrough);
      }
      const next = { ...current, overlay };
      void api.updateTranslatorConfig(next).catch(() => {});
      return next;
    });
  }, []);

  const copyOriginal = useCallback(() => {
    if (line?.original)
      void navigator.clipboard?.writeText(line.original).catch(() => {});
  }, [line]);

  useEffect(() => {
    const unlisten = onTranslatorAction((action) => {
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
        case 'toggleOverlay':
          void getCurrentWindow()
            .isVisible()
            .then((visible) =>
              visible ? getCurrentWindow().hide() : getCurrentWindow().show()
            );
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
    });
    return () => void unlisten.then((fn) => fn());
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
      className="relative flex h-full w-full flex-col overflow-hidden rounded-lg"
      style={panelStyle(overlay)}
      onMouseEnter={() => setHovering(true)}
      onMouseLeave={() => setHovering(false)}
    >
      <div
        className={`absolute inset-x-0 top-0 z-10 flex justify-center p-1 transition-opacity ${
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
      <div className="flex-1 space-y-1 overflow-auto px-4 py-3">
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
      <div
        aria-hidden
        onMouseDown={() =>
          void getCurrentWindow().startResizeDragging('SouthEast')
        }
        className="absolute bottom-0 right-0 size-4 cursor-nwse-resize"
      />
    </div>
  );
}
