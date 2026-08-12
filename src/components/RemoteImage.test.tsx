// @vitest-environment jsdom

import { fireEvent, render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import { RemoteImage } from './RemoteImage';

describe('RemoteImage', () => {
  it('replaces its skeleton with a faded-in image after loading', () => {
    const { container } = render(<RemoteImage src="cover.jpg" alt="Cover" />);
    expect(container.querySelector('[data-slot="skeleton"]')).not.toBeNull();

    const image = screen.getByRole('img', { name: 'Cover' });
    fireEvent.load(image);

    expect(container.querySelector('[data-slot="skeleton"]')).toBeNull();
    expect(image.className).toContain('opacity-100');
  });
});
