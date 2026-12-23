import { ArrowUp, ChevronRight, Download, Smartphone } from 'lucide-react';
import type { CSSProperties } from 'react';

import { ACKNOWLEDGEMENTS, SITE_LINKS } from '../data/site-data';
import { crawlLength, crawlState, useReveal } from '../hooks/useReveal';
import { CrawlText } from './CrawlText';
import { GitHubIcon } from './GitHubIcon';

const CLOSING = ['Bring your visual novels home.'] as const;

const CHOICES = [
  { label: 'Download for Windows', href: SITE_LINKS.setup, icon: Download, primary: true },
  { label: 'Get VNexus Play for Android', href: SITE_LINKS.playApk, icon: Smartphone, primary: false },
  { label: 'Star on GitHub', href: SITE_LINKS.github, icon: GitHubIcon, primary: false },
] as const;

const DISCLAIMER = [
  'VNexus is free, open-source software provided "as is", without warranty of any kind. See the GNU GPL v3.0 for the full terms.',
  'VNexus only organizes and launches games that are already on your computer. It does not provide, host, sell, or link to any game files. Where the games in your library come from, and whether you have the right to own and play them, is entirely your responsibility. The developers of VNexus accept no liability for how it is used.',
  'VNexus is an independent project. It is not affiliated with or endorsed by VNDB, Seiya Saiga, Discord, or any game developer or publisher. Game titles, cover art, and characters shown on this site belong to their respective owners and appear only to illustrate the app.',
  'Machine translations can be inaccurate. Translation providers you configure are third-party services with their own terms and privacy policies. Please support the creators by buying the games you enjoy.',
] as const;

export function Footer() {
  const { ref, reveal } = useReveal<HTMLElement>();

  return (
    <footer>
      <section
        ref={ref}
        data-crawl={crawlState(reveal)}
        style={{ '--n': crawlLength(CLOSING) } as CSSProperties}
        className="relative isolate overflow-hidden border-t border-border"
      >
        <div aria-hidden="true" className="absolute inset-0 -z-10 bg-[url('/images/scene-backdrop.jpg')] bg-cover bg-[position:60%_40%] opacity-55" />
        <div aria-hidden="true" className="absolute inset-0 -z-10 bg-linear-to-b from-background via-background/35 to-background" />
        <div aria-hidden="true" className="screentone scene-tone absolute inset-0 -z-10" />
        <p aria-hidden="true" lang="ja" className="tategaki absolute top-12 right-[5%] hidden text-[clamp(2.5rem,4vw,3.5rem)] md:block">
          積みゲーを、崩そう。
        </p>

        <div className="mx-auto max-w-4xl px-4 pt-28 pb-24 sm:px-6 sm:pt-36 sm:pb-32">
          <div className="dialogue relative rounded-2xl border border-border-strong bg-background/85 px-6 pt-10 pb-8 sm:px-10 sm:pt-12 sm:pb-10">
            <p className="nameplate absolute -top-4 left-5 inline-flex items-center gap-2 rounded-lg border border-border-strong bg-panel-raised py-1.5 pr-3.5 pl-1.5 text-sm font-semibold text-foreground sm:left-8">
              <img src="/images/icon.webp" alt="" width={24} height={24} className="size-6 rounded-md" />
              VNexus
            </p>
            <h2 className="display text-4xl text-foreground sm:text-6xl">
              <span className="sr-only">{CLOSING.join(' ')}</span>
              <CrawlText lines={CLOSING} glosses={{ home: 'おかえり' }} />
            </h2>
          </div>

          <ul className="mx-auto mt-8 flex max-w-md flex-col gap-3">
            {CHOICES.map((choice, index) => (
              <li key={choice.label} className="choice" style={{ '--c': index } as CSSProperties}>
                <a
                  href={choice.href}
                  target={choice.href === SITE_LINKS.github ? '_blank' : undefined}
                  rel="noreferrer"
                  className={`group flex items-center gap-3 rounded-xl border px-5 py-3.5 text-base font-semibold transition-[transform,background-color,filter] duration-200 hover:translate-x-1 ${
                    choice.primary
                      ? 'border-primary bg-primary text-primary-foreground shadow-[0_8px_24px_-8px_var(--primary)] hover:brightness-110'
                      : 'border-border-strong bg-background/80 text-foreground hover:bg-panel-raised'
                  }`}
                >
                  <ChevronRight className="size-4 -translate-x-1 opacity-0 transition-[opacity,transform] duration-200 group-hover:translate-x-0 group-hover:opacity-100 group-focus-visible:opacity-100" aria-hidden="true" />
                  <choice.icon className="size-4.5" aria-hidden="true" />
                  {choice.label}
                </a>
              </li>
            ))}
          </ul>
        </div>
      </section>

      <div className="border-t border-border">
        <div className="mx-auto grid max-w-7xl gap-10 px-4 py-12 sm:px-6 lg:grid-cols-12 lg:px-8">
          <div className="lg:col-span-4">
            <a href="#top" className="inline-flex items-center gap-2.5 rounded-lg">
              <img src="/images/icon.webp" alt="" width={36} height={36} className="size-9 rounded-lg" />
              <span className="text-base font-bold tracking-tight text-foreground">VNexus</span>
            </a>
            <p className="mt-3 max-w-xs text-sm leading-relaxed text-muted-foreground">
              A local-first visual novel library and launcher for Windows, with streaming to Android.
            </p>
            <p className="mt-2 max-w-xs text-sm leading-relaxed text-muted-foreground">
              Free software under the{' '}
              <a href={SITE_LINKS.license} target="_blank" rel="noreferrer" className="text-foreground underline decoration-border-strong hover:decoration-primary">
                GNU GPL v3.0
              </a>
              .
            </p>
          </div>
          <div className="lg:col-span-8">
            <p className="text-sm font-semibold text-foreground">Built on</p>
            <ul className="mt-3 grid gap-x-8 gap-y-3 sm:grid-cols-2">
              {ACKNOWLEDGEMENTS.map((item) => (
                <li key={item.name} className="text-sm">
                  <a href={item.href} target="_blank" rel="noreferrer" className="font-medium text-foreground hover:text-primary">
                    {item.name}
                  </a>
                  <span className="text-muted-foreground"> · {item.detail}</span>
                </li>
              ))}
            </ul>
          </div>
        </div>

        <div className="mx-auto max-w-7xl px-4 sm:px-6 lg:px-8">
          <section aria-labelledby="disclaimer" className="border-t border-border py-10">
            <h2 id="disclaimer" className="text-sm font-semibold text-foreground">
              Disclaimer
            </h2>
            <div className="mt-3 grid gap-x-10 gap-y-3 text-xs leading-relaxed text-muted-foreground md:grid-cols-2">
              {DISCLAIMER.map((paragraph) => (
                <p key={paragraph} className="max-w-prose">
                  {paragraph}
                </p>
              ))}
            </div>
          </section>

          <div className="flex flex-col gap-3 border-t border-border py-6 text-xs text-muted-foreground sm:flex-row sm:items-center sm:justify-between">
            <p>© 2026 KidiXDev. Released under the GNU GPL v3.0.</p>
            <a href="#top" className="group inline-flex items-center gap-1.5 rounded-md font-medium transition-colors hover:text-foreground">
              Back to top
              <ArrowUp className="size-3.5 transition-transform duration-300 group-hover:-translate-y-0.5" aria-hidden="true" />
            </a>
          </div>
        </div>
      </div>
    </footer>
  );
}
