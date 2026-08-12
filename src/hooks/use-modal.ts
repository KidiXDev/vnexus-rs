import { useCallback, useRef, useState } from 'react';

export function useModal<T = undefined>() {
  const [open, setOpen] = useState(false);
  const [data, setData] = useState<T | null>(null);
  const openRef = useRef(false);

  const onOpenChange = useCallback((next: boolean) => {
    openRef.current = next;
    setOpen(next);
  }, []);
  const show = useCallback(
    (next?: T) => {
      setData(next ?? null);
      onOpenChange(true);
    },
    [onOpenChange]
  );
  const close = useCallback(() => onOpenChange(false), [onOpenChange]);
  const onOpenChangeComplete = useCallback((next: boolean) => {
    if (!next && !openRef.current) setData(null);
  }, []);

  return {
    open,
    data,
    show,
    close,
    dialogProps: { open, onOpenChange, onOpenChangeComplete }
  };
}
