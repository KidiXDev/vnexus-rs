import { useEffect, useRef, useState } from 'react';

export type Reveal = 'idle' | 'pending' | 'shown';

export function useReveal<T extends HTMLElement>() {
  const ref = useRef<T>(null);
  const [reveal, setReveal] = useState<Reveal>('idle');

  useEffect(() => {
    const element = ref.current;
    if (!element || element.getBoundingClientRect().top < window.innerHeight * 0.85) return;
    setReveal('pending');
    const observer = new IntersectionObserver(
      ([entry]) => {
        if (!entry.isIntersecting) return;
        setReveal('shown');
        observer.disconnect();
      },
      { rootMargin: '0px 0px -15% 0px' },
    );
    observer.observe(element);
    return () => observer.disconnect();
  }, []);

  return { ref, reveal };
}

export function crawlLength(lines: readonly string[]) {
  return [...lines.join('')].filter((char) => char !== ' ').length;
}

export function crawlState(reveal: Reveal) {
  if (reveal === 'pending') return 'wait';
  return reveal === 'shown' ? 'play' : undefined;
}
