import { expect, test } from '@playwright/test';
import { installTauriMock, makeMockGames } from './mock-tauri';

declare global {
  interface Window {
    vnexusTestStats: { listCalls: number };
    vnexusEmitSession: (payload: unknown) => void;
  }
}

const GAME_COUNT = 10_000;
const PAGE_COUNT = Math.ceil(GAME_COUNT / 60);

test.beforeEach(async ({ page }) => {
  await installTauriMock(page, makeMockGames(GAME_COUNT));
  await page.goto('/');
});

test('virtualizes and incrementally pages a 10,000-game library', async ({
  page
}) => {
  test.setTimeout(120_000);
  await expect(
    page.getByText(`${GAME_COUNT} of ${GAME_COUNT} games`, { exact: true })
  ).toBeVisible();

  const scroller = page.locator('.custom-scrollbar');
  await expect(scroller).toBeVisible();
  await expect(scroller.locator('[data-index="0"]')).toHaveCSS(
    'transform',
    /matrix/u
  );
  await expect(scroller.locator(':scope > div')).not.toHaveCSS('height', '0px');
  await page.keyboard.press('Control+l');
  await expect(page.locator('.game-list-row').first()).toBeVisible();
  await expect(scroller.locator('[data-index="0"]')).toHaveCSS(
    'transform',
    /matrix/u
  );
  await page.keyboard.press('Control+g');
  await expect(page.locator('.game-card').first()).toBeVisible();
  let calls = await page.evaluate(() => window.vnexusTestStats.listCalls);

  while (calls < PAGE_COUNT) {
    await scroller.evaluate((element) => {
      element.scrollTop = element.scrollHeight;
    });
    await expect
      .poll(() => page.evaluate(() => window.vnexusTestStats.listCalls), {
        timeout: 2_000
      })
      .toBeGreaterThan(calls);
    calls = await page.evaluate(() => window.vnexusTestStats.listCalls);
    expect(await page.locator('.game-card').count()).toBeLessThanOrEqual(120);
  }

  await scroller.evaluate((element) => {
    element.scrollTop = 0;
  });
  await expect(
    page.getByRole('button', { name: 'Open Visual Novel 00000' })
  ).toBeVisible();
  expect(await page.locator('.game-card').count()).toBeLessThanOrEqual(120);
  await page.waitForTimeout(250);

  const beforeCheckpoint = await page.evaluate(
    () => window.vnexusTestStats.listCalls
  );
  await page.evaluate(() => {
    window.vnexusEmitSession({
      type: 'started',
      running: {
        gameId: 'game-00000',
        title: 'Visual Novel 00000',
        pid: 123,
        startedAt: 1_760_000_000,
        totalPlaytimeSeconds: 0
      }
    });
    window.vnexusEmitSession({
      type: 'checkpoint',
      gameId: 'game-00000',
      sessionSeconds: 3_600,
      totalPlaytimeSeconds: 3_600,
      lastPlayedAt: 1_760_003_600
    });
  });
  await page.waitForTimeout(50);
  expect(await page.evaluate(() => window.vnexusTestStats.listCalls)).toBe(
    beforeCheckpoint
  );
  await page.getByRole('button', { name: 'Open Visual Novel 00000' }).hover();
  await expect(page.getByText('1h', { exact: true })).toBeVisible();

  await page.evaluate(() => {
    window.vnexusEmitSession({
      type: 'stopped',
      gameId: 'game-00000',
      sessionSeconds: 3_601,
      totalPlaytimeSeconds: 3_601,
      lastPlayedAt: 1_760_003_601,
      reason: 'exited'
    });
  });
  await page.waitForTimeout(500);
  expect(await page.evaluate(() => window.vnexusTestStats.listCalls)).toBeLessThanOrEqual(
    beforeCheckpoint + 1
  );

  const started = Date.now();
  await page.getByLabel('Search library').fill('Visual Novel 09999');
  await expect(
    page.getByText(new RegExp(`^1 of ${GAME_COUNT} games`, 'u'))
  ).toBeVisible();
  expect(Date.now() - started).toBeLessThan(1_000);
  expect(await page.locator('.game-card').count()).toBe(1);
});
