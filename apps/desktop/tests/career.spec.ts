import { expect, test, type Page } from '@playwright/test';
import type { Command, GameView, NewCareerInput } from '@fl/game-contracts';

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

test('create a career, train, play a match with a QTE, save and reload', async ({ page }) => {
  test.setTimeout(180_000);
  if (process.env.E2E_TRACE)
    page.on('request', (r) => r.url().includes('/api/') && console.log('CMD', r.postData()?.slice(0, 80)));
  await page.goto('/');
  await page.getByTestId('new-career').click();
  await page.getByTestId('first-name').fill('Léo');
  await page.getByTestId('last-name').fill('Martin');
  await page.getByTestId('seed').fill('4242');
  await click(page, 'start-career');

  // First-day event, with consequences shown afterwards.
  await expect(page.getByRole('dialog')).toBeVisible();
  await resolveEvents(page);
  await expect(page.getByTestId('event-outcome')).toBeVisible();

  // Week 1: training only, observable progress.
  await page.getByTestId('focus-finishing').click();
  await click(page, 'advance-week');
  await expect(page.getByTestId('training-report')).toBeVisible();

  // Advance until match week.
  for (let i = 0; i < 4 && !(await page.getByTestId('kickoff').isVisible()); i++) {
    await resolveEvents(page);
    await click(page, 'advance-week');
  }
  await expect(page.getByTestId('kickoff')).toBeVisible();
  await click(page, 'kickoff');

  // Play interventions with real QTEs until full time (FOO-5: about one key
  // moment every 9 minutes on the pitch, shown as played/target).
  let qtePlayed = 0;
  let timingChecked = 0;
  let qteCount = '';
  const counter = page.getByTestId('qtes-played');
  for (let i = 0; i < 200; i++) {
    if (await counter.isVisible()) qteCount = await counter.innerText();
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
      const withQte = inter.locator('[data-testid^="action-"]');
      await withQte.first().click();
      await idle(page);
      const qte = page.locator('[data-testid^="qte-"]');
      if (await qte.isVisible({ timeout: 2000 }).catch(() => false)) {
        await page.waitForTimeout(400);
        const kind = await qte.getAttribute('data-testid');
        if (kind === 'qte-timing' && timingChecked === 0) {
          // FOO-30: reference capture of the timing QTE, then textual feedback at the press.
          await qte.locator('canvas').screenshot({ path: test.info().outputPath('qte-timing.png') });
          await page.keyboard.press('Space');
          await expect(page.getByTestId('timing-feedback')).toHaveText(/^(Tôt|Tard|Parfait)$/, {
            timeout: 1000,
          });
          timingChecked++;
        }
        await page.keyboard.press('ArrowUp');
        await page.keyboard.press('Space');
        await page.keyboard.press('ArrowLeft');
        await page.keyboard.press('ArrowRight');
        await page.keyboard.press('ArrowDown');
        await page.keyboard.press('ArrowUp');
        await expect(qte).toBeHidden({ timeout: 15_000 });
        await idle(page);
        qtePlayed++;
      }
      continue;
    }
    await page.waitForTimeout(200);
  }
  if (await page.getByTestId('see-report').isVisible()) await page.getByTestId('see-report').click();
  await expect(page.getByRole('heading', { name: /Résumé du match/ })).toBeVisible();
  test.info().annotations.push({ type: 'qte-timing-feedback', description: String(timingChecked) });
  test.info().annotations.push({ type: 'qte', description: `${qtePlayed} (${qteCount})` });
  // Every planned QTE was offered and played, none outside the time on the pitch.
  const [played, target] = (qteCount.match(/(\d+)\/(\d+)/) ?? []).slice(1).map(Number);
  expect(qteCount).toMatch(/\d+\/\d+/);
  expect(played).toBe(target);
  expect(qtePlayed).toBe(target);
  expect(target).toBeGreaterThanOrEqual(1);
  await page.getByTestId('finish-match').click();

  // Save, play on, reload: state restored.
  await page.getByTestId('nav-saves').click();
  const label = `E2E-${Date.now()}`;
  await page.getByTestId('save-label').fill(label);
  await page.getByTestId('save-button').click();
  await expect(page.getByTestId('saves-table')).toContainText(label);
  // Export the save, then import the exported file back.
  const row = page.getByRole('row', { name: new RegExp(label) });
  const [download] = await Promise.all([
    page.waitForEvent('download'),
    row.getByRole('button', { name: 'Exporter' }).click(),
  ]);
  const fs = await import('node:fs/promises');
  const buffer = await fs.readFile((await download.path())!);
  await page
    .getByTestId('import-file')
    .setInputFiles({ name: download.suggestedFilename(), mimeType: 'application/json', buffer });
  await idle(page);
  await expect(page.getByTestId('saves-table').getByRole('row', { name: new RegExp(label) })).toHaveCount(2);
  await page.getByTestId('nav-hub').click();
  const weekBefore = await page.locator('.rail .date').innerText();
  await resolveEvents(page);
  await click(page, 'advance-week');
  // Reload the app: title screen, then load the manual save.
  await page.goto('/');
  await page.getByRole('button', { name: 'Charger une partie' }).click();
  await page
    .getByRole('row', { name: new RegExp(label) })
    .first()
    .getByRole('button', { name: 'Charger' })
    .click();
  await idle(page);
  await expect(page.locator('.rail .date')).toHaveText(weekBefore);

  // Journal records the first match.
  await page.getByTestId('nav-journal').click();
  await expect(page.getByTestId('journal')).toContainText(/Premier match|Signature/);
});

test('accessibility mode resolves QTEs from attributes', async ({ page }) => {
  await page.goto('/');
  await page.getByTestId('new-career').click();
  await page.getByTestId('first-name').fill('Ana');
  await page.getByTestId('last-name').fill('Diallo');
  await page.getByTestId('seed').fill('77');
  await click(page, 'start-career');
  await resolveEvents(page);
  await page.getByTestId('nav-settings').click();
  await page.getByTestId('auto-qte').click();
  await idle(page);
  await expect(page.getByTestId('auto-qte')).toBeChecked();
  await page.getByTestId('nav-hub').click();
  for (let i = 0; i < 5 && !(await page.getByTestId('kickoff').isVisible()); i++) {
    await resolveEvents(page);
    await click(page, 'advance-week');
  }
  await click(page, 'kickoff');
  // With automatic resolution the match runs to full time without any QTE.
  await expect(page.getByTestId('score')).toBeVisible();
  await expect(page.locator('[data-testid^="qte-"]')).toHaveCount(0);
  await expect(page.getByTestId('intervention')).toHaveCount(0);
});

test('fast-forward to the end of the season', async ({ page }) => {
  await page.goto('/');
  await page.getByTestId('new-career').click();
  await page.getByTestId('first-name').fill('Sam');
  await page.getByTestId('last-name').fill('Petit');
  await page.getByTestId('seed').fill('123');
  await click(page, 'start-career');
  for (let i = 0; i < 25 && !(await page.getByTestId('next-season').isVisible()); i++) {
    await resolveEvents(page);
    await click(page, 'until-season_end');
  }
  await expect(page.getByRole('heading', { name: /Bilan de la saison 1/ })).toBeVisible();
  // The national team panel is shown (tournaments start with the U17 age group).
  await page.getByTestId('nav-player').click();
  await expect(page.getByTestId('national-team')).toContainText('France');
  // Life page: the rival from the first season and his head-to-head record.
  await page.getByTestId('nav-life').click();
  await expect(page.getByTestId('rival')).toBeVisible();
  await expect(page.getByTestId('head-to-head')).toContainText(/victoire/);
  // Journal page: the biography is written from the simulated season.
  await page.getByTestId('nav-journal').click();
  await expect(page.getByTestId('biography')).toContainText('US Bellerive');
  await page.getByTestId('nav-league').click();
  await expect(page.locator('table.data').first()).toContainText('6');
});

test('controls can be remapped and are kept', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Paramètres' }).click();
  await page.getByTestId('remap-action').click();
  await page.keyboard.press('KeyX');
  await expect(page.getByText('KeyX')).toBeVisible();
  await page.reload();
  await page.getByRole('button', { name: 'Paramètres' }).click();
  await expect(page.getByText('KeyX')).toBeVisible();
});

test('the nationality list comes from the engine catalog', async ({ page }) => {
  await page.goto('/');
  await page.getByTestId('new-career').click();
  // Order of game-data/countries/countries.json, labels from the fr localization.
  await expect(page.getByTestId('nationality').locator('option')).toHaveText([
    'France',
    'Belgique',
    'Suisse',
    'Canada',
    'Sénégal',
    'Maroc',
    'Portugal',
    "Côte d'Ivoire",
    'Algérie',
    'Cameroun',
  ]);
});

test('a goalkeeper career gets goalkeeper interventions', async ({ page }) => {
  await page.goto('/');
  await page.getByTestId('new-career').click();
  await page.getByTestId('first-name').fill('Yanis');
  await page.getByTestId('last-name').fill('Robin');
  await page.locator('select').nth(1).selectOption('gk');
  await page.getByTestId('seed').fill('8');
  await click(page, 'start-career');
  let keeperActions = 0;
  for (let i = 0; i < 80 && keeperActions === 0; i++) {
    await resolveEvents(page);
    if (await page.getByTestId('advance-week').isVisible()) await click(page, 'advance-week');
    else if (await page.getByTestId('kickoff').isVisible()) await click(page, 'kickoff');
    else if (await page.getByTestId('intervention').isVisible()) {
      const ids = await page
        .locator('[data-testid^="action-"]')
        .evaluateAll((els) => els.map((e) => e.getAttribute('data-testid')));
      if (ids.some((x) => /dive|rush_out|claim|punch|quick_throw/.test(x ?? ''))) keeperActions++;
      await page.getByTestId('simulate-rest').click();
      await idle(page);
    } else if (await page.getByTestId('result-continue').isVisible()) await click(page, 'result-continue');
    else if (await page.getByTestId('see-report').isVisible()) await click(page, 'see-report');
    else if (await page.getByTestId('finish-match').isVisible()) await click(page, 'finish-match');
    else if (await page.getByTestId('next-season').isVisible()) break;
  }
  expect(keeperActions).toBeGreaterThan(0);
});

async function fixtureCommand(page: Page, body: Command): Promise<GameView> {
  const r = await page.request.post('/api/command', { data: body });
  const env = (await r.json()) as { ok: boolean; response?: { view: GameView }; error?: unknown };
  if (!env.ok || !env.response?.view) throw new Error(JSON.stringify(env.error));
  return env.response.view;
}

function fixtureInput(seed: number): NewCareerInput {
  return {
    first_name: 'Noa',
    last_name: 'Faure',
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
      involvement: 'normal',
      qte_assist: false,
      untimed_qte: false,
      auto_qte: true,
      language: 'fr',
      replay_speed: 'normal',
    },
  };
}

test('a deterministic 2–1 youth match plays all eight QTEs in automatic mode', async ({ page }) => {
  let v = await fixtureCommand(page, { type: 'new_career', input: fixtureInput(291) });
  for (let i = 0; i < 12 && v.phase !== 'pre_match'; i++) {
    if (v.pending_event) {
      const choice = v.pending_event.choices.find((c) => c.available);
      if (!choice) throw new Error('No available choice in the 2–1 fixture');
      v = await fixtureCommand(page, { type: 'resolve_event', choice: choice.id });
    } else {
      expect(v.phase).toBe('week');
      v = await fixtureCommand(page, { type: 'advance_until', target: 'next_match' });
    }
  }
  expect(v.phase).toBe('pre_match');

  await page.goto('/');
  await click(page, 'continue');
  await click(page, 'kickoff');
  // FOO-49: the last result holds the replay; once acknowledged, the end of the match
  // unfolds and the final score is shown with the full-time panel.
  await click(page, 'result-continue');
  await expect(page.getByTestId('see-report')).toBeVisible({ timeout: 30_000 });
  await expect(page.getByTestId('score')).toContainText(/2\s*[–-]\s*1/);
  // Seed 291 gave 4–2 before the shared tactical state (FOO-9) changed the draws.
  await expect(page.getByTestId('qtes-played')).toContainText('8/8');
  await expect(page.getByTestId('simulate-rest')).toHaveCount(0);
});

/** Drives the engine through the bridge (fast) until `done` holds at a season review. */
async function driveCareer(page: Page, done: (v: GameView) => boolean, seeds: number[]): Promise<boolean> {
  const cmd = (body: Command) => fixtureCommand(page, body);
  for (const seed of seeds) {
    let v = await cmd({ type: 'new_career', input: fixtureInput(seed) });
    for (let i = 0; i < 500; i++) {
      if (v.phase === 'season_end') {
        if (done(v)) return true;
        if (v.protagonist.age >= 20) break;
        v = await cmd({ type: 'start_next_season' });
      } else if (v.pending_event) {
        const c = v.pending_event.choices.find((x) => x.available)!;
        v = await cmd({ type: 'resolve_event', choice: c.id });
      } else if (v.phase === 'pre_match') {
        // Fast-forward can stop when an injury is discovered on match week.
        // Resume through the regular commands rather than advancing from the wrong phase.
        v = await cmd({ type: 'start_match' });
      } else if (v.phase === 'match') {
        v = await cmd({ type: 'match_simulate_rest' });
      } else if (v.phase === 'post_match') {
        v = await cmd({ type: 'finish_match' });
      } else if (v.phase === 'week') {
        v = await cmd({ type: 'advance_until', target: 'season_end' });
      } else {
        throw new Error(`Unexpected phase while driving season: ${v.phase}`);
      }
    }
  }
  return false;
}

test('first professional contract: offers, negotiation and signature', async ({ page }) => {
  test.setTimeout(180_000);
  const found = await driveCareer(
    page,
    (v) => v.protagonist.age >= 17 && v.contract.offers.some((o) => o.status === 'open'),
    [11, 21, 31, 41, 51, 61],
  );
  expect(found).toBe(true);

  await page.goto('/');
  await page.getByTestId('continue').click();
  await idle(page);
  await expect(page.getByTestId('offers-callout')).toBeVisible();
  await click(page, 'see-offers');
  const offer = page.locator('[data-testid^="offer-"]').first();
  await expect(offer).toBeVisible();
  const id = (await offer.getAttribute('data-testid'))!.replace('offer-', '');
  // Ask for a little more money: the club agrees or counters.
  const wage = page.getByTestId(`ask-wage-${id}`);
  await wage.fill(String(Number(await wage.inputValue()) + 100));
  await click(page, `ask-${id}`);
  await expect(page.getByTestId(`offer-${id}`).locator('details')).toBeVisible();
  if (await page.getByTestId(`sign-${id}`).isVisible()) await click(page, `sign-${id}`);
  await expect(page.getByTestId('current-contract')).toBeVisible();
  await page.getByTestId('nav-journal').click();
  await expect(page.getByTestId('journal')).toContainText(/Premier contrat|Contrat signé/);
});

test('senior divisions: league page shows the pyramid, the zones and the leagues abroad', async ({
  page,
}) => {
  test.setTimeout(180_000);
  expect(await driveCareer(page, (v) => v.league.tier > 0, [11])).toBe(true);
  await page.goto('/');
  await page.getByTestId('continue').click();
  await idle(page);
  await page.getByTestId('nav-league').click();
  await expect(page.locator('tr.zone-up, tr.zone-down').first()).toBeVisible();
  const others = page.locator('[data-testid^="division-"]');
  await expect(others).toHaveCount(2);
  // Leagues abroad (statistical simulation level) are listed too.
  await expect(page.locator('[data-testid^="abroad-"]')).toHaveCount(2);
  await others.first().locator('summary').click();
  await expect(others.first().locator('table')).toBeVisible();
});

test('the Hall of Fame is reachable from the title screen', async ({ page }) => {
  await page.goto('/');
  await page.getByTestId('hall-of-fame-button').click();
  await expect(page.getByRole('heading', { name: 'Hall of Fame' })).toBeVisible();
});

test('oversized or damaged save files are refused with a clear message', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Charger une partie' }).click();
  const input = page.getByTestId('import-file');
  // Over 16 MiB: refused by the UI before reading the file.
  await input.setInputFiles({
    name: 'huge.json',
    mimeType: 'application/json',
    buffer: Buffer.alloc(16 * 1024 * 1024 + 1, 0x20),
  });
  await expect(page.locator('.toasts')).toContainText(
    'Ce fichier est trop volumineux pour être une sauvegarde.',
  );
  // Damaged file: the engine answers save_corrupted, and keeps answering.
  await input.setInputFiles({
    name: 'damaged.json',
    mimeType: 'application/json',
    buffer: Buffer.from('{"state_format":1}'),
  });
  await idle(page);
  await expect(page.locator('.toasts')).toContainText('Sauvegarde endommagée');
  await expect(page.getByRole('row', { name: /damaged|huge/ })).toHaveCount(0);
});
