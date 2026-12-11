// Touch phone journey (FOO-13), run by the `mobile` Playwright project
// (Pixel 7: touch events, coarse pointer, 412×915). Chromium emulation, not a
// real Android WebView: see docs/quality/TEST_STRATEGY.md.
import { expect, test, type CDPSession, type Page } from '@playwright/test';
import type { QteInput, QteSpec } from '@fl/game-contracts';

async function idle(page: Page) {
  await page.waitForFunction(() => document.body.dataset.busy !== 'true');
  await page.waitForTimeout(50);
}

async function tap(page: Page, id: string) {
  await page.getByTestId(id).tap();
  await idle(page);
}

/** Layout problems on the current screen: horizontal overflow and small targets. */
async function layoutProblems(page: Page, name: string): Promise<string[]> {
  const r = await page.evaluate(() => {
    const vw = document.documentElement.clientWidth;
    const out: string[] = [];
    if (document.documentElement.scrollWidth > vw + 1)
      out.push(`page scrolls horizontally (${document.documentElement.scrollWidth} > ${vw})`);
    const label = (el: Element) =>
      `${el.tagName.toLowerCase()}${el.getAttribute('data-testid') ? `#${el.getAttribute('data-testid')}` : ''}[${(el.textContent ?? '').trim().slice(0, 20)}]`;
    // Content cut off at the right edge (ignoring what scrolls inside a
    // scroller or is clipped on purpose, like SVG artwork details).
    for (const el of Array.from(
      document.querySelectorAll<HTMLElement>(
        'main *:not(svg *), .rail *:not(svg *), .title-screen *:not(svg *)',
      ),
    )) {
      const b = el.getBoundingClientRect();
      if (!b.width || b.right <= vw + 1) continue;
      let p = el.parentElement;
      let scrolled = false;
      while (p) {
        const ox = getComputedStyle(p).overflowX;
        if (
          ox === 'hidden' ||
          ox === 'clip' ||
          ((ox === 'auto' || ox === 'scroll') && p.scrollWidth > p.clientWidth)
        ) {
          scrolled = true;
          break;
        }
        p = p.parentElement;
      }
      if (!scrolled) out.push(`overflow ${label(el)} right=${Math.round(b.right)}`);
    }
    // Touch targets ≥ 48 CSS px (checkboxes and radios through their label).
    for (const el of Array.from(
      document.querySelectorAll<HTMLElement>(
        'button, a[href], select, input:not([type=hidden]), [role=button]',
      ),
    )) {
      if (el.closest('.sr-only, .skip-link')) continue;
      const style = getComputedStyle(el);
      if (style.visibility === 'hidden' || style.display === 'none') continue;
      const box = (el.closest('label') ?? el).getBoundingClientRect();
      if (!box.width || !box.height) continue;
      // 0.5 px of tolerance for sub-pixel layout.
      if (box.width < 47.5 || box.height < 47.5)
        out.push(`small target ${label(el)} ${Math.round(box.width)}×${Math.round(box.height)}`);
    }
    return out;
  });
  return [...new Set(r)].map((p) => `${name}: ${p}`);
}

/** Raw touch input through the DevTools protocol (Playwright only has `tap`). */
class Finger {
  constructor(private readonly cdp: CDPSession) {}
  static async on(page: Page) {
    return new Finger(await page.context().newCDPSession(page));
  }
  private async ev(type: 'touchStart' | 'touchMove' | 'touchEnd', x?: number, y?: number) {
    await this.cdp.send('Input.dispatchTouchEvent', {
      type,
      touchPoints: x === undefined ? [] : [{ x, y: y!, id: 1, radiusX: 6, radiusY: 6, force: 1 }],
    });
  }
  async press(x: number, y: number) {
    await this.ev('touchStart', x, y);
  }
  async move(x: number, y: number) {
    await this.ev('touchMove', x, y);
  }
  async lift() {
    await this.ev('touchEnd');
  }
  async swipe(x: number, y: number, dx: number, dy: number) {
    await this.press(x, y);
    for (let i = 1; i <= 4; i++) await this.move(x + (dx * i) / 4, y + (dy * i) / 4);
    await this.lift();
  }
}

/** Screen point of a QTE scene coordinate (the 640×300 canvas is FIT-scaled). */
async function scenePoint(page: Page, gx: number, gy: number) {
  const box = (await page.locator('.qte-host canvas').boundingBox())!;
  return { x: box.x + (gx / 640) * box.width, y: box.y + (gy / 300) * box.height };
}

const SWIPE: Record<string, [number, number]> = {
  up: [0, -110],
  down: [0, 110],
  left: [-110, 0],
  right: [110, 0],
};

/** Plays the current QTE with the finger only; returns the spec used. */
async function playQteByTouch(page: Page, finger: Finger, spec: QteSpec) {
  await page.locator('.qte-host canvas').waitFor();
  await page.waitForTimeout(250);
  const centre = await scenePoint(page, 320, 150);
  switch (spec.kind) {
    case 'timing':
      await finger.press(centre.x, centre.y);
      await finger.lift();
      break;
    case 'direction': {
      // Top-left corner zone of the goal (160..480 × 60..220 in scene units).
      const p = await scenePoint(page, 200, 90);
      await finger.press(p.x, p.y);
      await finger.lift();
      break;
    }
    case 'power':
      await finger.press(centre.x, centre.y);
      await page.waitForTimeout(Math.round(spec.duration_ms * spec.target_power));
      await finger.lift();
      break;
    case 'sequence':
      for (const k of spec.sequence) {
        const [dx, dy] = SWIPE[k]!;
        await finger.swipe(centre.x - dx / 2, centre.y - dy / 2, dx, dy);
        await page.waitForTimeout(60);
      }
      break;
  }
}

function startCareer(page: Page, seed: string) {
  return (async () => {
    await page.goto('/');
    await page.getByTestId('new-career').tap();
    await page.getByTestId('first-name').fill('Inès');
    await page.getByTestId('last-name').fill('Kader');
    await page.getByTestId('seed').fill(seed);
    await tap(page, 'start-career');
  })();
}

async function resolveEvents(page: Page) {
  for (let i = 0; i < 3; i++) {
    const choices = page.getByTestId('event-choices');
    if (!(await choices.isVisible())) return;
    await choices.locator('button:not([disabled])').first().tap();
    await idle(page);
  }
}

async function toKickoff(page: Page) {
  for (let i = 0; i < 6 && !(await page.getByTestId('kickoff').isVisible()); i++) {
    await resolveEvents(page);
    if (await page.getByTestId('kickoff').isVisible()) break;
    await tap(page, 'advance-week');
  }
  await expect(page.getByTestId('kickoff')).toBeVisible();
}

test('a whole career start and match are playable with the finger only', async ({ page }) => {
  test.setTimeout(180_000);
  const problems: string[] = [];
  const specs: QteSpec[] = [];
  const submitted: QteInput[] = [];
  page.on('request', (r) => {
    if (!r.url().includes('/api/command')) return;
    const cmd = JSON.parse(r.postData() ?? '{}') as { type: string; input?: QteInput };
    if (cmd.type === 'match_submit_qte' && cmd.input) submitted.push(cmd.input);
  });
  page.on('response', async (r) => {
    if (!r.url().includes('/api/command')) return;
    const body = (await r.json().catch(() => null)) as {
      response?: { view?: { live_match?: { intervention?: { qte?: QteSpec | null } | null } | null } };
    } | null;
    const qte = body?.response?.view?.live_match?.intervention?.qte;
    if (qte) specs.push(qte);
  });
  // No mouse, no keyboard from here on (form filling aside: virtual keyboard).
  await page.goto('/');
  problems.push(...(await layoutProblems(page, 'title')));
  await page.getByTestId('new-career').tap();
  problems.push(...(await layoutProblems(page, 'create')));
  await page.getByTestId('first-name').fill('Inès');
  await page.getByTestId('last-name').fill('Kader');
  await page.getByTestId('seed').fill('4242');
  await tap(page, 'start-career');
  problems.push(...(await layoutProblems(page, 'event')));
  await resolveEvents(page);
  problems.push(...(await layoutProblems(page, 'hub')));
  for (const tab of ['player', 'club', 'contract', 'life', 'league', 'journal', 'saves', 'settings']) {
    await page.getByTestId(`nav-${tab}`).tap();
    await idle(page);
    problems.push(...(await layoutProblems(page, tab)));
  }
  await page.getByTestId('nav-hub').tap();
  await toKickoff(page);
  problems.push(...(await layoutProblems(page, 'pre-match')));
  await tap(page, 'kickoff');

  const finger = await Finger.on(page);
  let played = 0;
  for (let i = 0; i < 60; i++) {
    if (await page.getByTestId('see-report').isVisible()) break;
    const cont = page.getByTestId('result-continue');
    if (await cont.isVisible()) {
      const label = await cont.innerText();
      await cont.tap();
      await idle(page);
      if (/résumé|report/i.test(label)) break;
      continue;
    }
    const inter = page.getByTestId('intervention');
    if (await inter.isVisible()) {
      if (played === 0) problems.push(...(await layoutProblems(page, 'intervention')));
      // Vary the actions to meet several QTE kinds.
      const actions = inter.locator('[data-testid^="action-"]');
      await actions.nth((i + played) % (await actions.count())).tap();
      await idle(page);
      const qte = page.locator('[data-testid^="qte-"]');
      if (await qte.isVisible({ timeout: 2000 }).catch(() => false)) {
        if (played === 0) problems.push(...(await layoutProblems(page, 'qte')));
        const spec = specs[specs.length - 1]!;
        const before = submitted.length;
        await playQteByTouch(page, finger, spec);
        await expect(qte).toBeHidden({ timeout: 15_000 });
        await idle(page);
        const input = submitted[before]!;
        // Each QTE was resolved by the finger, not by its timeout.
        expect(input.kind, JSON.stringify(input)).toBe(spec.kind);
        if (input.kind === 'timing') expect(Math.abs(input.error_ms)).toBeLessThan(spec.duration_ms);
        if (input.kind === 'power') expect(input.power).toBeGreaterThan(0);
        if (input.kind === 'sequence') expect(input.correct).toBe(input.total);
        if (input.kind === 'direction') expect(input.zone).toBeLessThan(3); // top row tapped
        played++;
      }
      continue;
    }
    await page.waitForTimeout(200);
  }
  if (await page.getByTestId('see-report').isVisible()) await page.getByTestId('see-report').tap();
  await expect(page.getByRole('heading', { name: /Résumé du match/ })).toBeVisible();
  problems.push(...(await layoutProblems(page, 'report')));
  await page.getByTestId('finish-match').tap();
  await idle(page);
  test.info().annotations.push({
    type: 'touch-qte',
    description: `${played} played: ${submitted.map((i) => i.kind).join(', ')}`,
  });
  expect(played, 'at least one QTE played by touch').toBeGreaterThan(0);
  expect(problems, problems.join('\n')).toEqual([]);
});

for (const [name, size] of [
  ['small portrait 360×640', { width: 360, height: 640 }],
  ['landscape 915×412', { width: 915, height: 412 }],
] as const) {
  test(`no overflow and finger-sized targets in ${name}`, async ({ page }) => {
    await page.setViewportSize(size);
    const problems: string[] = [];
    await startCareer(page, '31');
    await resolveEvents(page);
    problems.push(...(await layoutProblems(page, 'hub')));
    for (const tab of ['player', 'club', 'contract', 'life', 'league', 'journal', 'saves', 'settings']) {
      await page.getByTestId(`nav-${tab}`).tap();
      await idle(page);
      problems.push(...(await layoutProblems(page, tab)));
    }
    await page.getByTestId('nav-hub').tap();
    await toKickoff(page);
    await tap(page, 'kickoff');
    await expect(page.getByTestId('score')).toBeVisible();
    problems.push(...(await layoutProblems(page, 'match')));
    expect(problems, problems.join('\n')).toEqual([]);
  });
}

/** Simulates the app going to the background and back (Android home button). */
async function setHidden(page: Page, hidden: boolean) {
  await page.evaluate((h) => {
    Object.defineProperty(document, 'hidden', { configurable: true, get: () => h });
    Object.defineProperty(document, 'visibilityState', {
      configurable: true,
      get: () => (h ? 'hidden' : 'visible'),
    });
    document.dispatchEvent(new Event('visibilitychange'));
  }, hidden);
}

test('going to the background writes the autosave, and the QTE waits for the player', async ({ page }) => {
  test.setTimeout(120_000);
  const suspends: string[] = [];
  const submits: string[] = [];
  page.on('request', (r) => {
    if (r.url().includes('/api/command') && (r.postData() ?? '').includes('"match_submit_qte"'))
      submits.push(r.postData()!);
  });
  page.on('response', async (r) => {
    if (!r.url().includes('/api/command') || !(r.request().postData() ?? '').includes('"suspend"')) return;
    const body = (await r.json().catch(() => null)) as { response?: { notice?: string | null } } | null;
    suspends.push(body?.response?.notice ?? 'none');
  });
  await startCareer(page, '77');
  await resolveEvents(page);
  await setHidden(page, true);
  await expect.poll(() => suspends.length).toBe(1);
  expect(suspends[0]).toBe('notice.autosave_suspend');
  await setHidden(page, false);
  // The autosave now holds the current week.
  await page.getByTestId('nav-saves').tap();
  await idle(page);
  await expect(page.getByTestId('saves-table')).toContainText(/Autosave/);

  // During a QTE: background for longer than any QTE timeout, then come back.
  await page.getByTestId('nav-hub').tap();
  await toKickoff(page);
  await tap(page, 'kickoff');
  const finger = await Finger.on(page);
  for (let i = 0; i < 60; i++) {
    const inter = page.getByTestId('intervention');
    if (await inter.isVisible()) {
      await inter.locator('[data-testid^="action-"]').first().tap();
      await idle(page);
      if (
        await page
          .locator('[data-testid^="qte-"]')
          .isVisible({ timeout: 2000 })
          .catch(() => false)
      )
        break;
      continue;
    }
    const cont = page.getByTestId('result-continue');
    if (await cont.isVisible()) {
      await cont.tap();
      await idle(page);
      continue;
    }
    if (await page.getByTestId('see-report').isVisible()) break;
    await page.waitForTimeout(200);
  }
  const qte = page.locator('[data-testid^="qte-"]');
  await expect(qte).toBeVisible();
  await page.locator('.qte-host canvas').waitFor();
  // A finger is down when the app is interrupted: nothing must be submitted.
  const c = await scenePoint(page, 320, 150);
  const kind = (await qte.getAttribute('data-testid'))!;
  // The engine no longer serves the plain `power` QTE in a match (FOO-6/7/8): the
  // finger goes down on the kinds that read a held press. A tap-only kind
  // (timing, contact, save...) would submit on contact, so it is left alone.
  const holds = HOLD.some((k) => kind === `qte-${k}`);
  test.info().annotations.push({ type: 'interrupted-qte', description: `${kind} (finger down: ${holds})` });
  if (holds) await finger.press(c.x, c.y);
  const before = submits.length;
  await setHidden(page, true);
  // Longer than any QTE timeout: the clock is frozen, nothing may be submitted.
  await page.waitForTimeout(6_000);
  await expect(qte).toBeVisible();
  if (holds) await finger.lift();
  await setHidden(page, false);
  await page.waitForTimeout(300);
  expect(submits.length, 'no measure sent while the app was interrupted').toBe(before);
  await expect(qte).toBeVisible();
  // Match states are not saved in the background (engine rule).
  expect(suspends.at(-1)).toBe('none');
  await expect(qte).toBeVisible();
});

test('the Android back button navigates inside the app', async ({ page }) => {
  await page.goto('/');
  await page.getByTestId('new-career').tap();
  await expect(page.getByTestId('first-name')).toBeVisible();
  await page.evaluate(() => history.back());
  await expect(page.getByTestId('new-career')).toBeVisible();

  await startCareer(page, '12');
  await resolveEvents(page);
  await page.getByTestId('nav-journal').tap();
  await expect(page.getByTestId('nav-journal')).toHaveAttribute('aria-current', 'page');
  await page.evaluate(() => history.back());
  await expect(page.getByTestId('nav-hub')).toHaveAttribute('aria-current', 'page');
  // Still in the game, and a second visit to a page can be left the same way.
  await page.getByTestId('nav-club').tap();
  await page.evaluate(() => history.back());
  await expect(page.getByTestId('nav-hub')).toHaveAttribute('aria-current', 'page');
});

// Deterministic bench (dev-only /?qte-lab=<kind>): every QTE kind by touch.
const LAB: Partial<Record<QteSpec['kind'], QteSpec>> = {
  timing: {
    kind: 'timing',
    difficulty: 0.4,
    window_ms: 90,
    duration_ms: 1400,
    sequence: [],
    target_power: 0.6,
    drift: 0.1,
    untimed: false,
    charge_ms: 0,
    defence: null,
    cue: null,
  },
  direction: {
    kind: 'direction',
    difficulty: 0.4,
    window_ms: 90,
    duration_ms: 3200,
    sequence: [],
    target_power: 0.6,
    drift: 0.1,
    untimed: false,
    charge_ms: 0,
    defence: null,
    cue: null,
  },
  sequence: {
    kind: 'sequence',
    difficulty: 0.4,
    window_ms: 90,
    duration_ms: 6000,
    sequence: ['up', 'left', 'down', 'right'],
    target_power: 0.6,
    drift: 0.1,
    untimed: false,
    charge_ms: 0,
    defence: null,
    cue: null,
  },
  power: {
    kind: 'power',
    difficulty: 0.4,
    window_ms: 90,
    duration_ms: 1500,
    sequence: [],
    target_power: 0.6,
    drift: 0.1,
    untimed: false,
    charge_ms: 0,
    defence: null,
    cue: null,
  },
};

async function labResult(page: Page): Promise<QteInput> {
  const out = page.getByTestId('qte-lab-result');
  await expect(out).not.toBeEmpty({ timeout: 10_000 });
  return JSON.parse(await out.innerText()) as QteInput;
}

for (const kind of ['timing', 'direction', 'sequence', 'power'] as const) {
  test(`QTE bench: ${kind} is playable with the finger`, async ({ page }) => {
    await page.goto(`/?qte-lab=${kind}`);
    const finger = await Finger.on(page);
    const t0 = Date.now();
    await playQteByTouch(page, finger, LAB[kind]!);
    const input = await labResult(page);
    const spec = LAB[kind]!;
    expect(input.kind).toBe(kind);
    // Resolved by the gesture, well before the QTE's own timeout.
    if (input.kind === 'timing') expect(Math.abs(input.error_ms)).toBeLessThan(spec.duration_ms);
    if (input.kind === 'direction') {
      expect(input.zone).toBe(0);
      expect(Date.now() - t0).toBeLessThan(spec.duration_ms);
    }
    if (input.kind === 'sequence') expect([input.correct, input.total]).toEqual([4, 4]);
    if (input.kind === 'power') expect(Math.abs(input.power - spec.target_power)).toBeLessThan(0.25);
  });
}

// Kinds that read a held press (the engine serves no plain `power` in a match since
// FOO-6/7/8). Tap-only kinds (timing, contact, save...) act on contact and cannot show
// that an interrupted press is dropped.
const HOLD = ['strike', 'penalty', 'pass', 'control', 'distribution', 'aerial', 'rush_out'];

// A held press interrupted by the background is dropped, not submitted. The
// engine no longer serves the plain `power` QTE in a match (FOO-6/7/8), so the
// bench also covers `strike`, a hold kind of the real match: the kind under
// test is fixed here, never left to the engine's draw.
for (const kind of ['power', 'strike'] as const) {
  test(`QTE bench: a ${kind} hold interrupted by the background is dropped, not submitted`, async ({
    page,
  }) => {
    await page.goto(`/?qte-lab=${kind}`);
    const finger = await Finger.on(page);
    await page.locator('.qte-host canvas').waitFor();
    const host = page.locator('.qte-host');
    const c = await scenePoint(page, 320, 150);
    await finger.press(c.x, c.y);
    // The scene itself reports that a press is in progress: the finger is really down.
    await expect(host).toHaveAttribute('data-held', 'true');
    test.info().annotations.push({ type: 'interrupted-qte', description: `${kind} (finger down: true)` });
    await page.waitForTimeout(300);
    await setHidden(page, true);
    // The background drops the press at once, before anything else happens.
    await expect(host).toHaveAttribute('data-held', 'false');
    // Longer than the QTE timeout: the clock is frozen.
    await page.waitForTimeout(8_000);
    await finger.lift();
    await expect(page.getByTestId('qte-lab-result')).toBeEmpty();
    await setHidden(page, false);
    await page.waitForTimeout(300);
    await expect(page.getByTestId('qte-lab-result')).toBeEmpty();
    // The player can play it again from scratch.
    await finger.press(c.x, c.y);
    await page.waitForTimeout(900);
    await finger.lift();
    const input = await labResult(page);
    expect(input.kind).toBe(kind);
    expect(input.kind === 'power' || input.kind === 'strike' ? input.power > 0 : false).toBe(true);
  });
}
