import { AlertCircle, CheckCircle2, Info, X } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { useUiStore } from '@/stores/ui-store';

const icons = { success: CheckCircle2, error: AlertCircle, info: Info };

export function Notices() {
  const notices = useUiStore((state) => state.notices);
  const dismiss = useUiStore((state) => state.dismissNotice);
  return (
    <aside
      className="pointer-events-none fixed right-4 bottom-12 z-200 flex w-[360px] flex-col gap-2"
      aria-live="polite"
    >
      {notices.map((notice) => {
        const Icon = icons[notice.kind];
        return (
          <div
            key={notice.id}
            className="glassmorphism pointer-events-auto flex items-center gap-3 rounded-lg border-border/30 p-3 text-sm shadow-2xl"
          >
            <Icon
              className={
                notice.kind === 'error'
                  ? 'text-destructive'
                  : notice.kind === 'success'
                    ? 'text-emerald-400'
                    : 'text-primary'
              }
            />
            <span className="flex-1">{notice.message}</span>
            <Button
              variant="ghost"
              size="icon-sm"
              onClick={() => dismiss(notice.id)}
              aria-label="Dismiss notification"
            >
              <X />
            </Button>
          </div>
        );
      })}
    </aside>
  );
}
