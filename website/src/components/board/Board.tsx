import { useReveal } from '../../hooks/useReveal';
import { BackupTile } from './BackupTile';
import { DiscordTile } from './DiscordTile';
import { LaunchTile } from './LaunchTile';
import { PlaytimeTile } from './PlaytimeTile';
import { ScreenshotTile } from './ScreenshotTile';
import { SearchTile } from './SearchTile';
import { SpoilerTile } from './SpoilerTile';
import { TranslatorTile } from './TranslatorTile';

export function Board() {
  const { ref, reveal } = useReveal<HTMLDivElement>();

  return (
    <section id="board" className="scroll-mt-16 border-t border-border bg-panel/40 pt-12 pb-20 sm:pb-28">
      <div className="mx-auto max-w-7xl px-4 sm:px-6 lg:px-8">
        <div className="grid gap-4 lg:grid-cols-12 lg:items-end">
          <h2 className="rule-wipe display text-4xl text-foreground sm:text-5xl lg:col-span-7">
            Skip the feature list. Try the features.
          </h2>
          <p className="max-w-xl text-base leading-relaxed text-muted-foreground lg:col-span-5">
            Eight features, running right here. The real app runs on Windows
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
          <ScreenshotTile />
          <BackupTile />
        </div>
      </div>
    </section>
  );
}
