import { Download, Maximize2, Smartphone } from 'lucide-react';
import { useState } from 'react';

import { SCREENSHOTS, SITE_LINKS, type ScreenshotItem } from '../data/site-data';
import { CrawlText } from './CrawlText';
import { GitHubIcon } from './GitHubIcon';

interface HeroSectionProps {
  onOpenLightbox: (item: ScreenshotItem) => void;
}

const HEADLINE = ['Every visual novel.', 'One library.'] as const;

export function HeroSection({ onOpenLightbox }: HeroSectionProps) {
  const [activeIndex, setActiveIndex] = useState(0);
  const current = SCREENSHOTS[activeIndex];

  return (
    <section id="top" className="relative isolate overflow-hidden">
      <div aria-hidden="true" className="screentone hero-tone absolute inset-y-0 right-0 -z-10 w-2/3" />
      <p aria-hidden="true" lang="ja" className="tategaki rail absolute top-12 right-6 hidden text-[2.75rem] min-[1400px]:block">
        積みゲーを、崩そう。
      </p>
      <p aria-hidden="true" lang="ja" className="tategaki rail absolute top-28 left-6 hidden text-[2.75rem] min-[1400px]:block">
        物語は、ここから。
      </p>

      <div className="mx-auto max-w-7xl px-4 pt-12 pb-16 sm:px-6 sm:pt-16 lg:px-8 lg:pb-20">
        <div className="grid items-center gap-12 lg:grid-cols-12 lg:gap-10">
          <div className="lg:col-span-5">
            <h1 data-crawl="play" className="display text-[clamp(2.75rem,5.4vw,4.4rem)] text-foreground">
              <span className="sr-only">{HEADLINE.join(' ')}</span>
              <CrawlText lines={HEADLINE} />
            </h1>
            <p className="hero-follow mt-6 max-w-[30rem] text-lg leading-relaxed text-muted-foreground">
              Stop digging through game folders in File Explorer. VNexus is a visual
              novel launcher and library for Windows. It gathers your whole
              collection in one place with covers, playtime, and one-click
              launch, then streams it to your phone.
            </p>
            <div className="hero-follow mt-8 flex flex-col gap-3 sm:flex-row">
              <a
                href={SITE_LINKS.releases}
                target="_blank"
                rel="noreferrer"
                className="inline-flex items-center justify-center gap-2 rounded-xl bg-primary px-6 py-3.5 text-base font-semibold text-primary-foreground shadow-[0_8px_24px_-8px_var(--primary)] transition-[filter,transform] hover:brightness-110 active:translate-y-px"
              >
                <Download className="size-4.5" aria-hidden="true" />
                Download for Windows
              </a>
              <a
                href={SITE_LINKS.github}
                target="_blank"
                rel="noreferrer"
                className="inline-flex items-center justify-center gap-2 rounded-xl border border-border-strong bg-background/60 px-6 py-3.5 text-base font-semibold text-foreground transition-colors hover:bg-panel-raised"
              >
                <GitHubIcon className="size-4.5" />
                View source
              </a>
            </div>
            <a
              href="#phone"
              className="hero-follow mt-6 inline-flex items-center gap-2 text-sm font-medium text-foreground underline decoration-primary/50 underline-offset-4 hover:decoration-primary"
            >
              <Smartphone className="size-4" aria-hidden="true" />
              Play on your phone with VNexus Play
            </a>
            <p className="hero-follow mt-4 text-sm text-muted-foreground">
              Free and open source · Windows 10 &amp; 11 · Everything stays on your PC
            </p>
          </div>

          <figure className="relative lg:col-span-7">
            <div aria-hidden="true" className="scene-light absolute -inset-x-16 -inset-y-20 -z-10" />
            <div className="hero-frame relative overflow-hidden rounded-xl border border-border-strong bg-[oklch(12%_0.02_252)] shadow-[var(--shadow)]">
              <button
                type="button"
                onClick={() => onOpenLightbox(current)}
                aria-label={`Open ${current.title} screenshot full size`}
                className="group relative block w-full"
              >
                <img
                  key={current.id}
                  src={current.src}
                  srcSet={`${current.src.replace('.webp', '-960.webp')} 960w, ${current.src} 1687w`}
                  sizes="(min-width: 1280px) 720px, (min-width: 1024px) 57vw, 100vw"
                  alt={current.alt}
                  width={1687}
                  height={949}
                  fetchPriority="high"
                  className="wipe-in block aspect-[1687/949] w-full object-cover object-top"
                />
                <span className="absolute right-3 bottom-3 inline-flex items-center gap-1.5 rounded-lg bg-black/70 px-2.5 py-1.5 text-xs font-medium text-white opacity-0 transition-opacity group-hover:opacity-100 group-focus-visible:opacity-100">
                  <Maximize2 className="size-3.5" aria-hidden="true" />
                  Full size
                </span>
              </button>
            </div>

            <div className="hero-follow mt-4 flex flex-col gap-3 sm:flex-row sm:items-start sm:justify-between">
              <div role="tablist" aria-label="App views" className="inline-flex shrink-0 rounded-xl bg-panel-raised p-1">
                {SCREENSHOTS.map((item, index) => {
                  const selected = index === activeIndex;
                  return (
                    <button
                      key={item.id}
                      type="button"
                      role="tab"
                      aria-selected={selected}
                      onClick={() => setActiveIndex(index)}
                      className={`rounded-lg px-3 py-1.5 text-sm font-medium transition-colors ${
                        selected
                          ? 'bg-panel text-foreground shadow-sm'
                          : 'text-muted-foreground hover:text-foreground'
                      }`}
                    >
                      {item.label}
                    </button>
                  );
                })}
              </div>
              <figcaption key={current.id} className="swap-in max-w-sm text-sm leading-snug text-muted-foreground sm:text-right">
                {current.caption}
              </figcaption>
            </div>
          </figure>
        </div>
      </div>
    </section>
  );
}
