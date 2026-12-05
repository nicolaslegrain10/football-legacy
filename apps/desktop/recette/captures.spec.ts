import { expect, test, type Page } from '@playwright/test';

// Acceptance captures (FOO-14): walks the main screens and saves one screenshot per
// screen into RECETTE_DIR. Run with `pnpm --filter @fl/desktop recette:captures`
// (or tools/recette.sh). Not part of `pnpm e2e`.
const dir = process.env.RECETTE_DIR ?? '../../target/recette/captures';

async function idle(page: Page) {
  await page.waitForFunction(() => document.body.dataset.busy !== 'true');
}

async function shot(page: Page, name: string) {
  await page.screenshot({ path: `${dir}/${name}.png`, fullPage: true });
}

test('capture the main screens', async ({ page }) => {
  test.setTimeout(180_000);
  await page.goto('/');
  await expect(page.getByTestId('new-career')).toBeVisible();
  await shot(page, '01-title');
  await page.getByTestId('new-career').click();
  await expect(page.getByTestId('first-name')).toBeVisible();
  await shot(page, '02-create');
  await page.getByTestId('first-name').fill('Lina');
  await page.getByTestId('last-name').fill('Morel');
  await page.getByTestId('seed').fill('7');
  await page.getByTestId('start-career').click();
  await idle(page);
  await expect(page.getByTestId('event-choices')).toBeVisible();
  await shot(page, '03-event');
  await page.getByTestId('event-choices').locator('button:not([disabled])').first().click();
  await idle(page);
  await expect(page.getByTestId('squad-status')).toBeVisible();
  await shot(page, '04-hub');
  const tabs = ['player', 'club', 'contract', 'life', 'league', 'journal', 'saves', 'settings'];
  for (const [i, tab] of tabs.entries()) {
    await page.getByTestId(`nav-${tab}`).click();
    await idle(page);
    // The tab is the current one and its page has rendered a heading.
    await expect(page.getByTestId(`nav-${tab}`)).toHaveAttribute('aria-current', 'page');
    await expect(page.locator('h1').first()).toBeVisible();
    await shot(page, `${String(5 + i).padStart(2, '0')}-${tab}`);
  }
  await page.getByTestId('nav-hub').click();
  for (let i = 0; i < 6 && !(await page.getByTestId('kickoff').isVisible()); i++) {
    const choices = page.getByTestId('event-choices');
    if (await choices.isVisible()) {
      await choices.locator('button:not([disabled])').first().click();
    } else {
      await page.getByTestId('advance-week').click();
    }
    await idle(page);
  }
  await expect(page.getByTestId('kickoff')).toBeVisible();
  await shot(page, '13-pre-match');
  await page.getByTestId('kickoff').click();
  await idle(page);
  await expect(page.getByTestId('score')).toBeVisible();
  await shot(page, '14-match');
});
