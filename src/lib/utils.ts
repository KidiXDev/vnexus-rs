import type { CSSProperties } from 'react';

export { cn } from 'cn';

export function staggerStyle(index: number): CSSProperties {
  return { '--stagger': index } as CSSProperties;
}

export const MIN_PENDING_MS = 500;

export async function withMinimumDuration<T>(
  task: Promise<T>,
  minimumMs = MIN_PENDING_MS
): Promise<T> {
  const [result] = await Promise.allSettled([
    task,
    new Promise((resolve) => {
      setTimeout(resolve, minimumMs);
    })
  ]);
  if (result.status === 'rejected') throw result.reason;
  return result.value;
}
