import { Smartphone } from 'lucide-react';

import { SITE_LINKS } from '../data/site-data';
import { PhoneDemo } from './PhoneDemo';

const POINTS = [
  { title: 'Start games from the couch', detail: 'Browse your library on the phone and press Play. The PC does the rest.' },
  { title: 'Play it your way', detail: 'Tap the screen, remap every controller button, or open a full PC keyboard.' },
  { title: 'Help beside the game', detail: 'Walkthroughs and live translations sit next to the video, not on top of it.' },
] as const;

export function PhoneSection() {
  return (
    <section id="phone" className="scroll-mt-16 overflow-x-clip border-t border-border">
      <div className="mx-auto max-w-7xl px-4 py-20 sm:px-6 sm:py-28 lg:px-8">
        <div className="grid grid-cols-1 items-center gap-12 lg:grid-cols-12 lg:gap-10">
          <div className="min-w-0 lg:col-span-5">
            <h2 className="rule-wipe display text-4xl text-foreground sm:text-5xl">Your PC runs it. Your phone reads it.</h2>
            <p className="mt-5 max-w-lg text-base leading-relaxed text-muted-foreground">
              VNexus Play is the Android app for VNexus. It streams your visual
              novels from the PC over your local network, picture and sound.
            </p>
            <a
              href={SITE_LINKS.releases}
              target="_blank"
              rel="noreferrer"
              className="mt-8 inline-flex items-center justify-center gap-2 rounded-xl border border-border-strong bg-background/60 px-6 py-3.5 text-base font-semibold text-foreground transition-colors hover:bg-panel-raised"
            >
              <Smartphone className="size-4.5" aria-hidden="true" />
              Get VNexus Play
            </a>
            <p className="mt-4 text-sm text-muted-foreground">Android 10 or newer · Free and open source</p>
          </div>

          <div className="relative isolate min-w-0 lg:col-span-7">
            <div aria-hidden="true" className="scene-light absolute -inset-x-8 -inset-y-16 -z-10" />
            <img
              src="/images/vnexus-play.webp"
              alt="Three phones running VNexus Play: the game library, a game page with a Play Game button, and Sakura no Uta streaming in landscape with the stream controls open"
              width={1560}
              height={1220}
              loading="lazy"
              className="h-auto w-full"
            />
          </div>
        </div>

        <div className="mt-16 grid grid-cols-1 items-center gap-12 lg:grid-cols-12 lg:gap-10">
          <div className="min-w-0 lg:col-span-7">
            <PhoneDemo />
          </div>
          <dl className="space-y-5 lg:col-span-5">
            {POINTS.map((point) => (
              <div key={point.title} className="border-t border-border pt-4">
                <dt className="font-semibold text-foreground">{point.title}</dt>
                <dd className="mt-1 text-sm leading-relaxed text-muted-foreground">{point.detail}</dd>
              </div>
            ))}
          </dl>
        </div>
      </div>
    </section>
  );
}
