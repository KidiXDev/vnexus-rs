import { Fragment, type CSSProperties, type ReactNode } from 'react';

import { crawlLength } from '../hooks/useReveal';

interface CrawlTextProps {
  lines: readonly string[];
  glosses?: Readonly<Record<string, string>>;
}

export function NextCue() {
  return (
    <svg
      viewBox="0 0 12 10"
      aria-hidden="true"
      className="next-cue ml-[0.18em] inline-block h-[0.24em] w-[0.3em] align-baseline text-primary"
    >
      <path d="M1 1h10L6 9z" fill="currentColor" />
    </svg>
  );
}

export function CrawlText({ lines, glosses = {} }: CrawlTextProps) {
  let index = 0;

  const renderWord = (word: string) => {
    const chars = [...word].map((char) => (
      <span key={index} className="ch" style={{ '--i': index++ } as CSSProperties}>
        {char}
      </span>
    ));
    const gloss = glosses[word.replace(/[.,!?]$/, '')];
    if (!gloss) return chars;
    return (
      <span className="glossed relative inline-block">
        {chars}
        <span lang="ja" className="gloss">
          {gloss}
        </span>
      </span>
    );
  };

  return (
    <span aria-hidden="true" className="crawl" style={{ '--n': crawlLength(lines) } as CSSProperties}>
      {lines.map((line, lineIndex) => (
        <span key={line} className="block">
          {line.split(' ').map((word, wordIndex): ReactNode => (
            <Fragment key={wordIndex}>
              {wordIndex > 0 ? ' ' : null}
              {renderWord(word)}
            </Fragment>
          ))}
          {lineIndex === lines.length - 1 ? <NextCue /> : null}
        </span>
      ))}
    </span>
  );
}
