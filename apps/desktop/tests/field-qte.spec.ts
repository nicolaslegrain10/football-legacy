import { writeFileSync } from 'node:fs';
import { expect, test, type Locator, type Page } from '@playwright/test';

// FOO-7: the three field-player gesture QTEs (dribble, pass, control) are
// staged in a real match against the real engine and resolve from raw inputs.
// Each gesture is played with the keyboard and the measurement the UI sends to
// the engine (`match_submit_qte`) is asserted: a QTE that ignored the keyboard
// would resolve on its own at the deadline with a different measurement.

type Submitted = { kind: string; [k: string]: number | string };

/** Records every `match_submit_qte` sent to the engine bridge. */
function recordSubmissions(page: Page): Submitted[] {
  const sent: Submitted[] = [];
  page.on('request', (req) => {
    if (req.method() !== 'POST') return;
    try {
      const cmd = JSON.parse(req.postData() ?? '{}') as { type?: string; input?: Submitted };
      if (cmd.type === 'match_submit_qte' && cmd.input) sent.push(cmd.input);
    } catch {
      /* not a JSON command */
    }
  });
  return sent;
}

async function idle(page: Page) {
  // Two frames let a click start its command before we look at `busy`.
  await page.evaluate(
    () => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(() => r(null)))),
  );
  await page.waitForFunction(() => document.body.dataset.busy !== 'true');
}

const ballX = async (host: Locator) =>
  Number((await host.getAttribute('data-ball-x').catch(() => null)) ?? NaN);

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

/**
 * Plays the gesture with the keyboard, like a player would, and checks what
 * the UI measured and what the scene staged. The `waitForTimeout` calls below
 * are gesture durations (how long a key is held), not waits for the UI.
 */
async function play(page: Page, kind: (typeof FAMILIES)[number]['kind'], sent: Submitted[]) {
  const host = page.locator('.qte-host');
  const before = sent.length;
  switch (kind) {
    case 'dribble': {
      // Read the defender: wait until the scene says he has committed, then escape upwards.
      await expect(host).toHaveAttribute('data-cue-ready', 'true', { timeout: 10_000 });
      const x0 = await ballX(host);
      await page.keyboard.press('ArrowUp');
      // The escape is animated: the ball keeps moving after the key press.
      await expect.poll(() => ballX(host), { intervals: [50] }).toBeGreaterThan(x0 + 60);
      break;
    }
    case 'pass': {
      // Lead the runner (hold -> for 300 ms), then hold Space 600 ms to set the pace.
      await page.keyboard.down('ArrowRight');
      await page.waitForTimeout(300);
      await page.keyboard.up('ArrowRight');
      await page.keyboard.down('Space');
      await page.waitForTimeout(600);
      const x0 = await ballX(host);
      await page.keyboard.up('Space');
      // The ball leaves the passer and flies towards the runner.
      await expect.poll(() => ballX(host), { intervals: [50] }).toBeGreaterThan(x0 + 100);
      break;
    }
    case 'control': {
      // Touch as the ball arrives (the scene says when), cushion 350 ms, turn downwards.
      await expect(host).toHaveAttribute('data-cue-ready', 'true', { timeout: 10_000 });
      await page.keyboard.down('ArrowDown');
      await page.keyboard.down('Space');
      await page.waitForTimeout(350);
      await page.keyboard.up('Space');
      await page.keyboard.up('ArrowDown');
      break;
    }
  }
  // The measurement reached the engine, built from the keys pressed.
  await expect.poll(() => sent.length, { timeout: 15_000 }).toBeGreaterThan(before);
  const m = sent[before]!;
  expect(m.kind).toBe(kind);
  switch (kind) {
    case 'dribble':
      expect(m['side']).toBe(-1);
      expect(m['reaction_ms'] as number).toBeGreaterThan(-300);
      expect(m['reaction_ms'] as number).toBeLessThan(1500);
      break;
    case 'pass':
      expect(m['power'] as number).toBeGreaterThan(0.2);
      expect(m['aim'] as number).toBeGreaterThan(0.65); // led to the right of the 0.6 default
      expect(m['release_ms'] as number).toBeGreaterThan(700);
      break;
    case 'control':
      expect(m['turn']).toBe(1);
      expect(m['cushion'] as number).toBeGreaterThan(0.2);
      expect(Math.abs(m['error_ms'] as number)).toBeLessThan(700);
      break;
  }
}

test('dribble, pass and control QTEs are staged and resolved in a match', async ({ page }, testInfo) => {
  test.setTimeout(240_000);
  const sent = recordSubmissions(page);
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
            // The scene is drawn and publishes its state (players and ball live in the canvas).
            await expect(page.locator('.qte-host canvas')).toBeVisible();
            await expect(page.locator('.qte-host')).toHaveAttribute('data-phase', 'playing');
            if (!seen.has(family.kind)) {
              const png = await page.locator('.qte-host canvas').screenshot();
              await testInfo.attach(`${family.kind}.png`, { body: png, contentType: 'image/png' });
              // FL_QTE_SHOTS=<dir> keeps the frames of a passing run for a visual review.
              if (process.env['FL_QTE_SHOTS'])
                writeFileSync(`${process.env['FL_QTE_SHOTS']}/${family.kind}.png`, png);
            }
            await play(page, family.kind, sent);
            seen.add(family.kind);
          } else {
            await page.getByRole('button', { name: /exécuter|execute/i }).click();
          }
          await expect(qte).toBeHidden({ timeout: 15_000 });
          await idle(page);
        }
        continue;
      }
      // Nothing to do yet: wait for the next thing the match shows.
      await page
        .locator('[data-testid="see-report"], [data-testid="result-continue"], [data-testid="intervention"]')
        .first()
        .waitFor({ timeout: 30_000 });
    }
    if (await page.getByTestId('see-report').isVisible()) await page.getByTestId('see-report').click();
    await expect(page.getByTestId('finish-match')).toBeVisible();
    await page.getByTestId('finish-match').click();
    await idle(page);
  }
  expect([...seen].sort()).toEqual(['control', 'dribble', 'pass']);
});
