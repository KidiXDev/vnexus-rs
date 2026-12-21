import { useCallback, useEffect, useState } from 'react';

const COPIED_MS = 1_500;

export function useCopyFeedback() {
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    if (!copied) return;
    const timer = setTimeout(() => setCopied(false), COPIED_MS);
    return () => clearTimeout(timer);
  }, [copied]);

  const copy = useCallback((value: string) => {
    void navigator.clipboard.writeText(value).then(() => setCopied(true));
  }, []);

  return { copied, copy };
}
