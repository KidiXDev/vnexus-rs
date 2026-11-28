import { Download } from 'lucide-react';

import { ACKNOWLEDGEMENTS, SITE_LINKS } from '../data/site-data';
import { GitHubIcon } from './GitHubIcon';

export function Footer() {
  return (
    <footer>
      <section className="mx-auto max-w-7xl px-4 py-24 sm:px-6 sm:py-32 lg:px-8">
        <div className="flex flex-col items-start gap-10 lg:flex-row lg:items-end lg:justify-between">
          <div className="flex items-start gap-5">
            <img src="/images/icon.png" alt="" width={72} height={72} className="hidden size-18 rounded-2xl sm:block" />
            <h2 className="display max-w-2xl text-4xl text-foreground sm:text-6xl">
              Bring your visual novels home.
            </h2>
          </div>
          <div className="flex w-full shrink-0 flex-col gap-3 whitespace-nowrap sm:w-auto sm:flex-row">
            <a
              href={SITE_LINKS.releases}
              target="_blank"
              rel="noreferrer"
              className="inline-flex items-center justify-center gap-2 rounded-xl bg-primary px-6 py-3.5 text-base font-semibold text-primary-foreground shadow-[0_8px_24px_-8px_var(--primary)] transition-[filter] hover:brightness-110"
            >
              <Download className="size-4.5" aria-hidden="true" />
              Download for Windows
            </a>
            <a
              href={SITE_LINKS.github}
              target="_blank"
              rel="noreferrer"
              className="inline-flex items-center justify-center gap-2 rounded-xl border border-border-strong px-6 py-3.5 text-base font-semibold text-foreground transition-colors hover:bg-panel-raised"
            >
              <GitHubIcon className="size-4.5" />
              Star on GitHub
            </a>
          </div>
        </div>
      </section>

      <div className="border-t border-border">
        <div className="mx-auto grid max-w-7xl gap-10 px-4 py-12 sm:px-6 lg:grid-cols-12 lg:px-8">
          <div className="lg:col-span-4">
            <p className="font-bold text-foreground">VNexus</p>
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
      </div>
    </footer>
  );
}
