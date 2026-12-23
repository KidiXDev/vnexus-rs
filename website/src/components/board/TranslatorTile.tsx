import { BookMarked, ChevronRight, Columns2, Eye, MousePointerClick } from 'lucide-react';
import { useEffect, useState } from 'react';

import { TRANSLATOR_SAMPLES } from '../../data/site-data';
import { Tile, Toggle } from './Tile';

function useStreamedText(text: string) {
  const [progress, setProgress] = useState({ text, shown: text.length });
  const reduced = typeof window !== 'undefined' && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  const shown = reduced ? text.length : progress.text === text ? progress.shown : 0;

  useEffect(() => {
    if (reduced) return;
    const timer = window.setInterval(() => {
      setProgress((current) => {
        const next = Math.min((current.text === text ? current.shown : 0) + 2, text.length);
        if (next >= text.length) window.clearInterval(timer);
        return { text, shown: next };
      });
    }, 18);
    return () => window.clearInterval(timer);
  }, [text, reduced]);

  return { text: text.slice(0, shown), done: shown >= text.length };
}

export function TranslatorTile() {
  const [lineIndex, setLineIndex] = useState(0);
  const [showOriginal, setShowOriginal] = useState(true);
  const [secondProvider, setSecondProvider] = useState(true);
  const [glossary, setGlossary] = useState(true);
  const [clickThrough, setClickThrough] = useState(false);

  const line = TRANSLATOR_SAMPLES[lineIndex];
  const streamed = useStreamedText(line.llmTranslation);

  return (
    <Tile
      row={0}
      className="md:col-span-2 lg:col-span-7 lg:row-span-2"
      title="Translate Japanese while you play"
      description="LunaTranslator reads the text from the game. VNexus translates it into an overlay on the game window, with character names from VNDB."
      note="Sample lines. Works with Google Translate or any OpenAI-compatible API, including local Ollama."
    >
      <div className="flex flex-wrap gap-1.5">
        <Toggle pressed={showOriginal} onClick={() => setShowOriginal((v) => !v)}>
          <Eye className="size-3.5" aria-hidden="true" />
          Original text
        </Toggle>
        <Toggle pressed={secondProvider} onClick={() => setSecondProvider((v) => !v)}>
          <Columns2 className="size-3.5" aria-hidden="true" />
          Compare providers
        </Toggle>
        <Toggle pressed={glossary} onClick={() => setGlossary((v) => !v)}>
          <BookMarked className="size-3.5" aria-hidden="true" />
          VNDB names
        </Toggle>
        <Toggle pressed={clickThrough} onClick={() => setClickThrough((v) => !v)}>
          <MousePointerClick className="size-3.5" aria-hidden="true" />
          Click-through
        </Toggle>
      </div>

      <div className="relative mt-4 flex min-h-[24rem] flex-1 flex-col justify-end overflow-hidden rounded-lg bg-[oklch(14%_0.03_265)] p-3 sm:p-5">
        <div aria-hidden="true" className="absolute inset-0 bg-[url('/images/scene-backdrop.jpg')] bg-cover bg-[position:70%_50%]" />
        <div aria-hidden="true" className="absolute inset-0 bg-linear-to-b from-[oklch(14%_0.03_265/55%)] via-[oklch(14%_0.03_265/15%)] to-[oklch(14%_0.03_265/75%)]" />
        <p
          key={`scene-${line.id}`}
          aria-hidden="true"
          lang="ja"
          className="swap-in pointer-events-none absolute top-12 hidden sm:block right-4 text-[clamp(2.5rem,5.5vw,4.25rem)] leading-none font-bold tracking-[0.06em] text-white/25 select-none [writing-mode:vertical-rl] sm:right-8"
        >
          {line.sceneJp}
        </p>

        <div className="relative mb-auto flex items-center justify-between text-xs text-white/75">
          <span className="inline-flex items-center gap-2">
            <span className="size-2 rounded-full bg-[oklch(78%_0.17_155)]" aria-hidden="true" />
            Hooked · {line.scene}
          </span>
          <span className="tabular">
            Line {lineIndex + 1} / {TRANSLATOR_SAMPLES.length}
          </span>
        </div>

        <div
          className={`relative mt-6 rounded-lg border p-4 text-white transition-[background-color,border-color,box-shadow] duration-300 sm:p-5 ${
            clickThrough
              ? 'border-white/10 bg-[oklch(12%_0.02_260/55%)]'
              : 'border-white/15 bg-[oklch(12%_0.02_260/88%)] shadow-[0_12px_32px_-12px_black]'
          }`}
        >
          {showOriginal ? (
            <p key={`jp-${line.id}`} lang="ja" className="swap-in border-b border-white/10 pb-3 text-[15px] leading-relaxed text-white/80">
              <span className="mr-2 rounded bg-white/10 px-1.5 py-0.5 text-xs text-white/70">{line.speakerJp}</span>
              {line.original}
            </p>
          ) : null}

          <p className={`text-base leading-relaxed sm:text-[17px] ${showOriginal ? 'pt-3' : ''}`}>
            <span className="mr-2 text-xs font-semibold tracking-wide text-[oklch(78%_0.13_250)]">LLM</span>
            <span className="font-semibold">[{line.speakerEn}]</span>{' '}
            <span aria-hidden="true">{streamed.text}</span>
            {streamed.done ? null : (
              <span aria-hidden="true" className="ml-0.5 inline-block h-[1.1em] w-[2px] translate-y-[3px] animate-pulse bg-white/80" />
            )}
            <span className="sr-only">{line.llmTranslation}</span>
          </p>

          {secondProvider ? (
            <p className="swap-in mt-2.5 text-sm leading-relaxed text-white/70">
              <span className="mr-2 text-xs font-semibold tracking-wide text-[oklch(82%_0.1_200)]">Google</span>
              {line.googleTranslation}
            </p>
          ) : null}

          {glossary ? (
            <ul className="swap-in mt-3.5 flex flex-wrap gap-1.5" aria-label="Names from VNDB">
              {line.glossaryTerms.map((term) => (
                <li key={term.jp} className="rounded-full bg-white/10 px-2.5 py-0.5 text-xs text-white/85">
                  <span lang="ja">{term.jp}</span>
                  <span className="mx-1 text-white/45">→</span>
                  {term.en}
                </li>
              ))}
            </ul>
          ) : null}
        </div>

        <div className="relative mt-3 flex justify-end">
          <button
            type="button"
            onClick={() => setLineIndex((i) => (i + 1) % TRANSLATOR_SAMPLES.length)}
            className="inline-flex items-center gap-1 rounded-lg bg-primary px-3.5 py-2 text-sm font-semibold text-primary-foreground transition-[filter] hover:brightness-110"
          >
            Next line
            <ChevronRight className="size-4" aria-hidden="true" />
          </button>
        </div>
      </div>
    </Tile>
  );
}
