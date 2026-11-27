// @vitest-environment jsdom

import { act, renderHook } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { useModal } from './use-modal';

describe('useModal', () => {
  it('retains modal data until the close animation completes', () => {
    const { result } = renderHook(() => useModal<string>());

    act(() => result.current.show('image'));
    act(() => result.current.close());
    expect(result.current.data).toBe('image');

    act(() => result.current.dialogProps.onOpenChangeComplete(false));
    expect(result.current.data).toBeNull();
  });
});
