import { renderToStaticMarkup } from 'react-dom/server';
import { describe, expect, it } from 'vitest';
import { VndbText } from '@/components/VndbText';
import { formatBytes, formatPlaytime, formatReleaseDate } from '@/lib/format';

describe('frontend trust-boundary helpers', () => {
  it('formats persisted counters without losing units', () => {
    expect(formatPlaytime(3_661)).toBe('1h 1m');
    expect(formatBytes(1_073_741_824)).toBe('1.00 GB');
    expect(formatReleaseDate('2009-10-15')).toBe('15 Oct, 2009');
    expect(formatReleaseDate('2026-04')).toBe('Apr, 2026');
    expect(formatReleaseDate('2026')).toBe('2026');
  });

  it('renders supported VNDB markup without activating unsafe links', () => {
    const html = renderToStaticMarkup(
      <VndbText>[b]Title[/b] [url=javascript:alert(1)]unsafe[/url]</VndbText>
    );
    expect(html).toContain('<strong>Title</strong>');
    expect(html).not.toContain('javascript:');
  });
});
