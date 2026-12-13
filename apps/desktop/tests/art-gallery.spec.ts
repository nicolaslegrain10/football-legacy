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

test('the gallery falls back to the SVG scenes without any external request', async ({ page, baseURL }) => {
  const external: string[] = [];
  const origin = new URL(baseURL ?? 'http://localhost:5173').origin;
  page.on('request', (r) => {
    if (!r.url().startsWith(origin) && !r.url().startsWith('data:')) external.push(r.url());
  });
  await page.goto('/?gallery');
  await expect(page.getByTestId('gallery-strike')).toBeVisible();
  for (const s of SCENES) {
    const fig = page.getByTestId(`gallery-${s}`);
    // Scenes are mounted only while visible (memory budget).
    await fig.scrollIntoViewIfNeeded();
    await expect(fig.locator('[data-render="svg"]')).toHaveCount(1);
    await expect(fig.locator('[data-render="art"]')).toHaveCount(0);
    await expect(fig).toContainText('svg fallback');
  }
  await expect(page.getByTestId('gallery-memory')).toContainText('art scenes: 0/11');
  await expect(page.getByTestId('gallery-memory')).toContainText('(w×h×4): 0.0 MB');
  expect(external).toEqual([]);
});

test('the SVG fallback holds under reduced motion', async ({ page }) => {
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.goto('/?gallery');
  await expect(page.getByTestId('gallery-dive').locator('[data-render="svg"]')).toBeVisible();
});

// The fixture scene is an in-memory raster scene (flat colours, not artwork): it makes the
// motion settings observable even though no asset ships yet.
test('a raster scene has parallax and particles, and loses them under reduced motion', async ({ page }) => {
  await page.goto('/?gallery&fixture');
  const scene = page.getByTestId('gallery-fixture').locator('[data-render="art"]');
  await expect(scene).toHaveAttribute('data-parallax', 'on');
  expect(await page.getByTestId('art-particles').locator('span').count()).toBeGreaterThan(0);

  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.goto('/?gallery&fixture');
  await expect(scene).toHaveAttribute('data-parallax', 'off');
  await expect(page.getByTestId('art-particles')).toHaveCount(0);
});
