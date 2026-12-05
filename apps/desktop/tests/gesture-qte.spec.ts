import { expect, test, type Page, type Request } from '@playwright/test';

// Real inputs (mouse, keyboard) against the real engine: each gesture QTE of
// FOO-6 (strike, contact, penalty) must be playable, and the raw measurement
// sent to the engine must have the matching `kind`.

async function idle(page: Page) {
  await page.waitForFunction(() => document.body.dataset.busy !== 'true');
  await page.waitForTimeout(50);
}

async function click(page: Page, id: string) {
  await page.getByTestId(id).click();
  await idle(page);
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

type Kind = 'strike' | 'contact' | 'penalty';
type Device = 'mouse' | 'keyboard';
type Submitted = { kind: string; [k: string]: unknown };

/** Next `match_submit_qte` measurement sent to the engine. */
function nextMeasurement(page: Page): Promise<Submitted> {
  return page
    .waitForRequest(
      (r: Request) => r.url().includes('/api/command') && /match_submit_qte/.test(r.postData() ?? ''),
    )
    .then((r) => (JSON.parse(r.postData() ?? '{}') as { input: Submitted }).input);
}

async function canvasBox(page: Page) {
  const box = await page.locator('.qte-host canvas').boundingBox();
  if (!box) throw new Error('no QTE canvas');
  const k = box.width / 640; // the scene is 640 x 300 and scaled to fit
  return { at: (x: number, y: number) => ({ x: box.x + x * k, y: box.y + y * k }), box };
}

/** Plays the QTE currently on screen with the given device; returns what was sent. */
async function play(page: Page, kind: Kind, device: Device, opts: { releaseOutside?: boolean } = {}) {
  const sent = nextMeasurement(page);
  if (device === 'mouse') {
    const c = await canvasBox(page);
    if (kind === 'contact') {
      // Aim the side with the pointer, then hit as the ball arrives (any time resolves).
      const p = c.at(260, 100);
      await page.mouse.move(p.x, p.y);
      await page.mouse.down();
      await page.mouse.up();
    } else {
      const p = c.at(260, 100);
      await page.mouse.move(p.x, p.y);
      await page.mouse.down();
      await page.waitForTimeout(400);
      if (opts.releaseOutside) {
        // Release away from the canvas (the browser delivers it to the window,
        // not to the canvas): the charge must still end.
        await page.mouse.move(5, 5);
        await page.evaluate(() =>
          window.dispatchEvent(new MouseEvent('mouseup', { clientX: 5, clientY: 5, bubbles: true })),
        );
      } else {
        await page.mouse.up();
      }
    }
  } else if (kind === 'contact') {
    await page.keyboard.down('ArrowLeft');
    await page.waitForTimeout(150);
    await page.keyboard.up('ArrowLeft');
    await page.keyboard.press('Space');
  } else {
    await page.keyboard.down('ArrowLeft');
    await page.waitForTimeout(150);
    await page.keyboard.up('ArrowLeft');
    await page.keyboard.down('Space');
    await page.waitForTimeout(400);
    await page.keyboard.up('Space');
  }
  return sent;
}

/** Plays whole matches until `wanted` scenarios were all played, or gives up. */
async function playMatches(page: Page, wanted: string[], maxWeeks = 30) {
  const done = new Map<string, Submitted>();
  const seen: string[] = [];
  const left = () => wanted.filter((w) => !done.has(w));
  for (let w = 0; w < maxWeeks && left().length > 0; w++) {
    await resolveEvents(page);
    if (await page.getByTestId('advance-week').isVisible()) {
      await click(page, 'advance-week');
      continue;
    }
    if (await page.getByTestId('kickoff').isVisible()) {
      await click(page, 'kickoff');
      for (let i = 0; i < 60 && left().length > 0; i++) {
        if (await page.getByTestId('see-report').isVisible()) break;
        const cont = page.getByTestId('result-continue');
        if (await cont.isVisible()) {
          await cont.click();
          await idle(page);
          continue;
        }
        if (await page.getByTestId('intervention').isVisible()) {
          // Prefer an action whose gesture QTE is still wanted.
          const prefer: Record<string, string[]> = {
            strike: ['shoot', 'control_and_shoot'],
            contact: ['first_time_shot', 'header'],
            // A penalty only arises when the character is the designated taker: it cannot be
            // reached reliably through the UI (see QTE_DESIGN.md, covered by Rust and unit tests).
            penalty: ['penalty_kick'],
          };
          const wantedKinds = new Set(left().map((x) => x.split(':')[0]!));
          const candidates = [...wantedKinds].flatMap((k) => prefer[k] ?? []);
          let target = page.locator('[data-testid^="action-"]').first();
          for (const a of candidates) {
            const b = page.getByTestId(`action-${a}`);
            if (await b.isVisible()) {
              target = b;
              break;
            }
          }
          await target.click();
          await idle(page);
          const qte = page.locator('[data-testid^="qte-"]');
          if (!(await qte.isVisible({ timeout: 2000 }).catch(() => false))) continue;
          const kind = ((await qte.getAttribute('data-testid')) ?? '').replace('qte-', '');
          seen.push(kind);
          const scenario = (['mouse', 'keyboard'] as Device[])
            .flatMap((d) =>
              d === 'mouse' ? [`${kind}:mouse`, `${kind}:mouse-outside`] : [`${kind}:keyboard`],
            )
            .find((s) => left().includes(s));
          if (scenario && ['strike', 'contact', 'penalty'].includes(kind)) {
            const [, how] = scenario.split(':');
            await page.waitForTimeout(300);
            const sent = await play(page, kind as Kind, how === 'keyboard' ? 'keyboard' : 'mouse', {
              releaseOutside: how === 'mouse-outside',
            });
            const t0 = Date.now();
            await expect(qte).toBeHidden({ timeout: how === 'mouse-outside' ? 2500 : 15_000 });
            if (how === 'mouse-outside') expect(Date.now() - t0).toBeLessThan(2500);
            done.set(scenario, await sent);
          } else {
            await page
              .getByRole('button', { name: /Laisser mon joueur exécuter|Let my player execute/i })
              .click({ timeout: 5000 });
          }
          await idle(page);
          continue;
        }
        await page.waitForTimeout(150);
      }
      if (await page.getByTestId('see-report').isVisible()) await click(page, 'see-report');
      if (await page.getByTestId('finish-match').isVisible()) await click(page, 'finish-match');
      continue;
    }
    break;
  }
  console.log('SEEN', seen.join(','), 'DONE', [...done.keys()].join(','));
  return done;
}

async function newCareer(page: Page, seed: string) {
  await page.goto('/');
  await page.getByTestId('new-career').click();
  await page.getByTestId('first-name').fill('Gé');
  await page.getByTestId('last-name').fill('Ste');
  await page.getByTestId('seed').fill(seed);
  await click(page, 'start-career');
  await resolveEvents(page);
  // More interventions per match.
  await page.getByTestId('nav-settings').click();
  await page
    .locator('select')
    .filter({ has: page.locator('option[value="high"]') })
    .first()
    .selectOption('high');
  await idle(page);
  await page.getByTestId('nav-hub').click();
}

test('strike: mouse, release outside the canvas, keyboard', async ({ page }) => {
  test.setTimeout(600_000);
  await newCareer(page, '6001');
  const done = await playMatches(page, ['strike:mouse', 'strike:mouse-outside', 'strike:keyboard']);
  for (const [s, m] of done) expect(m.kind, s).toBe('strike');
  expect([...done.keys()].sort()).toEqual(['strike:keyboard', 'strike:mouse', 'strike:mouse-outside']);
});

test('contact (volley, header): keyboard and mouse', async ({ page }) => {
  test.setTimeout(300_000);
  await newCareer(page, '6002');
  const done = await playMatches(page, ['contact:mouse', 'contact:keyboard']);
  for (const [s, m] of done) expect(m.kind, s).toBe('contact');
  expect([...done.keys()].sort()).toEqual(['contact:keyboard', 'contact:mouse']);
});
