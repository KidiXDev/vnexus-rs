import { getCurrentWindow } from '@tauri-apps/api/window';
import {
  Copy,
  Eye,
  GripVertical,
  History,
  Lock,
  LockOpen,
  Maximize2,
  MousePointerClick,
  Pause,
  Play,
  RefreshCw,
  ScanText,
  Settings,
  SlidersHorizontal,
  SquareMousePointer,
  X
} from 'lucide-react';
import type { ComponentType } from 'react';

import { api } from '@/lib/api';
import type { OverlayConfig, TranslatorStatus } from '@/types/translator';

interface ToolbarProps {
  config: OverlayConfig;
  status: TranslatorStatus | null;
  onPatch: (patch: Partial<OverlayConfig>) => void;
  onCopy: () => void;
}

interface ToolButton {
  key: string;
  label: string;
  icon: ComponentType<{ className?: string }>;
  active?: boolean;
  disabled?: boolean;
  onClick: () => void;
}

export function OverlayToolbar({
  config,
  status,
  onPatch,
  onCopy
}: ToolbarProps) {
  const buttons: ToolButton[] = [
    {
      key: 'retranslate',
      label: 'Re-Translate',
      icon: RefreshCw,
      onClick: () => void api.translatorAction('retranslate')
    },
    {
      key: 'original',
      label: 'Show Original',
      icon: Eye,
      active: config.showOriginal,
      onClick: () => onPatch({ showOriginal: !config.showOriginal })
    },
    { key: 'copy', label: 'Copy', icon: Copy, onClick: onCopy },
    {
      key: 'pause',
      label: status?.paused ? 'Resume' : 'Pause',
      icon: status?.paused ? Play : Pause,
      active: status?.paused,
      onClick: () => void api.translatorAction('togglePause')
    },
    {
      key: 'click-through',
      label: 'Click-Through',
      icon: MousePointerClick,
      active: config.clickThrough,
      onClick: () => onPatch({ clickThrough: !config.clickThrough })
    },
    {
      key: 'lock',
      label: config.lockToolbar ? 'Unlock Toolbar' : 'Lock Toolbar',
      icon: config.lockToolbar ? Lock : LockOpen,
      active: config.lockToolbar,
      onClick: () => onPatch({ lockToolbar: !config.lockToolbar })
    },
    {
      key: 'select-text',
      label: 'Select Text',
      icon: ScanText,
      onClick: () => void api.openTranslatorPanel('threads')
    },
    {
      key: 'select-process',
      label: 'Select Process',
      icon: SquareMousePointer,
      onClick: () => void api.openTranslatorPanel('process')
    },
    {
      key: 'history',
      label: 'History',
      icon: History,
      onClick: () => void api.openTranslatorPanel('history')
    },
    {
      key: 'game-settings',
      label: 'Game Translator Settings',
      icon: SlidersHorizontal,
      disabled: !status?.gameId,
      onClick: () => void api.openTranslatorSettings(status?.gameId ?? null)
    },
    {
      key: 'settings',
      label: 'Translator Settings',
      icon: Settings,
      onClick: () => void api.openTranslatorSettings(null)
    },
    {
      key: 'magpie',
      label: 'Magpie Scale',
      icon: Maximize2,
      onClick: () => void api.translatorAction('magpieFullscreen')
    },
    {
      key: 'close',
      label: 'Close Translator',
      icon: X,
      disabled: !status?.gameId,
      onClick: () => void api.translatorAction('toggleTranslator')
    }
  ];

  return (
    <div className="flex items-center gap-0.5 rounded-md bg-black/70 px-1 py-0.5 backdrop-blur-sm">
      <button
        type="button"
        aria-label="Move Overlay"
        onMouseDown={() => void getCurrentWindow().startDragging()}
        className="flex size-7 cursor-grab items-center justify-center rounded text-white/70 hover:bg-white/10 active:cursor-grabbing"
      >
        <GripVertical className="size-4" />
      </button>
      {buttons.map((button) => (
        <button
          key={button.key}
          type="button"
          aria-label={button.label}
          title={button.label}
          disabled={button.disabled}
          onClick={button.onClick}
          className={`flex size-7 items-center justify-center rounded hover:bg-white/10 disabled:opacity-40 disabled:hover:bg-transparent ${
            button.active ? 'text-primary' : 'text-white/70'
          }`}
        >
          <button.icon className="size-4" />
        </button>
      ))}
    </div>
  );
}
