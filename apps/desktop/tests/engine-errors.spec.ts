import { expect, test, type Page } from '@playwright/test';

// FOO-32: engine loss, persistent error toasts and the waiting indicator,
// against the real engine with /api/command cut, faked or slowed by page.route.

async function idle(page: Page) {
  await page.waitForFunction(() => document.body.dataset.busy !== 'true');
  await page.waitForTimeout(50);
}

async function resolveEvents(page: Page) {
  await idle(page);
  for (let i = 0; i < 3; i++) {
    const choices = page.getByTestId('event-choices');
    if (!(await choices.isVisible())) return;
    await choices.locator('button:not([disabled])').first().click();
    await idle(page);
    await expect(choices).toBeHidden();
  }
}

async function startCareer(page: Page, seed: string) {
  await page.goto('/');
  await page.getByTestId('new-career').click();
  await page.getByTestId('first-name').fill('Inès');
  await page.getByTestId('last-name').fill('Robert');
  await page.getByTestId('seed').fill(seed);
  await page.getByTestId('start-career').click();
  await resolveEvents(page);
  await expect(page.getByTestId('advance-week')).toBeEnabled();
}

test('engine lost during a career: persistent alert, then Retry once it is back', async ({ page }) => {
  await startCareer(page, '3201');
  const week = page.locator('.rail .date');
  const before = await week.innerText();

  await page.route('**/api/command', (route) => route.abort('connectionrefused'));
  await page.getByTestId('advance-week').click();
  const banner = page.getByTestId('engine-lost');
  await expect(banner).toBeVisible();
  await expect(banner).toHaveAttribute('role', 'alert');
  await expect(banner).toContainText('Le moteur ne répond plus');
  await expect(page.getByRole('button', { name: 'Réessayer' })).toBeVisible();
  await expect(page.getByRole('button', { name: 'Écran titre' })).toBeVisible();
  // RG1: Retry while the engine is still down keeps the alert.
  await page.getByTestId('engine-retry').click();
  await idle(page);
  await expect(banner).toBeVisible();
  await expect(week).toHaveText(before);

  await page.unroute('**/api/command');
  await page.getByTestId('engine-retry').click();
  await expect(banner).toBeHidden();
  // The view is live again: the week can be played.
  await page.getByTestId('advance-week').click();
  await idle(page);
  await expect(week).not.toHaveText(before);
});

test('"Title screen" from the alert leaves the career screens', async ({ page }) => {
  await startCareer(page, '3202');
  await page.route('**/api/command', (route) => route.abort('connectionrefused'));
  await page.getByTestId('advance-week').click();
  await page.getByTestId('engine-to-title').click();
  await expect(page.getByTestId('engine-lost')).toBeHidden();
  await expect(page.getByTestId('new-career')).toBeVisible();
  await page.unroute('**/api/command');
});

test('an error toast stays after 10 s and closes with the keyboard', async ({ page }) => {
  await startCareer(page, '3203');
  await page.route('**/api/command', (route) =>
    route.fulfill({
      status: 200,
      contentType: 'application/json',
      body: JSON.stringify({ ok: false, error: { code: 'save_corrupted', message: 'checksum' } }),
    }),
  );
  await page.getByTestId('advance-week').click();
  await page.unroute('**/api/command');
  const toast = page.getByTestId('toast-error');
  await expect(toast).toBeVisible();
  await expect(toast).toContainText('Sauvegarde endommagée');
  await page.waitForTimeout(10_500);
  await expect(toast).toBeVisible();

  const close = toast.getByRole('button', { name: 'Fermer' });
  await close.focus();
  await page.keyboard.press('Enter');
  await expect(toast).toBeHidden();
});

test('a command longer than 400 ms shows the waiting indicator and aria-busy', async ({ page }) => {
  await startCareer(page, '3204');
  await page.route('**/api/command', async (route) => {
    await new Promise((r) => setTimeout(r, 1500));
    await route.continue();
  });
  await page.getByTestId('advance-week').click();
  await expect(page.getByTestId('busy-indicator')).toBeVisible();
  await expect(page.locator('main#main')).toHaveAttribute('aria-busy', 'true');
  await idle(page);
  await expect(page.getByTestId('busy-indicator')).toBeHidden();
  await expect(page.locator('main#main')).not.toHaveAttribute('aria-busy', 'true');
  await page.unroute('**/api/command');
});
