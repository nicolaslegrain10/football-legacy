import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';

async function idle(page: Page) {
  await page.waitForFunction(() => document.body.dataset.busy !== 'true');
  // Let the finite entry animations (e.g. the match feed fade-in, 260 ms) end:
  // axe would otherwise measure a half-transparent text (FOO-8, CI e2e).
  await page.evaluate(() =>
    Promise.all(
      document
        .getAnimations()
        .filter((a) => a.effect?.getComputedTiming().iterations !== Infinity)
        .map((a) => a.finished.catch(() => undefined)),
    ),
  );
  await page.waitForTimeout(100);
}

/** Runs axe (WCAG 2.1 A and AA) on the current page; returns readable violations. */
async function audit(page: Page, name: string) {
  // Let entry animations (e.g. the newest feed line fading in) finish: axe
  // would otherwise measure the contrast of a half-transparent element.
  await page.waitForFunction(() =>
    document
      .getAnimations()
      .every((x) => x.playState !== 'running' || x.effect?.getComputedTiming().iterations === Infinity),
  );
  const r = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa']).analyze();
  return r.violations.map(
    (v) =>
      `${name}: ${v.id} (${v.impact}) ${v.nodes.length}× — ${v.nodes
        .map((n) => `${n.target.join(' ')} ${n.any[0]?.message ?? ''}`)
        .join(' | ')}`,
  );
}

test('main screens have no WCAG 2.1 AA violations', async ({ page }) => {
  test.setTimeout(120_000);
  const problems: string[] = [];
  await page.goto('/');
  problems.push(...(await audit(page, 'title')));
  await page.getByTestId('new-career').click();
  problems.push(...(await audit(page, 'create')));
  await page.getByTestId('first-name').fill('Lina');
  await page.getByTestId('last-name').fill('Morel');
  await page.getByTestId('seed').fill('31');
  await page.getByTestId('start-career').click();
  await idle(page);
  problems.push(...(await audit(page, 'event dialog')));
  await page.getByTestId('event-choices').locator('button:not([disabled])').first().click();
  await idle(page);
  problems.push(...(await audit(page, 'hub')));
  for (const tab of ['player', 'club', 'contract', 'life', 'league', 'journal', 'saves', 'settings']) {
    await page.getByTestId(`nav-${tab}`).click();
    await idle(page);
    problems.push(...(await audit(page, tab)));
  }
  await page.getByTestId('nav-hub').click();
  for (let i = 0; i < 6 && !(await page.getByTestId('kickoff').isVisible()); i++) {
    const choices = page.getByTestId('event-choices');
    if (await choices.isVisible()) {
      await choices.locator('button:not([disabled])').first().click();
      await idle(page);
      continue;
    }
    await page.getByTestId('advance-week').click();
    await idle(page);
  }
  problems.push(...(await audit(page, 'pre-match')));
  await page.getByTestId('kickoff').click();
  await idle(page);
  problems.push(...(await audit(page, 'match')));
  expect(problems, problems.join('\n')).toEqual([]);
});

test('high contrast and large text stay accessible', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Paramètres' }).click();
  await page.getByTestId('high-contrast').check();
  await page.getByTestId('text-size').selectOption('1.3');
  await expect(page.locator('html')).toHaveClass(/high-contrast/);
  expect(await page.evaluate(() => document.documentElement.style.fontSize)).toBe('21px');
  const problems = await audit(page, 'settings (high contrast)');
  await page.getByRole('button', { name: 'Retour' }).click();
  await page.getByTestId('new-career').click();
  problems.push(...(await audit(page, 'create (high contrast)')));
  expect(problems, problems.join('\n')).toEqual([]);
});
