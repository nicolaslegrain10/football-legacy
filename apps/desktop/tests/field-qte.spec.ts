import { expect, test, type Page } from '@playwright/test';

// FOO-7: the three field-player gesture QTEs (dribble, pass, control) are
// staged in a real match against the real engine and resolve from raw inputs.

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

const FAMILIES = [
  { action: 'dribble', kind: 'dribble' },
  { action: 'through_ball', kind: 'pass' },
  { action: 'keep_ball', kind: 'control' },
] as const;

/** Plays the gesture with the keyboard, like a player would. */
async function play(page: Page, kind: (typeof FAMILIES)[number]['kind']) {
  switch (kind) {
    case 'dribble':
      // Wait for the defender to commit, then escape upwards.
      await page.waitForTimeout(900);
      await page.keyboard.press('ArrowUp');
      break;
    case 'pass':
      // Lead the runner, then hold to set the pace and release.
      await page.keyboard.down('ArrowRight');
      await page.waitForTimeout(300);
      await page.keyboard.up('ArrowRight');
      await page.keyboard.down('Space');
      await page.waitForTimeout(600);
      await page.keyboard.up('Space');
      break;
    case 'control':
      // Touch as the ball arrives, cushion it and turn downwards.
      await page.waitForTimeout(900);
      await page.keyboard.down('ArrowDown');
      await page.keyboard.down('Space');
      await page.waitForTimeout(350);
      await page.keyboard.up('Space');
      await page.keyboard.up('ArrowDown');
      break;
  }
}

test('dribble, pass and control QTEs are staged and resolved in a match', async ({ page }) => {
  test.setTimeout(240_000);
  await page.goto('/');
  await page.getByTestId('new-career').click();
  await page.getByTestId('first-name').fill('Nora');
  await page.getByTestId('last-name').fill('Benali');
  await page.getByTestId('seed').fill('4242');
  await page.getByTestId('start-career').click();
  await resolveEvents(page);

  const seen = new Set<string>();
  for (let match = 0; match < 4 && seen.size < FAMILIES.length; match++) {
    for (let i = 0; i < 8 && !(await page.getByTestId('kickoff').isVisible()); i++) {
      await resolveEvents(page);
      await page.getByTestId('advance-week').click();
      await idle(page);
    }
    await expect(page.getByTestId('kickoff')).toBeVisible();
    await page.getByTestId('kickoff').click();
    await idle(page);

    for (let i = 0; i < 60; i++) {
      if (await page.getByTestId('see-report').isVisible()) break;
      const cont = page.getByTestId('result-continue');
      if (await cont.isVisible()) {
        const label = await cont.innerText();
        await cont.click();
        await idle(page);
        if (/résumé|report/i.test(label)) break;
        continue;
      }
      const inter = page.getByTestId('intervention');
      if (await inter.isVisible()) {
        // Prefer a gesture family not yet seen, then any gesture, then anything.
        const candidates = [
          ...FAMILIES.filter((f) => !seen.has(f.kind)),
          ...FAMILIES.filter((f) => seen.has(f.kind)),
        ];
        let family: (typeof FAMILIES)[number] | null = null;
        for (const f of candidates) {
          if (await inter.getByTestId(`action-${f.action}`).isVisible()) {
            family = f;
            break;
          }
        }
        if (family) await inter.getByTestId(`action-${family.action}`).click();
        else await inter.locator('[data-testid^="action-"]').first().click();
        await idle(page);
        const qte = page.locator('[data-testid^="qte-"]');
        if (await qte.isVisible({ timeout: 2000 }).catch(() => false)) {
          if (family) {
            await expect(page.getByTestId(`qte-${family.kind}`)).toBeVisible();
            // The scene is drawn (players and ball live in the canvas).
            await expect(page.locator('.qte-host canvas')).toBeVisible();
            await play(page, family.kind);
            seen.add(family.kind);
          } else {
            await page.getByRole('button', { name: /exécuter|execute/i }).click();
          }
          await expect(qte).toBeHidden({ timeout: 15_000 });
          await idle(page);
        }
        continue;
      }
      await page.waitForTimeout(200);
    }
    if (await page.getByTestId('see-report').isVisible()) await page.getByTestId('see-report').click();
    await expect(page.getByTestId('finish-match')).toBeVisible();
    await page.getByTestId('finish-match').click();
    await idle(page);
  }
  expect([...seen].sort()).toEqual(['control', 'dribble', 'pass']);
});
