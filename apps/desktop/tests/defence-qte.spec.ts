import { expect, test, type Locator, type Page } from '@playwright/test';

// FOO-8: defensive and goalkeeper gesture QTEs are staged in a real match
// against the real engine, played with the keyboard, and resolved from raw
// measurements. Each gesture is timed on the scene's own clock (`data-qte-t`)
// and the measurement the app sends is checked: it can only come from the
// keys (a QTE that times out sends a neutral measurement), and the end of the
// action is staged from what the engine returned.

async function idle(page: Page) {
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

type Input = Record<string, number | string>;
type Cue = Record<string, number | boolean | string | Array<{ marked: boolean }>>;

/** Waits until the scene's own clock (engine ms) reaches `ms`. */
async function waitScene(host: Locator, ms: number) {
  await expect
    .poll(async () => Number((await host.getAttribute('data-qte-t')) ?? 0), {
      timeout: 15_000,
      intervals: [20],
    })
    .toBeGreaterThanOrEqual(ms);
}

/** Plays the gesture with the keyboard, like a player would, on the scene's clock. */
async function play(page: Page, host: Locator, kind: string, cue: Cue) {
  const num = (k: string) => Number(cue[k]);
  switch (kind) {
    case 'tackle':
      await waitScene(host, num('exposed_ms'));
      await page.keyboard.press('ArrowUp');
      break;
    case 'intercept':
      // After the pass, step down the track (resolves when the ball crosses).
      await waitScene(host, num('pass_ms') + 50);
      await page.keyboard.down('ArrowDown');
      await page.waitForTimeout(250);
      await page.keyboard.up('ArrowDown');
      break;
    case 'aerial':
      await page.keyboard.down('ArrowLeft');
      await page.waitForTimeout(150);
      await page.keyboard.up('ArrowLeft');
      await waitScene(host, num('peak_ms'));
      await page.keyboard.press('Space');
      break;
    case 'save':
      await page.keyboard.down('ArrowLeft');
      await page.waitForTimeout(150);
      await page.keyboard.up('ArrowLeft');
      await waitScene(host, num('release_ms') + 100);
      await page.keyboard.press('Space');
      break;
    case 'rush_out':
      await page.keyboard.down('ArrowDown');
      await page.waitForTimeout(250);
      await page.keyboard.up('ArrowDown');
      await waitScene(host, num('touch_ms'));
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

/** What the measurement must look like if (and only if) the keys produced it. */
function expectFromKeys(kind: string, cue: Cue, input: Input) {
  expect(input.kind).toBe(kind);
  switch (kind) {
    case 'tackle':
      // ArrowUp: side -1 (a timeout would send 0), close to the exposure.
      expect(input.side).toBe(-1);
      expect(Math.abs(Number(input.error_ms))).toBeLessThan(400);
      break;
    case 'intercept':
      // Moved after the pass; ended below the start (a timeout would stay put).
      expect(Number(input.moved_ms)).toBeGreaterThanOrEqual(Number(cue.pass_ms));
      expect(Number(input.moved_ms)).toBeLessThan(Number(cue.cross_ms));
      expect(Number(input.position)).toBeGreaterThan(Number(cue.start) + 0.05);
      break;
    case 'aerial':
      // ArrowLeft moved the defender; the jump is close to the peak, not the deadline.
      expect(Number(input.position)).toBeLessThan(Number(cue.start) - 0.03);
      expect(Math.abs(Number(input.error_ms))).toBeLessThan(400);
      break;
    case 'save':
      // Reticle moved left of the centre; dive after the strike, before the deadline.
      expect(Number(input.dive_x)).toBeLessThan(0.45);
      expect(Number(input.dive_ms)).toBeGreaterThanOrEqual(0);
      expect(Number(input.dive_ms)).toBeLessThan(Number(cue.flight_ms));
      break;
    case 'rush_out':
      // Keeper moved down the line (a timeout would send 0), left near the touch.
      expect(Number(input.keeper_x)).toBeGreaterThan(0.1);
      expect(Math.abs(Number(input.error_ms))).toBeLessThan(400);
      break;
    case 'distribution': {
      const targets = cue.targets as Array<{ marked: boolean }>;
      const first = Math.max(
        0,
        targets.findIndex((t) => !t.marked),
      );
      // ArrowRight moved the choice by one; holding 0.6 s gives a mid power.
      expect(input.target).toBe((first + 1) % targets.length);
      expect(Number(input.power)).toBeGreaterThan(0.3);
      expect(Number(input.power)).toBeLessThan(0.7);
      break;
    }
  }
}

/** Finds `last_result` anywhere in an engine response. */
function findResult(o: unknown): { outcome: string } | null {
  if (!o || typeof o !== 'object') return null;
  const r = o as Record<string, unknown>;
  if (r.last_result && typeof r.last_result === 'object') return r.last_result as { outcome: string };
  for (const v of Object.values(r)) {
    const f = findResult(v);
    if (f) return f;
  }
  return null;
}

async function career(page: Page, position: 'cb' | 'gk', gestures: Gesture[]): Promise<Set<string>> {
  const sent: Input[] = [];
  const outcomes: string[] = [];
  page.on('request', (req) => {
    if (!req.url().endsWith('/api/command') || req.method() !== 'POST') return;
    const body = req.postDataJSON() as { type?: string; input?: Input };
    if (body.type === 'match_submit_qte' && body.input) sent.push(body.input);
  });
  page.on('response', async (res) => {
    if (!res.url().endsWith('/api/command')) return;
    const r = findResult(await res.json().catch(() => null));
    if (r) outcomes.push(r.outcome);
  });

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
      // FOO-49: the match unfolds between interventions; this test is about the gestures.
      const skip = page.getByTestId('skip-replay');
      if (await skip.isVisible()) {
        await skip.click();
        await idle(page);
        continue;
      }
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
        await expect(inter).toBeHidden();
        const qte = page.locator('[data-testid^="qte-"]');
        if (await qte.count()) {
          if (gesture) {
            const host = page.locator('.qte-host');
            await expect(page.getByTestId(`qte-${gesture.kind}`)).toBeVisible();
            await expect(host.locator('canvas')).toBeVisible();
            await expect(host).toHaveAttribute('data-qte-kind', gesture.kind);
            const cue = JSON.parse((await host.getAttribute('data-qte-cue')) ?? '{}') as Cue;
            const before = sent.length;
            await play(page, host, gesture.kind, cue);
            await expect.poll(() => sent.length, { timeout: 15_000 }).toBe(before + 1);
            expectFromKeys(gesture.kind, cue, sent[before]!);
            seen.add(gesture.kind);
          } else {
            await page.getByRole('button', { name: /exécuter|execute/i }).click();
          }
          await expect(qte).toBeHidden({ timeout: 15_000 });
          await idle(page);
          // The end of the action is staged from what the engine resolved.
          if (gesture) {
            const stage = page.getByTestId('outcome-stage');
            await expect(stage).toBeVisible();
            await expect(stage.locator('canvas')).toBeVisible();
            expect(await stage.getAttribute('data-outcome')).toBe(outcomes.at(-1));
          }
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
