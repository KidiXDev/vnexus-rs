import { expect, test } from '@playwright/test';
import { installTauriMock, mockGames } from './mock-tauri';

test.beforeEach(async ({ page }) => {
  await installTauriMock(page);
  await page.goto('/');
});

test('library shell, paging controls, search, and shortcuts', async ({
  page
}) => {
  const transition = page.getByTestId('page-transition');
  await expect(page.locator('#root')).toHaveCSS('overflow', 'hidden');
  await expect(page.getByLabel('Frames per second')).toHaveText(/^\d+ FPS$/u);
  await expect(page.locator('#root')).toHaveCSS('border-radius', '12px');
  await expect(page.locator('#root')).toHaveCSS('border-top-width', '1px');
  await page.locator('#root').evaluate((root) =>
    root.classList.add('window-flush')
  );
  await expect(page.locator('#root')).toHaveCSS('border-top-width', '0px');
  await expect(page.locator('#root')).toHaveCSS('border-radius', '0px');
  await page.locator('#root').evaluate((root) =>
    root.classList.remove('window-flush')
  );
  await expect(transition).toHaveCSS('position', 'absolute');
  await expect(transition).toHaveCSS('z-index', '9999');
  expect(await transition.boundingBox()).toEqual(
    await page.locator('main').boundingBox()
  );
  await expect(
    page.getByRole('heading', { name: 'Your Visual Novel Library' })
  ).toBeVisible();
  await expect(
    page.getByRole('navigation', { name: 'Main navigation' })
  ).toBeVisible();
  await expect(page.locator('.game-card')).toHaveCount(mockGames.length);
  await expect(
    page.getByText(`${mockGames.length} of ${mockGames.length} games`, {
      exact: true
    })
  ).toBeVisible();

  await page.keyboard.press('Control+l');
  await expect(page.locator('.game-list-row')).toHaveCount(mockGames.length);
  const rowBoxes = await page.locator('.game-list-row').evaluateAll((rows) =>
    rows.map((row) => {
      const box = row.getBoundingClientRect();
      return { top: box.top, bottom: box.bottom, height: box.height };
    })
  );
  expect(rowBoxes.every((box) => box.height === 128)).toBe(true);
  expect(
    rowBoxes.slice(1).every((box, index) => box.top >= rowBoxes[index].bottom)
  ).toBe(true);
  await page.keyboard.press('Control+g');
  await expect(page.locator('.game-card')).toHaveCount(mockGames.length);

  await page.keyboard.press('Equal');
  await expect(page.locator('.size-control output')).toHaveText('160px');
  await page.keyboard.press('Digit0');
  await expect(page.locator('.size-control output')).toHaveText('150px');

  await page.keyboard.press('/');
  const search = page.getByLabel('Search library');
  await expect(search).toBeFocused();
  await search.fill('Moonlit');
  await expect(
    page.getByText(new RegExp(`^1 of ${mockGames.length} games`, 'u'))
  ).toBeVisible();
  await search.press('Escape');
  await expect(search).toHaveValue('');
});

test('adds a VNDB-linked metadata-only game and opens details', async ({
  page
}) => {
  await page.getByRole('button', { name: 'Add Game' }).click();
  await expect(
    page.getByRole('heading', { name: 'Add New Game' })
  ).toBeVisible();
  await page.getByRole('button', { name: 'Find on VNDB' }).click();
  await page.getByPlaceholder('Search for visual novels...').fill('Mock VNDB');
  await page.getByRole('button', { name: 'Search VNDB' }).click();
  await page.getByRole('button', { name: /Mock VNDB Novel/u }).click();
  await page
    .getByRole('alertdialog')
    .getByRole('button', { name: 'Yes' })
    .click();

  const title = page.getByLabel('Title *');
  await expect(title).toHaveValue('Mock VNDB Novel');
  await expect(title).toBeDisabled();
  await expect(page.getByLabel('Developer')).toHaveValue(
    'Studio One, Studio Two'
  );
  await expect(page.getByPlaceholder('Unlinked')).toHaveValue('v999');

  await page.getByRole('button', { name: 'Save game' }).click();
  await expect(
    page.getByRole('heading', { name: 'Mock VNDB Novel' })
  ).toBeVisible();
  await expect(
    page.getByRole('button', { name: 'Locate executable' })
  ).toBeVisible();
  await expect(page.getByRole('tab', { name: 'Screenshots' })).toBeVisible();
  const indicator = page.getByTestId('tab-indicator');
  expect(
    await indicator.evaluate((element) =>
      getComputedStyle(element).transitionProperty.split(', ')
    )
  ).toContain('transform');
  const initialTranslate = await indicator.evaluate(
    (element) => getComputedStyle(element).translate
  );
  await page.getByRole('tab', { name: 'Screenshots' }).click();
  await expect(indicator).not.toHaveCSS('translate', initialTranslate);
});

test('keeps first-time lazy routes covered until ready', async ({ page }) => {
  let release: (() => void) | undefined;
  await page.route('**/src/pages/settings/SettingsPage.tsx*', async (route) => {
    await new Promise<void>((resolve) => {
      release = resolve;
    });
    await route.continue();
  });

  await page.getByRole('button', { name: 'Settings' }).click();
  await expect.poll(() => Boolean(release)).toBe(true);
  const transition = page.getByTestId('page-transition');
  await expect(transition).toHaveCSS('opacity', '1');
  await page.waitForTimeout(400);
  await expect(transition).toHaveCSS('opacity', '1');
  const pageReadyWhenRevealed = transition.evaluate(
    (cover) =>
      new Promise<boolean>((resolve) => {
        new MutationObserver((_, observer) => {
          if (!cover.classList.contains('opacity-0')) return;
          observer.disconnect();
          resolve(
            document.querySelector('main h1')?.textContent === 'Settings'
          );
        }).observe(cover, { attributeFilter: ['class'] });
      })
  );
  release?.();
  expect(await pageReadyWhenRevealed).toBe(true);
  await expect(page.getByRole('heading', { name: 'Settings' })).toBeVisible();
  await expect(transition).toHaveCSS('opacity', '0');
});

test('retained routes match the visual contract', async ({ page }) => {
  await page
    .getByLabel('Frames per second')
    .evaluate((counter) => counter.setAttribute('hidden', ''));
  await expect(page).toHaveScreenshot('library-grid.png', {
    animations: 'disabled',
    maxDiffPixels: 10
  });

  await page.getByRole('button', { name: 'Open Moonlit Promise' }).click();
  await expect(
    page.getByRole('heading', { name: 'Moonlit Promise' })
  ).toBeVisible();
  await expect(page).toHaveScreenshot('game-detail.png', {
    animations: 'disabled'
  });

  await page.getByRole('button', { name: 'Add Game' }).click();
  await expect(
    page.getByRole('heading', { name: 'Add New Game' })
  ).toBeVisible();
  await expect(page).toHaveScreenshot('add-game.png', {
    animations: 'disabled'
  });

  await page.getByRole('button', { name: 'Settings' }).click();
  await expect(page.getByRole('heading', { name: 'Settings' })).toBeVisible();
  await page.mouse.move(500, 100);
  await expect(page).toHaveScreenshot('settings.png', {
    animations: 'disabled'
  });
});
