// @vitest-environment jsdom
import { renderHook } from '@testing-library/react';
import { toast } from 'sonner';
import { expect, it, vi } from 'vitest';

const { listen } = vi.hoisted(() => ({
  listen: vi.fn(() => Promise.resolve(() => {}))
}));
vi.mock('@tauri-apps/api/event', () => ({ listen }));

import { useScreenshotNotifications } from './use-screenshot-notifications';

it('shows why a screenshot failed', () => {
  const error = vi.spyOn(toast, 'error').mockReturnValue('');
  renderHook(() => useScreenshotNotifications());

  const [event, handler] = listen.mock.calls[0] as unknown as [
    string,
    (event: { payload: { code: string; message: string } }) => void
  ];
  expect(event).toBe('screenshot-failed');
  handler({ payload: { code: 'minimized', message: 'The game is minimized' } });
  expect(error).toHaveBeenCalledWith('The game is minimized');
});
