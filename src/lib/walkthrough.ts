import { api } from '@/lib/api';
import type { WalkthroughPage } from '@/types/models';

const japaneseText = /[\p{Script=Han}\p{Script=Hiragana}\p{Script=Katakana}]/u;

export async function translateWalkthroughPage(
  page: WalkthroughPage,
  target: string
): Promise<WalkthroughPage> {
  const texts = new Set<string>();
  const collect = (text: string) => {
    if (japaneseText.test(text)) texts.add(text.trim());
  };
  collect(page.title);
  const lines = page.tables.flatMap(({ rows }) =>
    rows.flat().flatMap((cell) => cell.lines)
  );
  for (const line of lines)
    if (line.kind === 'text')
      for (const span of line.spans) collect(span.text);

  const originals = [...texts];
  if (originals.length === 0) return page;
  const results = await api.translateWalkthrough(originals, target);
  const translations = new Map(
    originals.map((text, index) => [text, results[index]?.trim()])
  );
  const translated = (text: string) => {
    const original = text.trim();
    const replacement = translations.get(original);
    return replacement ? text.replace(original, () => replacement) : text;
  };
  return {
    ...page,
    title: translated(page.title),
    tables: page.tables.map((table) => ({
      rows: table.rows.map((row) =>
        row.map((cell) => ({
          ...cell,
          lines: cell.lines.map((line) =>
            line.kind === 'text'
              ? {
                  ...line,
                  spans: line.spans.map((span) => ({
                    ...span,
                    text: translated(span.text)
                  }))
                }
              : line
          )
        }))
      )
    }))
  };
}

export function isSeiyaWalkthrough(value: string): boolean {
  try {
    const url = new URL(value);
    const onSite =
      url.hostname === 'seiya-saiga.com' ||
      url.hostname.endsWith('.seiya-saiga.com');
    return (
      (url.protocol === 'https:' || url.protocol === 'http:') &&
      onSite &&
      url.pathname.startsWith('/game/') &&
      url.pathname.endsWith('.html') &&
      url.pathname.split('/').filter(Boolean).length >= 3
    );
  } catch {
    return false;
  }
}
