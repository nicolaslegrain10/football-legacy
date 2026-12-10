import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, render, waitFor } from '@testing-library/react';
import type { SceneArt } from './artLoader';

// FOO-11 review: mounting all 11 scenes of 4 full-size layers (+ tint canvas) used to hold ~258 MB
// against a 96 MB budget. The live budget now refuses the scenes that do not fit.
const W = 1600;
const H = 960;
const layer = (n: string) => ({ url: `/x/${n}.webp`, width: W, height: H, bytes: W * H * 4 });

vi.mock('./artLoader', async (orig) => {
  const real = await orig<typeof import('./artLoader')>();
  return {
    ...real,
    hasArt: () => true,
    // Fake probe result: no file involved. Four layers + the canvas of the tinted figure.
    loadSceneArt: async (scene: string): Promise<SceneArt> => ({
      key: scene,
      layers: { bg: layer('bg'), figure: layer('figure'), fx: layer('fx'), shirt_mask: layer('mask') },
      bytes: 5 * W * H * 4,
    }),
  };
});

const { Illustration } = await import('./Illustration');
const { budget } = await import('./artLoader');
const { manifest } = await import('./artManifest');

afterEach(cleanup);

describe('mounted art stays within the memory budget', () => {
  it('mounts at most what fits and falls back to the SVG for the other scenes', async () => {
    expect(manifest.scenes.length).toBe(11);
    const { container } = render(
      <>
        {manifest.scenes.map((s) => (
          <Illustration key={s.id} scene={s.id} shirt="#2563eb" label={s.id} />
        ))}
      </>,
    );
    const fits = Math.floor(manifest.spec.memory_budget_bytes / (5 * W * H * 4));
    await waitFor(() => expect(container.querySelectorAll('[data-render="art"]').length).toBe(fits));
    expect(container.querySelectorAll('[data-render="svg"]').length).toBe(11 - fits);
    expect(budget.bytes).toBeLessThanOrEqual(manifest.spec.memory_budget_bytes);
    expect(budget.rejected).toBe(11 - fits);
  });

  it('does not reserve memory for an SVG shown beside the raster (forceSvg)', async () => {
    cleanup();
    const rejected = budget.rejected;
    const { container } = render(
      <>
        {manifest.scenes.slice(0, 3).map((s) => (
          <Illustration key={s.id} scene={s.id} shirt="#2563eb" label={`${s.id} svg`} forceSvg />
        ))}
      </>,
    );
    await new Promise((r) => setTimeout(r, 20));
    expect(container.querySelectorAll('[data-render="svg"]').length).toBe(3);
    expect(budget.bytes).toBe(0);
    expect(budget.rejected).toBe(rejected);
  });

  it('a raster scene and its forced-SVG copy cost one scene, so 3 scenes still fit', async () => {
    cleanup();
    const { container } = render(
      <>
        {manifest.scenes.slice(0, 4).map((s) => (
          <div key={s.id}>
            <Illustration scene={s.id} shirt="#2563eb" label={s.id} />
            <Illustration scene={s.id} shirt="#2563eb" label={`${s.id} svg`} forceSvg />
          </div>
        ))}
      </>,
    );
    await waitFor(() => expect(container.querySelectorAll('[data-render="art"]').length).toBe(3));
    expect(budget.scenes).toBe(3);
  });

  it('releases the memory when the scenes unmount', () => {
    cleanup();
    expect(budget.bytes).toBe(0);
  });
});
