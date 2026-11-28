import { useEffect, useRef, useState } from 'react';

import { BackupTile } from './BackupTile';
import { DiscordTile } from './DiscordTile';
import { LaunchTile } from './LaunchTile';
import { PlaytimeTile } from './PlaytimeTile';
import { SearchTile } from './SearchTile';
import { SpoilerTile } from './SpoilerTile';
import { TranslatorTile } from './TranslatorTile';

type Reveal = 'idle' | 'pending' | 'shown';

function useReveal() {
  const ref = useRef<HTMLDivElement>(null);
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

export function Board() {
  const { ref, reveal } = useReveal();

  return (
    <section id="board" className="scroll-mt-16 border-t border-border bg-panel/40 pt-12 pb-20 sm:pb-28">
      <div className="mx-auto max-w-7xl px-4 sm:px-6 lg:px-8">
        <div className="grid gap-4 lg:grid-cols-12 lg:items-end">
          <h2 className="display text-4xl text-foreground sm:text-5xl lg:col-span-7">
            Skip the feature list. Try the features.
          </h2>
          <p className="max-w-xl text-base leading-relaxed text-muted-foreground lg:col-span-5">
            Seven features, running right here. The real app runs on Windows
            with your own library.
          </p>
        </div>

        <div
          ref={ref}
          data-reveal={reveal}
          className="board mt-10 grid gap-4 md:grid-cols-2 lg:grid-cols-12 lg:gap-5"
        >
          <TranslatorTile />
          <SearchTile />
          <SpoilerTile />
          <PlaytimeTile />
          <DiscordTile />
          <LaunchTile />
          <BackupTile />
        </div>
      </div>
    </section>
  );
}
