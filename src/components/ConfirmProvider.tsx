import {
  createContext,
  useCallback,
  useContext,
  useRef,
  type ReactNode
} from 'react';
import { ConfirmDialog } from '@/components/Modal';
import { useModal } from '@/hooks/use-modal';

export interface ConfirmOptions {
  title: string;
  description: string;
  confirmLabel?: string;
  destructive?: boolean;
}

type Confirm = (options: ConfirmOptions) => Promise<boolean>;

const ConfirmContext = createContext<Confirm | null>(null);

export function ConfirmProvider({ children }: { children: ReactNode }) {
  const modal = useModal<ConfirmOptions>();
  const pending = useRef<((confirmed: boolean) => void) | null>(null);
  const { show, close } = modal;

  const settle = (confirmed: boolean) => {
    pending.current?.(confirmed);
    pending.current = null;
    close();
  };

  const confirm = useCallback<Confirm>(
    (options) =>
      new Promise<boolean>((resolve) => {
        pending.current?.(false);
        pending.current = resolve;
        show(options);
      }),
    [show]
  );

  const request = modal.data;
  return (
    <ConfirmContext value={confirm}>
      {children}
      <ConfirmDialog
        open={modal.open}
        title={request?.title ?? ''}
        description={request?.description ?? ''}
        confirmLabel={request?.confirmLabel ?? 'Delete'}
        destructive={request?.destructive ?? true}
        onConfirm={() => settle(true)}
        onClose={() => settle(false)}
        onOpenChangeComplete={modal.dialogProps.onOpenChangeComplete}
      />
    </ConfirmContext>
  );
}

export function useConfirm(): Confirm {
  const confirm = useContext(ConfirmContext);
  if (!confirm)
    throw new Error('useConfirm must be used within ConfirmProvider');
  return confirm;
}
