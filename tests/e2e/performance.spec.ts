import { expect, test } from '@playwright/test';
import { installTauriMock, makeMockGames } from './mock-tauri';

declare global {
  interface Window {
    vnexusTestStats: { listCalls: number };
  }
}

const GAME_COUNT = 5_000;
const PAGE_COUNT = Math.ceil(GAME_COUNT / 60);

test.beforeEach(async ({ page }) => {
  await installTauriMock(page, makeMockGames(GAME_COUNT));
  await page.goto('/');
});

test('virtualizes and incrementally pages a 5,000-game library', async ({
  page
}) => {
  test.setTimeout(60_000);
  await expect(
    page.getByText(`${GAME_COUNT} of ${GAME_COUNT} games`, { exact: true })
  ).toBeVisible();

  const scroller = page.locator('.custom-scrollbar');
  await expect(scroller).toBeVisible();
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

  const started = Date.now();
  await page.getByLabel('Search library').fill('Visual Novel 04999');
  await expect(
    page.getByText(new RegExp(`^1 of ${GAME_COUNT} games`, 'u'))
  ).toBeVisible();
  expect(Date.now() - started).toBeLessThan(1_000);
  expect(await page.locator('.game-card').count()).toBe(1);
});
