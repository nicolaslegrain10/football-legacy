import { expect, test } from '@playwright/test';

// FOO-11 (partial): no raster asset is shipped yet, so the gallery must show the SVG fallback
// for all 11 scenes, with no external request, with a measured memory footprint of zero.

const SCENES = [
  'strike',
  'dribble',
  'header',
  'penalty',
  'press',
  'tackle',
  'dive',
  'throw',
  'celebrate',
  'eye',
  'faceoff',
];

test('the gallery falls back to the SVG scenes without any external request', async ({ page }) => {
  const external: string[] = [];
  page.on('request', (r) => {
    if (!r.url().startsWith('http://localhost:5173') && !r.url().startsWith('data:')) external.push(r.url());
  });
  await page.goto('/?gallery');
  await expect(page.getByTestId('gallery-strike')).toBeVisible();
  for (const s of SCENES) {
    const fig = page.getByTestId(`gallery-${s}`);
    await expect(fig.locator('[data-render="svg"]')).toHaveCount(1);
    await expect(fig.locator('[data-render="art"]')).toHaveCount(0);
    await expect(fig).toContainText('svg fallback');
  }
  await expect(page.getByTestId('gallery-memory')).toContainText('art scenes: 0/11');
  await expect(page.getByTestId('gallery-memory')).toContainText('decoded: 0.0 MB');
  expect(external).toEqual([]);
});

test('reduced motion keeps the fallback and shows no particles', async ({ page }) => {
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.goto('/?gallery');
  await expect(page.getByTestId('gallery-dive').locator('svg')).toBeVisible();
  await expect(page.getByTestId('art-particles')).toHaveCount(0);
});
