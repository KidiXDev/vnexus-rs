// @vitest-environment jsdom

import { createEvent, fireEvent, render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { markImageReady } from '@/lib/image-cache';

import { RemoteImage } from './RemoteImage';

function finishFade(image: HTMLElement) {
  const event = createEvent.transitionEnd(image);
  Object.defineProperty(event, 'propertyName', { value: 'opacity' });
  fireEvent(image, event);
}

describe('RemoteImage', () => {
  it('fades a new image in over its skeleton, then drops the skeleton', () => {
    const { container } = render(<RemoteImage src="cover.jpg" alt="Cover" />);
    const skeleton = () => container.querySelector('[data-slot="skeleton"]');
    const image = screen.getByRole('img', { name: 'Cover' });
    expect(image.className).toContain('opacity-0');

    fireEvent.load(image);
    expect(image.className).not.toContain('opacity-0');
    expect(skeleton()).not.toBeNull();

    finishFade(image);
    expect(skeleton()).toBeNull();
  });

  it('paints an already decoded image immediately without a fade', () => {
    markImageReady('ready.jpg');
    const { container } = render(<RemoteImage src="ready.jpg" alt="Ready" />);
    const image = screen.getByRole('img', { name: 'Ready' });

    expect(container.querySelector('[data-slot="skeleton"]')).toBeNull();
    expect(image.className).not.toContain('opacity-0');
    expect(image.getAttribute('decoding')).toBe('sync');
  });
});
