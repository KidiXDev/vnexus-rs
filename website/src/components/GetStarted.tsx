import { Check, Copy, Plus } from 'lucide-react';
import { useState } from 'react';

import { FAQ_ITEMS, SITE_LINKS } from '../data/site-data';

const BUILD_COMMANDS = `git clone https://github.com/KidiXDev/vnexus-rs.git
cd vnexus-rs
bun install
bun run tauri build`;

const STEPS = [
  { title: 'Download the installer', detail: 'Get the latest release from GitHub.' },
  { title: 'Run it', detail: 'Windows 10 or 11, 64-bit.' },
  { title: 'Add your games', detail: 'Import them from Steam or pick an exe. VNDB fills in the details.' },
  { title: 'Pair your phone', detail: 'Optional. Install VNexus Play, turn on Remote Play in Settings, and scan the QR code.' },
] as const;

function CopyButton({ text }: { text: string }) {
  const [copied, setCopied] = useState(false);

  const copy = async () => {
    try {
      await navigator.clipboard.writeText(text);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 2000);
    } catch {
      setCopied(false);
    }
  };

  return (
    <button
      type="button"
      onClick={() => void copy()}
      className="inline-flex items-center gap-1.5 rounded-md px-2 py-1 text-xs font-medium text-muted-foreground transition-colors hover:bg-accent hover:text-accent-foreground"
    >
      {copied ? <Check className="pop-in size-3.5 text-success" aria-hidden="true" /> : <Copy className="size-3.5" aria-hidden="true" />}
      {copied ? 'Copied' : 'Copy'}
    </button>
  );
}

export function GetStarted() {
  return (
    <section className="border-t border-border bg-panel/40 py-20 sm:py-28">
      <div className="mx-auto grid max-w-7xl grid-cols-1 gap-14 px-4 sm:px-6 lg:grid-cols-12 lg:gap-10 lg:px-8">
        <div id="start" className="min-w-0 scroll-mt-24 lg:col-span-5">
          <h2 className="rule-wipe display text-4xl text-foreground sm:text-5xl">Running in a minute.</h2>
          <div className="relative mt-8">
            <span
              aria-hidden="true"
              className="step-thread absolute top-4 bottom-10 left-4 w-px -translate-x-1/2 bg-linear-to-b from-primary/70 to-border-strong"
            />
            <ol className="space-y-6">
              {STEPS.map((step, index) => (
                <li key={step.title} className="flex gap-4">
                  <span className="tabular relative flex size-8 shrink-0 items-center justify-center rounded-full bg-[color-mix(in_oklch,var(--primary)_16%,var(--panel))] text-sm font-semibold text-accent-foreground">
                    {index + 1}
                  </span>
                  <div>
                    <p className="font-semibold text-foreground">
                      {index === 0 ? (
                        <a href={SITE_LINKS.releases} target="_blank" rel="noreferrer" className="underline decoration-primary/50 hover:decoration-primary">
                          {step.title}
                        </a>
                      ) : (
                        step.title
                      )}
                    </p>
                    <p className="mt-1 text-sm leading-relaxed text-muted-foreground">{step.detail}</p>
                  </div>
                </li>
              ))}
            </ol>
          </div>

          <div className="mt-10 overflow-hidden rounded-lg border border-border bg-background">
            <div className="flex items-center justify-between border-b border-border py-1.5 pr-2 pl-4">
              <p className="text-xs font-semibold text-muted-foreground">Or build from source</p>
              <CopyButton text={BUILD_COMMANDS} />
            </div>
            <pre className="overflow-x-auto p-4 font-mono text-[13px] leading-relaxed text-foreground">
              <code>{BUILD_COMMANDS}</code>
            </pre>
          </div>
        </div>

        <div id="faq" className="min-w-0 scroll-mt-24 lg:col-span-6 lg:col-start-7">
          <h2 className="text-2xl font-bold tracking-tight text-foreground">Questions</h2>
          <div className="mt-6 border-t border-border">
            {FAQ_ITEMS.map((item, index) => (
              <details key={item.question} open={index === 0} className="faq group border-b border-border">
                <summary className="flex list-none items-center justify-between gap-4 py-5 text-left font-semibold text-foreground transition-colors hover:text-accent-foreground [&::-webkit-details-marker]:hidden">
                  {item.question}
                  <span className="flex size-7 shrink-0 items-center justify-center rounded-full border border-border-strong text-muted-foreground transition-[background-color,border-color,color] duration-300 group-open:border-primary/50 group-open:bg-accent group-open:text-accent-foreground group-hover:border-primary/50">
                    <Plus className="size-3.5 transition-transform duration-300 ease-[cubic-bezier(0.16,1,0.3,1)] group-open:rotate-45" aria-hidden="true" />
                  </span>
                </summary>
                <p className="faq-answer -mt-1 max-w-prose pb-5 text-sm leading-relaxed text-muted-foreground">{item.answer}</p>
              </details>
            ))}
          </div>
        </div>
      </div>
    </section>
  );
}
