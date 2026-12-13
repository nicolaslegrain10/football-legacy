import { expect, test, type Page } from '@playwright/test';

// FOO-31: the season review protects open offers before the next season.

async function idle(page: Page) {
  await page.waitForFunction(() => document.body.dataset.busy !== 'true');
  await page.waitForTimeout(50);
}

type View = {
  phase: string;
  date: { season: number };
  pending_event: { choices: { id: string; available: boolean }[] } | null;
  contract: { offers: { status: string }[] };
};

/** Drives the engine through the bridge (fast) to the first season review with an open contract offer. */
async function reachOpenOffer(page: Page, seed: number): Promise<View | null> {
  const cmd = async (body: object): Promise<View> => {
    const r = await page.request.post('/api/command', { data: body });
    const env = (await r.json()) as { ok: boolean; response?: { view: View }; error?: unknown };
    if (!env.ok) throw new Error(JSON.stringify(env.error));
    return env.response!.view;
  };
  let v = await cmd({
    type: 'new_career',
    input: {
      first_name: 'Inès',
      last_name: 'Garnier',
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
    },
  });
  for (let i = 0; i < 500; i++) {
    if (v.phase === 'season_end') {
      if (v.contract.offers.some((o) => o.status === 'open')) return v;
      if (v.date.season >= 8) return null;
      v = await cmd({ type: 'start_next_season' });
    } else if (v.pending_event) {
      const c = v.pending_event.choices.find((x) => x.available)!;
      v = await cmd({ type: 'resolve_event', choice: c.id });
    } else if (v.phase === 'pre_match') {
      // Fast-forward can stop on match week (an injury is discovered): resume
      // through the regular commands, as the career spec does.
      v = await cmd({ type: 'start_match' });
    } else if (v.phase === 'match') {
      v = await cmd({ type: 'match_simulate_rest' });
    } else if (v.phase === 'post_match') {
      v = await cmd({ type: 'finish_match' });
    } else {
      v = await cmd({ type: 'advance_until', target: 'season_end' });
    }
  }
  return null;
}

test('open offers: next season asks for a confirmation (seed 31)', async ({ page }) => {
  test.setTimeout(180_000);
  const v = await reachOpenOffer(page, 31);
  expect(v, 'seed 31 reaches a season review with an open contract offer').not.toBeNull();
  const season = v!.date.season;

  await page.goto('/');
  await page.getByTestId('continue').click();
  await idle(page);
  await expect(page.getByTestId('offers-callout')).toBeVisible();
  // The offers are the primary action; moving on is secondary.
  await expect(page.getByTestId('see-offers')).toHaveClass(/btn-primary/);
  await expect(page.getByTestId('next-season')).not.toHaveClass(/btn-primary/);

  // First click: a confirmation, nothing sent to the engine.
  const commands: string[] = [];
  page.on('request', (r) => {
    if (r.url().includes('/api/command')) commands.push(r.postData() ?? '');
  });
  await page.getByTestId('next-season').click();
  const dialog = page.getByRole('dialog');
  await expect(dialog).toBeVisible();
  await expect(page.getByTestId('expire-warning')).toHaveText(/offres? expirer/);
  await expect(page.getByTestId('expire-see-offers')).toBeFocused();
  expect(commands.filter((c) => c.includes('start_next_season'))).toEqual([]);

  // "See offers" leads to the contract page, the season is unchanged.
  await page.getByTestId('expire-see-offers').click();
  await expect(dialog).toBeHidden();
  await expect(page.locator('[data-testid^="offer-"]').first()).toBeVisible();
  expect(commands.filter((c) => c.includes('start_next_season'))).toEqual([]);

  // Back to the review: "Continue anyway" starts the next season.
  await page.getByTestId('nav-hub').click();
  await page.getByTestId('next-season').click();
  await page.getByTestId('expire-continue').click();
  await idle(page);
  // The confirmation is gone. The new season may open an event dialog of its
  // own (a transfer rumour on seed 31), so the generic dialog is not checked.
  await expect(page.getByTestId('expire-warning')).toBeHidden();
  await expect(page.getByTestId('next-season')).toBeHidden();
  expect(commands.filter((c) => c.includes('start_next_season'))).toHaveLength(1);
  const after = await page.request.post('/api/command', { data: { type: 'get_view' } });
  const env = (await after.json()) as { response: { view: View } };
  expect(env.response.view.date.season).toBe(season + 1);
});
