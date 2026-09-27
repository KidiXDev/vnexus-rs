export function formatPlaytime(totalSeconds: number): string {
  if (!Number.isFinite(totalSeconds) || totalSeconds <= 0)
    return 'Never played';
  const hours = Math.floor(totalSeconds / 3600);
  const minutes = Math.floor((totalSeconds % 3600) / 60);
  if (!hours) return `${Math.max(1, minutes)}m`;
  return minutes ? `${hours}h ${minutes}m` : `${hours}h`;
}

export function formatSessionDuration(totalSeconds: number): string {
  const seconds = Math.max(0, Math.floor(totalSeconds));
  const hours = Math.floor(seconds / 3600);
  const minutes = String(Math.floor((seconds % 3600) / 60));
  const rest = String(seconds % 60).padStart(2, '0');
  return hours
    ? `${hours}:${minutes.padStart(2, '0')}:${rest}`
    : `${minutes}:${rest}`;
}

export function formatDate(
  timestamp: number | null,
  now = new Date()
): string {
  if (!timestamp) return 'Never';
  const milliseconds =
    timestamp < 10_000_000_000 ? timestamp * 1000 : timestamp;
  const date = new Date(milliseconds);
  const yesterday = new Date(now);
  yesterday.setDate(now.getDate() - 1);
  if (date.toDateString() === now.toDateString()) return 'Today';
  if (date.toDateString() === yesterday.toDateString()) return 'Yesterday';
  return `${date.getDate()} ${months[date.getMonth()]}, ${date.getFullYear()}`;
}

const months = [
  'Jan',
  'Feb',
  'Mar',
  'Apr',
  'May',
  'Jun',
  'Jul',
  'Aug',
  'Sep',
  'Oct',
  'Nov',
  'Dec'
] as const;

export function formatReleaseDate(value: string | null): string {
  if (!value) return 'Unknown';
  const match = /^(\d{4})(?:-(\d{2})(?:-(\d{2}))?)?$/u.exec(value);
  if (!match) return value;
  const month = match[2] ? Number(match[2]) : null;
  const day = match[3] ? Number(match[3]) : null;
  if (month === null) return match[1];
  if (month < 1 || month > 12) return value;
  if (day === null) return `${months[month - 1]}, ${match[1]}`;
  if (day < 1 || day > 31) return value;
  return `${day} ${months[month - 1]}, ${match[1]}`;
}

export function formatBytes(bytes: number | null): string {
  if (bytes === null) return 'Unknown';
  if (bytes < 1024) return `${bytes} B`;
  const units = ['KB', 'MB', 'GB', 'TB'];
  let value = bytes / 1024;
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024;
    unit += 1;
  }
  return `${value.toFixed(value >= 10 ? 1 : 2)} ${units[unit]}`;
}

export function dateInputValue(value: string | null): string {
  return value?.match(/^\d{4}-\d{2}-\d{2}/u)?.[0] ?? '';
}
