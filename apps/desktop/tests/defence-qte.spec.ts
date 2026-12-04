import { expect, test, type Page } from '@playwright/test';

// FOO-8: defensive and goalkeeper gesture QTEs are staged in a real match
// against the real engine, played with the keyboard and resolved from raw
// measurements.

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

type Gesture = { action: string; kind: string };

const DEFENDER: Gesture[] = [
  { action: 'standing_tackle', kind: 'tackle' },
  { action: 'sliding_tackle', kind: 'tackle' },
  { action: 'intercept', kind: 'intercept' },
  { action: 'clear_header', kind: 'aerial' },
];
const KEEPER: Gesture[] = [
  { action: 'dive', kind: 'save' },
  { action: 'rush_out', kind: 'rush_out' },
  { action: 'quick_throw', kind: 'distribution' },
  { action: 'long_kick', kind: 'distribution' },
];

/** Plays the gesture with the keyboard, like a player would. */
async function play(page: Page, kind: string) {
  switch (kind) {
    case 'tackle':
      await page.waitForTimeout(900);
      await page.keyboard.press('ArrowUp');
      break;
    case 'intercept':
      // Wait for the pass, then step into the lane (resolves when the ball crosses).
      await page.waitForTimeout(800);
      await page.keyboard.down('ArrowDown');
      await page.waitForTimeout(300);
      await page.keyboard.up('ArrowDown');
      break;
    case 'aerial':
      await page.keyboard.down('ArrowLeft');
      await page.waitForTimeout(200);
      await page.keyboard.up('ArrowLeft');
      await page.waitForTimeout(900);
      await page.keyboard.press('Space');
      break;
    case 'save':
      await page.waitForTimeout(1100);
      await page.keyboard.down('ArrowLeft');
      await page.waitForTimeout(150);
      await page.keyboard.up('ArrowLeft');
      await page.keyboard.press('Space');
      break;
    case 'rush_out':
      await page.waitForTimeout(1000);
      await page.keyboard.press('Space');
      break;
    case 'distribution':
      await page.keyboard.press('ArrowRight');
      await page.keyboard.down('Space');
      await page.waitForTimeout(600);
      await page.keyboard.up('Space');
      break;
  }
}

async function career(page: Page, position: 'cb' | 'gk', gestures: Gesture[]): Promise<Set<string>> {
  await page.goto('/');
  await page.getByTestId('new-career').click();
  await page.getByTestId('first-name').fill('Inès');
  await page.getByTestId('last-name').fill(position === 'cb' ? 'Duval' : 'Garnier');
  // First select listing every position: the main position.
  await page.locator('select:has(option[value="gk"])').first().selectOption(position);
  await page.getByTestId('seed').fill('4242');
  await page.getByTestId('start-career').click();
  await resolveEvents(page);

  const seen = new Set<string>();
  for (let match = 0; match < 4 && seen.size < 2; match++) {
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
        // Prefer a gesture not yet seen, then any gesture, then anything.
        const ordered = [
          ...gestures.filter((g) => !seen.has(g.kind)),
          ...gestures.filter((g) => seen.has(g.kind)),
        ];
        let gesture: Gesture | null = null;
        for (const g of ordered) {
          if (await inter.getByTestId(`action-${g.action}`).isVisible()) {
            gesture = g;
            break;
          }
        }
        if (gesture) await inter.getByTestId(`action-${gesture.action}`).click();
        else await inter.locator('[data-testid^="action-"]').first().click();
        await idle(page);
        const qte = page.locator('[data-testid^="qte-"]');
        if (await qte.isVisible({ timeout: 2000 }).catch(() => false)) {
          if (gesture) {
            await expect(page.getByTestId(`qte-${gesture.kind}`)).toBeVisible();
            await expect(page.locator('.qte-host canvas')).toBeVisible();
            await play(page, gesture.kind);
            seen.add(gesture.kind);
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
  return seen;
}

test('a defender plays tackle, interception or aerial gestures in a match', async ({ page }) => {
  test.setTimeout(240_000);
  const seen = await career(page, 'cb', DEFENDER);
  expect(seen.size).toBeGreaterThan(0);
});

test('a goalkeeper plays save, rush-out or distribution gestures in a match', async ({ page }) => {
  test.setTimeout(240_000);
  const seen = await career(page, 'gk', KEEPER);
  expect(seen.size).toBeGreaterThan(0);
});
