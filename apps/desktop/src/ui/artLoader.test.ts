import { describe, expect, it } from 'vitest';
import { ArtBudget, ArtCache, loadSceneArt, resolveUrls } from './artLoader';
import { manifest, type ArtManifest } from './artManifest';

const prov = { author: 'a', tool: 't', license: 'l', date: '2026-12-10', no_distinctive_elements: true };
/** In-memory manifest and URLs: nothing is read from disk or shipped. */
function withArt(scenes: string[]): { m: ArtManifest; urls: Record<string, string> } {
  const m = structuredClone(manifest);
  const urls: Record<string, string> = {};
  for (const s of m.scenes.filter((x) => scenes.includes(x.id))) {
    for (const l of ['bg', 'figure', 'shirt_mask'] as const) {
      s.layers[l] = { file: `${s.id}/${l}.webp`, provenance: prov };
      urls[`${s.id}/${l}.webp`] = `/assets/${s.id}-${l}.webp`;
    }
  }
  return { m, urls };
}
const probe = async () => ({ width: 100, height: 60 });

describe('art loader', () => {
  it('returns null (SVG fallback) for every scene when the manifest has no asset', async () => {
    for (const s of manifest.scenes)
      expect(await loadSceneArt(s.id, undefined, { urls: {}, probe })).toBeNull();
  });

  it('falls back when a required layer is declared but not bundled', async () => {
    const { m, urls } = withArt(['strike']);
    delete urls['strike/figure.webp'];
    expect(await loadSceneArt('strike', undefined, { m, urls, probe })).toBeNull();
  });

  it('falls back when an image fails to load', async () => {
    const { m, urls } = withArt(['strike']);
    const failing = async () => {
      throw new Error('boom');
    };
    expect(await loadSceneArt('strike', undefined, { m, urls, probe: failing })).toBeNull();
  });

  it('loads the layers, measures decoded bytes and treats fx and the mask as optional', async () => {
    const { m, urls } = withArt(['strike']);
    const c = new ArtCache(1e9, 3);
    const art = await loadSceneArt('strike', undefined, { m, urls, probe, cache: c });
    expect(Object.keys(art!.layers).sort()).toEqual(['bg', 'figure', 'shirt_mask']);
    // 3 layers + the canvas that holds the tinted figure
    expect(art!.bytes).toBe(4 * 100 * 60 * 4);
    expect(resolveUrls(m, urls, 'strike')).not.toBeNull();
  });

  it('evicts the least recently used scene beyond the scene cap and the byte budget', async () => {
    const { m, urls } = withArt(['strike', 'dribble', 'header', 'press']);
    const c = new ArtCache(1e9, 2);
    for (const s of ['strike', 'dribble', 'header'] as const)
      await loadSceneArt(s, undefined, { m, urls, probe, cache: c });
    expect(c.size).toBe(2);
    expect(c.get('strike:')).toBeUndefined();
    const tiny = new ArtCache(4 * 100 * 60 * 4 + 1, 10);
    await loadSceneArt('strike', undefined, { m, urls, probe, cache: tiny });
    await loadSceneArt('press', undefined, { m, urls, probe, cache: tiny });
    expect(tiny.size).toBe(1);
    expect(tiny.bytes).toBeLessThanOrEqual(4 * 100 * 60 * 4 + 1);
  });

  it('counts a rival mask as one more decoded layer, still with a single tint canvas', async () => {
    const { m, urls } = withArt(['strike']);
    m.scenes.find((x) => x.id === 'strike')!.layers.rival_mask = {
      file: 'strike/rival_mask.webp',
      provenance: prov,
    };
    urls['strike/rival_mask.webp'] = '/assets/strike-rival.webp';
    const art = await loadSceneArt('strike', undefined, { m, urls, probe, cache: new ArtCache(1e9, 3) });
    expect(Object.keys(art!.layers)).toContain('rival_mask');
    expect(art!.bytes).toBe(5 * 100 * 60 * 4);
  });
});

describe('art memory budget', () => {
  it('refuses a scene that would exceed the budget and frees it on release', () => {
    const b = new ArtBudget(100);
    expect(b.acquire('a', 60)).toBe(true);
    expect(b.acquire('b', 60)).toBe(false);
    expect(b.rejected).toBe(1);
    expect(b.bytes).toBe(60);
    b.release('a');
    expect(b.acquire('b', 60)).toBe(true);
    expect(b.scenes).toBe(1);
  });
});
