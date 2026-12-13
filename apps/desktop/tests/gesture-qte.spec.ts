import { expect, test, type Page, type Request } from '@playwright/test';
import type { Command, GameView } from '@fl/game-contracts';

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
  return {
    at: (x: number, y: number) => ({ x: box.x + x * k, y: box.y + y * k }),
    box,
  };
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
          window.dispatchEvent(
            new MouseEvent('mouseup', {
              clientX: 5,
              clientY: 5,
              bubbles: true,
            }),
          ),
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
            const t0 = Date.now();
            const sent = await play(page, kind as Kind, how === 'keyboard' ? 'keyboard' : 'mouse', {
              releaseOutside: how === 'mouse-outside',
            });
            if (how === 'mouse-outside') {
              // The release outside the canvas ends the ~400 ms charge: resolving
              // at the deadline instead would send a (near) full charge.
              expect(Date.now() - t0).toBeLessThan(2500);
              expect(Number(sent.power)).toBeLessThan(0.6);
            }
            await expect(qte).toBeHidden({ timeout: 15_000 });
            done.set(scenario, sent);
          } else {
            await page
              .getByRole('button', {
                name: /Laisser mon joueur exécuter|Let my player execute/i,
              })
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

/**
 * Use the real engine to reach the penalty of a reproducible youth match.
 * Whether a given seed produces a penalty depends on the QTE cadence, so the
 * first seeds are tried in order (each attempt is deterministic).
 */
async function preparePenalty(page: Page) {
  const failures: string[] = [];
  for (let seed = 2; seed < 14; seed++) {
    try {
      await tryPenaltySeed(page, seed);
      return;
    } catch (e) {
      if (!String(e).includes('did not reach a penalty')) throw e;
      failures.push(String(e));
    }
  }
  throw new Error(`No seed reached a penalty: ${failures.join('; ')}`);
}

async function tryPenaltySeed(page: Page, seed: number) {
  async function send(command: Command): Promise<GameView> {
    const reply = await page.request.post('/api/command', { data: command });
    const envelope = await reply.json();
    if (!envelope.ok || !envelope.response?.view) {
      throw new Error(`${command.type}: ${JSON.stringify(envelope.error)}`);
    }
    return envelope.response.view as GameView;
  }

  let view = await send({
    type: 'new_career',
    input: {
      first_name: 'Gé',
      last_name: 'Ste',
      nationality: 'FRA',
      hometown: 'Bellerive',
      position: 'st',
      secondary_position: null,
      foot: 'right',
      shirt_number: 9,
      archetype: 'instinctive_scorer',
      family_background: 'supportive',
      favourite_club: 'US Bellerive',
      ambition: 'become_legend',
      seed,
      settings: {
        difficulty: 'standard',
        involvement: 'high',
        qte_assist: false,
        untimed_qte: true,
        auto_qte: false,
        language: 'fr',
        replay_speed: 'normal',
      },
    },
  });
  for (let i = 0; i < 80; i++) {
    if (view.pending_event) {
      const choice = view.pending_event.choices.find((c) => c.available);
      if (!choice) throw new Error('No available narrative choice');
      view = await send({ type: 'resolve_event', choice: choice.id });
    } else if (view.phase === 'week') {
      view = await send({ type: 'advance_until', target: 'next_match' });
    } else if (view.phase === 'pre_match') {
      view = await send({ type: 'start_match' });
    } else if (view.phase === 'post_match') {
      view = await send({ type: 'finish_match' });
    } else if (view.phase === 'match') {
      const inter = view.live_match?.intervention;
      if (!inter) {
        view = await send({ type: 'match_continue' });
      } else if (inter.qte) {
        view = await send({
          type: 'match_submit_qte',
          input: { kind: 'auto' },
        });
      } else if (inter.choices.some((c) => c.action === 'penalty_kick')) {
        return;
      } else {
        const choice = inter.choices.find((c) => c.action === 'dribble') ?? inter.choices[0];
        if (!choice) throw new Error('No available match action');
        view = await send({ type: 'match_choose', action: choice.action });
      }
    } else {
      break;
    }
  }
  throw new Error(`Seed ${seed} did not reach a penalty (ended in ${view.phase})`);
}

for (const device of ['mouse', 'keyboard'] as const) {
  test(`penalty: ${device} on a deterministic match`, async ({ page }) => {
    await preparePenalty(page);
    await page.goto('/');
    await click(page, 'continue');
    // Re-entering a live match first shows the previous intervention result.
    const result = page.getByTestId('result-continue');
    if (await result.isVisible()) await result.click();
    await click(page, 'action-penalty_kick');
    const qte = page.getByTestId('qte-penalty');
    await expect(qte).toBeVisible();
    await expect(qte).toContainText('Sans contrainte de temps, le gardien ne lit pas ta visée');
    await expect(page.locator('.qte-host canvas')).toBeVisible();
    if (device === 'mouse') await page.waitForTimeout(1200);
    const input = await play(page, 'penalty', device);
    expect(input.kind).toBe('penalty');
    expect(input.power).toEqual(expect.any(Number));
    if (device === 'mouse') expect(Number(input.still_ms)).toBeLessThan(250);
    await expect(qte).toBeHidden();
  });
}
