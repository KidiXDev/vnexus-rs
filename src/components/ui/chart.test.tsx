import { renderToStaticMarkup } from 'react-dom/server';
import { BarChart } from 'recharts';
import { describe, expect, it } from 'vitest';

import { ChartContainer } from '@/components/ui/chart';

describe('ChartContainer', () => {
  it('exposes config colors as inline CSS variables, not a style tag', () => {
    const html = renderToStaticMarkup(
      <ChartContainer config={{ hours: { color: 'var(--primary)' } }}>
        <BarChart data={[]} />
      </ChartContainer>
    );
    expect(html).toContain('--color-hours:var(--primary)');
    expect(html).not.toContain('<style');
  });
});
