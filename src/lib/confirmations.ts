import type { ConfirmOptions } from '@/components/ConfirmProvider';

export function deleteGameConfirmation(
  title: string,
  action: () => Promise<unknown>
): ConfirmOptions {
  return {
    title: 'Delete Game',
    description: `Remove “${title}” and its managed cover files? The installed game will not be deleted.`,
    action
  };
}
