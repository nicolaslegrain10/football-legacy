import { expect, test, type Page } from '@playwright/test';

// FOO-29: keyboard focus after each transition of the main flow (WCAG 2.4.3)
// and the status region (WCAG 4.1.3). RG1: the focus is never left on BODY.

async function idle(page: Page) {
  await page.waitForFunction(() => document.body.dataset.busy !== 'true');
  await page.waitForTimeout(100);
}

/** "TAG:data-testid" of the focused element. */
async function focused(page: Page): Promise<string> {
  return page.evaluate(() => {
    const a = document.activeElement;
    return a ? `${a.tagName}:${a.getAttribute('data-testid') ?? ''}` : 'NONE';
  });
}

async function expectFocusNotOnBody(page: Page, step: string) {
  const f = await focused(page);
  expect(f, `focus after ${step}`).not.toMatch(/^(BODY|HTML|NONE)/);
}

async function insideDialog(page: Page): Promise<boolean> {
  return page.evaluate(() => !!document.querySelector('[role="dialog"]')?.contains(document.activeElement));
}

/** Resolves the open event dialog with the keyboard; checks where the focus lands. */
async function resolveEventByKeyboard(page: Page) {
  expect(await insideDialog(page)).toBe(true);
  await page.keyboard.press('Enter');
  await idle(page);
  await expectFocusNotOnBody(page, 'event resolved');
}

test('the focus follows each transition of the main flow', async ({ page }) => {
  test.setTimeout(180_000);
  await page.goto('/');
  await page.getByTestId('new-career').click();
  await expectFocusNotOnBody(page, 'new career');
  await page.getByTestId('first-name').fill('Inès');
  await page.getByTestId('last-name').fill('Faure');
  await page.getByTestId('seed').fill('4242');
  await page.getByTestId('start-career').click();
  await idle(page);

  // Event dialog: 10 × Tab then 10 × Shift+Tab never leave the dialog.
  await expect(page.getByRole('dialog')).toBeVisible();
  for (let i = 0; i < 10; i++) {
    await page.keyboard.press('Tab');
    expect(await insideDialog(page), `Tab ${i + 1}`).toBe(true);
  }
  for (let i = 0; i < 10; i++) {
    await page.keyboard.press('Shift+Tab');
    expect(await insideDialog(page), `Shift+Tab ${i + 1}`).toBe(true);
  }
  // Escape does not close it: the choice is mandatory.
  await page.keyboard.press('Escape');
  await expect(page.getByRole('dialog')).toBeVisible();
  await page.getByTestId('event-choices').locator('button:not([disabled])').first().focus();
  await resolveEventByKeyboard(page);
  // The outcome of the event is focused and announced.
  expect(await focused(page)).toBe('DIV:event-outcome');
  await expect(page.getByTestId('status-region')).not.toHaveText('');

  // Week played with the keyboard: focus on the report title, progress announced.
  await page.getByTestId('advance-week').focus();
  await page.keyboard.press('Enter');
  await idle(page);
  await expect(page.getByTestId('status-region')).toContainText(/Semaine \d+ terminée/);
  if (await page.getByRole('dialog').isVisible()) {
    // An event of the week keeps the focus inside its dialog.
    await resolveEventByKeyboard(page);
  } else {
    expect(await focused(page)).toBe('H3:training-title');
    test.info().annotations.push({ type: 'report title focused', description: 'week 1' });
  }

  // Up to match week, always with the keyboard.
  for (let i = 0; i < 6 && !(await page.getByTestId('kickoff').isVisible()); i++) {
    if (await page.getByRole('dialog').isVisible()) {
      await resolveEventByKeyboard(page);
      continue;
    }
    await page.getByTestId('advance-week').focus();
    await page.keyboard.press('Enter');
    await idle(page);
    await expectFocusNotOnBody(page, `week ${i + 2}`);
    if (!(await page.getByRole('dialog').isVisible()) && !(await page.getByTestId('kickoff').isVisible()))
      expect(await focused(page)).toBe('H3:training-title');
  }
  await expect(page.getByTestId('kickoff')).toBeVisible();
  expect(await focused(page)).toBe('BUTTON:kickoff');
  await page.keyboard.press('Enter');
  await idle(page);
  await expectFocusNotOnBody(page, 'kick-off');

  // Match: first choice on each intervention, QTE area during a QTE, and
  // "Continue" on a result, including a QTE left to time out.
  let interventions = 0;
  let timedOut = 0;
  for (let i = 0; i < 60; i++) {
    if (await page.getByTestId('see-report').isVisible()) break;
    const cont = page.getByTestId('result-continue');
    if (await cont.isVisible()) {
      expect(await focused(page)).toBe('BUTTON:result-continue');
      const label = await cont.innerText();
      await page.keyboard.press('Enter');
      await idle(page);
      if (/résumé|report/i.test(label)) break;
      await expectFocusNotOnBody(page, 'result acknowledged');
      continue;
    }
    const inter = page.getByTestId('intervention');
    if (await inter.isVisible()) {
      interventions++;
      const first = await inter.locator('[data-testid^="action-"]').first().getAttribute('data-testid');
      expect(await focused(page)).toBe(`BUTTON:${first}`);
      await page.keyboard.press('Enter');
      await idle(page);
      const qte = page.locator('[data-testid^="qte-"]');
      if (await qte.isVisible({ timeout: 2000 }).catch(() => false)) {
        expect(await focused(page)).toBe('DIV:focus-qte-area');
        if ((await page.getByText(/sans contrainte de temps/i).count()) > 0) {
          // Untimed QTE: let the engine resolve it.
          await page.getByRole('button', { name: /Laisser mon joueur/ }).click();
        } else {
          timedOut++;
        }
        // No input: the QTE ends on its own when its time is up.
        await expect(page.getByTestId('result-continue')).toBeVisible({ timeout: 20_000 });
        await idle(page);
        expect(await focused(page)).toBe('BUTTON:result-continue');
      }
      continue;
    }
    await expectFocusNotOnBody(page, 'match step');
    const f = await focused(page);
    if (f.startsWith('BUTTON:') && !f.includes('simulate-rest')) await page.keyboard.press('Enter');
    else await page.waitForTimeout(200);
    await idle(page);
  }
  test.info().annotations.push({ type: 'interventions', description: String(interventions) });
  test.info().annotations.push({ type: 'qte timed out', description: String(timedOut) });
  expect(interventions).toBeGreaterThan(0);
  if (await page.getByTestId('see-report').isVisible()) {
    expect(await focused(page)).toBe('BUTTON:see-report');
    await page.keyboard.press('Enter');
  }
  await expect(page.getByTestId('finish-match')).toBeVisible();
  expect(await focused(page)).toBe('BUTTON:finish-match');
  await page.keyboard.press('Enter');
  await idle(page);
  await expectFocusNotOnBody(page, 'back to the hub');
});

test('navigation and back button have localised accessible names', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Paramètres' }).click();
  expect(await focused(page)).toBe('BUTTON:back');
  await expect(page.getByRole('button', { name: 'Retour' })).toBeVisible();
  await page.getByRole('button', { name: 'Retour' }).click();
  await page.getByTestId('new-career').click();
  await page.getByTestId('first-name').fill('Noé');
  await page.getByTestId('last-name').fill('Blanc');
  await page.getByTestId('seed').fill('31');
  await page.getByTestId('start-career').click();
  await idle(page);
  await expect(page.getByRole('navigation', { name: 'Navigation principale' })).toBeAttached();
});
