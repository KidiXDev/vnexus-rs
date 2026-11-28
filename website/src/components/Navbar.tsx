import { Download, Menu, X } from 'lucide-react';
import { useEffect, useState } from 'react';

import { SITE_LINKS } from '../data/site-data';
import { GitHubIcon } from './GitHubIcon';

const NAV_LINKS = [
  { href: '#board', label: 'Try it' },
  { href: '#local', label: 'Privacy' },
  { href: '#start', label: 'Install' },
  { href: '#faq', label: 'FAQ' },
] as const;

const iconButton =
  'inline-flex size-9 items-center justify-center rounded-lg text-muted-foreground transition-colors hover:bg-accent hover:text-accent-foreground';

export function Navbar() {
  const [menuOpen, setMenuOpen] = useState(false);
  const [scrolled, setScrolled] = useState(false);

  useEffect(() => {
    const onScroll = () => setScrolled(window.scrollY > 8);
    onScroll();
    window.addEventListener('scroll', onScroll, { passive: true });
    return () => window.removeEventListener('scroll', onScroll);
  }, []);

  return (
    <header
      className={`sticky top-0 z-40 border-b transition-colors duration-300 ${
        scrolled || menuOpen
          ? 'border-border bg-background/95'
          : 'border-transparent bg-background'
      }`}
    >
      <div className="mx-auto flex h-16 max-w-7xl items-center justify-between gap-4 px-4 sm:px-6 lg:px-8">
        <a href="#top" className="flex items-center gap-2.5 rounded-lg">
          <img
            src="/images/icon.png"
            alt=""
            width={32}
            height={32}
            className="size-8 rounded-lg"
          />
          <span className="text-[15px] font-bold tracking-tight text-foreground">
            VNexus
          </span>
          <span className="tabular hidden rounded-md bg-panel-raised px-1.5 py-0.5 text-xs font-medium text-muted-foreground sm:inline">
            v0.1.0
          </span>
        </a>

        <nav aria-label="Primary" className="hidden items-center gap-1 md:flex">
          {NAV_LINKS.map((link) => (
            <a
              key={link.href}
              href={link.href}
              className="rounded-lg px-3 py-2 text-sm font-medium text-muted-foreground transition-colors hover:text-foreground"
            >
              {link.label}
            </a>
          ))}
        </nav>

        <div className="flex items-center gap-1">
          <a
            href={SITE_LINKS.github}
            target="_blank"
            rel="noreferrer"
            aria-label="VNexus on GitHub"
            className={`${iconButton} hidden sm:inline-flex`}
          >
            <GitHubIcon className="size-4" />
          </a>
          <a
            href={SITE_LINKS.releases}
            target="_blank"
            rel="noreferrer"
            className="ml-2 hidden items-center gap-2 rounded-lg bg-primary px-3.5 py-2 text-sm font-semibold text-primary-foreground transition-[filter] hover:brightness-110 sm:inline-flex"
          >
            <Download className="size-4" aria-hidden="true" />
            Download
          </a>
          <button
            type="button"
            onClick={() => setMenuOpen((open) => !open)}
            aria-label={menuOpen ? 'Close menu' : 'Open menu'}
            aria-expanded={menuOpen}
            className={`${iconButton} md:hidden`}
          >
            {menuOpen ? (
              <X className="size-4" aria-hidden="true" />
            ) : (
              <Menu className="size-4" aria-hidden="true" />
            )}
          </button>
        </div>
      </div>

      {menuOpen ? (
        <nav
          aria-label="Mobile"
          className="flex flex-col gap-1 border-t border-border px-4 py-3 md:hidden"
        >
          {NAV_LINKS.map((link) => (
            <a
              key={link.href}
              href={link.href}
              onClick={() => setMenuOpen(false)}
              className="rounded-lg px-3 py-2.5 text-sm font-medium text-muted-foreground hover:bg-accent hover:text-accent-foreground"
            >
              {link.label}
            </a>
          ))}
          <a
            href={SITE_LINKS.releases}
            target="_blank"
            rel="noreferrer"
            className="mt-2 inline-flex items-center justify-center gap-2 rounded-lg bg-primary px-4 py-2.5 text-sm font-semibold text-primary-foreground"
          >
            <Download className="size-4" aria-hidden="true" />
            Download for Windows
          </a>
        </nav>
      ) : null}
    </header>
  );
}
