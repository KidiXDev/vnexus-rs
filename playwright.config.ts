import { defineConfig } from '@playwright/test';

export default defineConfig({
  workers: 2,
  testDir: 'tests/e2e',
  fullyParallel: true,
  timeout: 20_000,
  expect: { timeout: 5_000 },
  use: {
    baseURL: 'http://127.0.0.1:1420',
    reducedMotion: 'reduce',
    screenshot: 'only-on-failure',
    trace: 'retain-on-failure'
  },
  projects: [
    { name: 'desktop', use: { viewport: { width: 1280, height: 720 } } },
    { name: 'minimum', use: { viewport: { width: 1067, height: 600 } } }
  ],
  webServer: {
    command: 'bun run dev -- --host 127.0.0.1',
    url: 'http://127.0.0.1:1420',
    reuseExistingServer: true
  }
});
