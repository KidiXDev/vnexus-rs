import { invoke } from '@tauri-apps/api/core';

const LEVELS = { warn: 4, error: 5 } as const;
const MAX_MESSAGE_LENGTH = 4_000;

export function describeError(value: unknown): string {
  if (value instanceof Error) {
    const code = (value as { code?: unknown }).code;
    return typeof code === 'string'
      ? `[${code}] ${value.message}`
      : (value.stack ?? `${value.name}: ${value.message}`);
  }
  if (typeof value === 'string') return value;
  try {
    return JSON.stringify(value) ?? String(value);
  } catch {
    return String(value);
  }
}

export function logToFile(
  level: keyof typeof LEVELS,
  context: string,
  detail?: unknown
) {
  const message =
    detail === undefined ? context : `${context}: ${describeError(detail)}`;
  invoke('plugin:log|log', {
    level: LEVELS[level],
    message: message.slice(0, MAX_MESSAGE_LENGTH),
    location: globalThis.location?.hash.slice(1) || '/'
  }).catch(() => {});
}

export function installErrorLogging() {
  window.addEventListener('error', (event) =>
    logToFile('error', 'Uncaught error', event.error ?? event.message)
  );
  window.addEventListener('unhandledrejection', (event) =>
    logToFile('error', 'Unhandled promise rejection', event.reason)
  );
}
