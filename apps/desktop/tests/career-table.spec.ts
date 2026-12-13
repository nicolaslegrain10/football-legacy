import { expect, test, type Page } from '@playwright/test';

// FOO-56: the "Career" tab of the Player page lists finished seasons.

async function idle(page: Page) {
  await page.waitForFunction(() => document.body.dataset.busy !== 'true');
  await page.waitForTimeout(50);
}

type View = {
  phase: string;
  pending_event: { choices: { id: string; available: boolean }[] } | null;
  career_table: { rows: { season: number }[] };
};

async function cmd(page: Page, body: object): Promise<View> {
  const r = await page.request.post('/api/command', { data: body });
  const env = (await r.json()) as { ok: boolean; response?: { view: View }; error?: unknown };
  if (!env.ok) throw new Error(JSON.stringify(env.error));
  return env.response!.view;
}

async function newCareer(page: Page, seed: number): Promise<View> {
  return cmd(page, {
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
      },
    },
  });
}

test('career tab: empty before the first season, one row after a full season (seed 31)', async ({ page }) => {
  test.setTimeout(180_000);
  let v = await newCareer(page, 31);
  expect(v.career_table.rows).toHaveLength(0);

  await page.goto('/');
  await page.getByTestId('continue').click();
  await idle(page);
  await page.getByTestId('nav-player').click();
  await page.getByTestId('player-tab-career').click();
  await expect(page.getByTestId('career-table-empty')).toBeVisible();

  for (let i = 0; i < 500 && v.phase !== 'season_end'; i++) {
    if (v.pending_event) {
      const c = v.pending_event.choices.find((x) => x.available)!;
      v = await cmd(page, { type: 'resolve_event', choice: c.id });
    } else if (v.phase === 'pre_match') {
      v = await cmd(page, { type: 'start_match' });
    } else if (v.phase === 'match') {
      v = await cmd(page, { type: 'match_simulate_rest' });
    } else if (v.phase === 'post_match') {
      v = await cmd(page, { type: 'finish_match' });
    } else {
      v = await cmd(page, { type: 'advance_until', target: 'season_end' });
    }
  }
  expect(v.phase).toBe('season_end');
  expect(v.career_table.rows).toHaveLength(1);

  await page.reload();
  await page.getByTestId('continue').click();
  await idle(page);
  await page.getByTestId('nav-player').click();
  await page.getByTestId('player-tab-career').click();
  await expect(page.getByTestId('career-row')).toHaveCount(1);
  await expect(page.getByTestId('career-total')).toBeVisible();
  await expect(page.getByTestId('career-records')).toBeVisible();
  await expect(page.getByRole('columnheader')).toHaveCount(10);
});
