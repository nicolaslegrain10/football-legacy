import { expect, test, type Locator, type Page } from '@playwright/test';

// FOO-28: the decisive actions and the player's identity stay on screen from
// 1280×720 upwards, at 100 % and 130 % text size (WCAG 1.4.4 and 1.4.10).

async function idle(page: Page) {
  await page.waitForFunction(() => document.body.dataset.busy !== 'true');
  await page.waitForTimeout(50);
}

/** Display preferences are read from local storage when the app starts. */
async function usePrefs(page: Page, prefs: { lang: 'fr' | 'en'; textScale: number }) {
  await page.addInitScript((p) => {
    localStorage.setItem('fl.prefs', JSON.stringify({ ...p, reducedMotion: true }));
  }, prefs);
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

async function newCareer(page: Page, seed: string) {
  await page.goto('/');
  await page.getByTestId('new-career').click();
  await page.getByTestId('first-name').fill('Eliott');
  await page.getByTestId('last-name').fill('Vanderhaegen-Delacroix');
  await page.getByTestId('seed').fill(seed);
  await page.getByTestId('start-career').click();
  await resolveEvents(page);
}

async function kickoff(page: Page) {
  for (let i = 0; i < 6 && !(await page.getByTestId('kickoff').isVisible()); i++) {
    await resolveEvents(page);
    await page.getByTestId('advance-week').click();
    await idle(page);
  }
  await page.getByTestId('kickoff').click();
  await idle(page);
}

/** Every scrolling region is at its origin and the box lies inside the window. */
async function expectInViewport(page: Page, el: Locator, what: string) {
  const vp = page.viewportSize()!;
  const box = await el.boundingBox();
  expect(box, `${what}: not rendered`).not.toBeNull();
  const scrolled = await page.evaluate(() =>
    [document.scrollingElement!, ...document.querySelectorAll('main, .match-main, .rail')]
      .filter((e) => e.scrollTop > 0)
      .map((e) => e.className || e.tagName),
  );
  expect(scrolled, `${what}: page scrolled`).toEqual([]);
  expect(box!.y, `${what}: top`).toBeGreaterThanOrEqual(0);
  expect(box!.x, `${what}: left`).toBeGreaterThanOrEqual(0);
  expect(box!.y + box!.height, `${what}: bottom (${JSON.stringify(box)})`).toBeLessThanOrEqual(vp.height);
  expect(box!.x + box!.width, `${what}: right`).toBeLessThanOrEqual(vp.width);
}

async function expectNoHorizontalScroll(page: Page) {
  const overflowing = await page.evaluate(() =>
    [document.scrollingElement!, ...document.querySelectorAll('main, .match-main, .rail, .feed')]
      .filter((e) => e.scrollWidth > e.clientWidth + 1)
      .map((e) => `${e.className || e.tagName} ${e.scrollWidth}>${e.clientWidth}`),
  );
  expect(overflowing, 'horizontal scroll').toEqual([]);
}

/** Plays the intervention on screen (first choice, automatic execution) and returns to the next one. */
async function playThrough(page: Page) {
  await page.locator('[data-testid^="action-"]').first().click();
  await idle(page);
  for (let i = 0; i < 20; i++) {
    if (await page.getByTestId('intervention').isVisible()) return true;
    if (await page.getByTestId('see-report').isVisible()) return false;
    const auto = page.locator('[data-testid^="qte-"] button');
    if (await auto.isVisible()) await auto.click();
    else if (await page.getByTestId('result-continue').isVisible()) {
      const label = await page.getByTestId('result-continue').innerText();
      await page.getByTestId('result-continue').click();
      if (/résumé|report/i.test(label)) return false;
    } else await page.waitForTimeout(200);
    await idle(page);
  }
  return false;
}

for (const textScale of [1, 1.3]) {
  test(`intervention: every choice is visible without scrolling at 1280×720, text ${textScale * 100} %`, async ({
    page,
  }, info) => {
    test.setTimeout(150_000);
    await usePrefs(page, { lang: 'fr', textScale });
    await newCareer(page, '4242');
    await kickoff(page);
    await expect(page.getByTestId('intervention')).toBeVisible({ timeout: 20_000 });
    let checked = 0;
    let maxTags = 0;
    do {
      const inter = page.getByTestId('intervention');
      maxTags = Math.max(maxTags, await inter.locator('.tags li').count());
      const actions = inter.locator('[data-testid^="action-"]');
      const n = await actions.count();
      expect(n).toBeGreaterThan(0);
      for (let i = 0; i < n; i++) await expectInViewport(page, actions.nth(i), `choice ${i + 1}/${n}`);
      await expectNoHorizontalScroll(page);
      if (checked === 0)
        await info.attach(`intervention-1280x720-${textScale * 100}`, {
          body: await page.screenshot(),
          contentType: 'image/png',
        });
      checked++;
    } while (checked < 3 && (await playThrough(page)));
    info.annotations.push({
      type: 'interventions',
      description: `${checked} checked, up to ${maxTags} tags`,
    });
  });
}

test('intervention, long English text at 130 %: first choice visible, no horizontal scroll', async ({
  page,
}, info) => {
  test.setTimeout(150_000);
  await usePrefs(page, { lang: 'en', textScale: 1.3 });
  await newCareer(page, '31');
  await kickoff(page);
  await expect(page.getByTestId('intervention')).toBeVisible({ timeout: 20_000 });
  let checked = 0;
  let maxTags = 0;
  do {
    const inter = page.getByTestId('intervention');
    maxTags = Math.max(maxTags, await inter.locator('.tags li').count());
    await expectInViewport(page, inter.locator('[data-testid^="action-"]').first(), 'first choice');
    await expectNoHorizontalScroll(page);
    checked++;
  } while (checked < 4 && (await playThrough(page)));
  info.annotations.push({ type: 'interventions', description: `${checked} checked, up to ${maxTags} tags` });
});

test('week page at 1280×720: the shirt meta is visible at 130 % and "advance" without scrolling', async ({
  page,
}, info) => {
  await usePrefs(page, { lang: 'fr', textScale: 1.3 });
  await newCareer(page, '77');
  const meta = page.locator('.shirt .meta');
  await expect(meta).toBeVisible();
  // Not clipped by the shirt (overflow: hidden) nor by the rail.
  const clipped = await meta.evaluate((el) => {
    const r = el.getBoundingClientRect();
    const shirt = el.closest('.shirt')!.getBoundingClientRect();
    return r.bottom > shirt.bottom + 0.5 || r.bottom > window.innerHeight;
  });
  expect(clipped, 'shirt meta clipped').toBe(false);
  await expectInViewport(page, page.getByTestId('advance-week'), 'advance week (130 %)');
  await expectNoHorizontalScroll(page);
  await info.attach('hub-1280x720-130', { body: await page.screenshot(), contentType: 'image/png' });
});

test('week page at 1280×720, text 100 %: "advance" is visible without scrolling', async ({ page }) => {
  await usePrefs(page, { lang: 'fr', textScale: 1 });
  await newCareer(page, '77');
  await expectInViewport(page, page.getByTestId('advance-week'), 'advance week');
});

test('reference captures at 1920×1080', async ({ page }, info) => {
  test.setTimeout(150_000);
  await page.setViewportSize({ width: 1920, height: 1080 });
  await usePrefs(page, { lang: 'fr', textScale: 1 });
  await newCareer(page, '4242');
  await expectInViewport(page, page.getByTestId('advance-week'), 'advance week');
  await info.attach('hub-1920x1080', { body: await page.screenshot(), contentType: 'image/png' });
  await kickoff(page);
  const inter = page.getByTestId('intervention');
  await expect(inter).toBeVisible({ timeout: 20_000 });
  const actions = inter.locator('[data-testid^="action-"]');
  for (let i = 0; i < (await actions.count()); i++)
    await expectInViewport(page, actions.nth(i), `choice ${i + 1}`);
  await info.attach('intervention-1920x1080', { body: await page.screenshot(), contentType: 'image/png' });
});
