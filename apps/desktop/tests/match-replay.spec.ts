import { expect, test, type Page } from '@playwright/test';

// FOO-49: the match unfolds between two interventions. After a result, the
// clock passes through intermediate minutes, then "Passer" / Escape shows the
// next intervention at once. Live statistics are read from the engine view.

async function idle(page: Page) {
  await page.evaluate(
    () => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(() => r(null)))),
  );
  await page.waitForFunction(() => document.body.dataset.busy !== 'true');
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

/** Plays interventions until a replay starts after a result; returns once it is on screen. */
async function reachReplay(page: Page): Promise<void> {
  for (let i = 0; i < 80; i++) {
    if (await page.getByTestId('replay').isVisible()) return;
    const cont = page.getByTestId('result-continue');
    if (await cont.isVisible()) {
      await cont.click();
      await idle(page);
      continue;
    }
    const inter = page.getByTestId('intervention');
    if (await inter.isVisible()) {
      await inter.locator('[data-testid^="action-"]').first().click();
      await idle(page);
      const qte = page.locator('[data-testid^="qte-"]');
      if (await qte.isVisible({ timeout: 2000 }).catch(() => false)) {
        const run = page.getByRole('button', { name: /exécuter|execute/i });
        if (await run.isVisible().catch(() => false)) await run.click();
        await expect(qte).toBeHidden({ timeout: 15_000 });
        await idle(page);
      }
      continue;
    }
    await page
      .locator('[data-testid="replay"], [data-testid="result-continue"], [data-testid="intervention"]')
      .first()
      .waitFor({ timeout: 30_000 });
  }
  throw new Error('no replay started');
}

test('the match unfolds between interventions and can be skipped', async ({ page }) => {
  test.setTimeout(240_000);
  await page.goto('/');
  await page.getByTestId('new-career').click();
  await page.getByTestId('first-name').fill('Nora');
  await page.getByTestId('last-name').fill('Benali');
  await page.getByTestId('seed').fill('4242');
  await page.getByTestId('start-career').click();
  // Slow replay: it would last several seconds, so only Escape / "Passer" can end it right away.
  await page.getByTestId('nav-settings').click();
  await page.getByTestId('replay-speed').selectOption('slow');
  await page.getByTestId('nav-hub').click();
  await resolveEvents(page);
  for (let i = 0; i < 8 && !(await page.getByTestId('kickoff').isVisible()); i++) {
    await resolveEvents(page);
    await page.getByTestId('advance-week').click();
    await idle(page);
  }
  await page.getByTestId('kickoff').click();
  await idle(page);

  // Live statistics are shown at the top of the feed, read from the engine view.
  await expect(page.getByTestId('live-stats')).toBeVisible();
  await expect(page.getByTestId('stat-possession-home')).toHaveText(/^\d+ %$/);

  // Record the clock minutes the replay goes through.
  await page.evaluate(() => {
    const w = window as unknown as { __minutes: number[] };
    w.__minutes = [];
    new MutationObserver(() => {
      const el = document.querySelector('[data-testid="replay-clock"]');
      const v = Number(el?.getAttribute('data-minute'));
      if (el && w.__minutes.at(-1) !== v) w.__minutes.push(v);
    }).observe(document.body, { subtree: true, attributes: true, childList: true, characterData: true });
  });
  await reachReplay(page);
  await expect(page.getByTestId('skip-replay')).toBeFocused();
  await expect
    .poll(() => page.evaluate(() => (window as unknown as { __minutes: number[] }).__minutes.length), {
      timeout: 10_000,
    })
    .toBeGreaterThan(1);
  const minutes = await page.evaluate(() => (window as unknown as { __minutes: number[] }).__minutes);
  expect(new Set(minutes).size).toBeGreaterThan(1);
  expect([...minutes].sort((a, b) => a - b)).toEqual(minutes);

  // Escape shows the next step at once.
  const nextStep = page.locator(
    '[data-testid="intervention"], [data-testid="result-continue"], [data-testid="see-report"]',
  );
  await page.keyboard.press('Escape');
  await expect(page.getByTestId('replay')).toBeHidden({ timeout: 1000 });
  await expect(nextStep.first()).toBeVisible({ timeout: 15_000 });

  // The "Skip" button does the same for the next replay.
  await reachReplay(page);
  await page.getByTestId('skip-replay').click();
  await expect(page.getByTestId('replay')).toBeHidden({ timeout: 1000 });
  await expect(nextStep.first()).toBeVisible({ timeout: 15_000 });
});
