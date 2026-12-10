import { describe, expect, it } from 'vitest';
import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { LAYERS, layersFor, manifest, type ArtManifest } from './artManifest';
import { bundledUrls, hasArt, resolveUrls } from './artLoader';
import type { Scene } from './Illustration';

const ROOT = resolve(__dirname, '../../../..');
const ART_DIR = resolve(__dirname, '../assets/art');
const SCENES: Scene[] = [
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

/** Every layer file declared in a manifest, with where it was declared. */
function declared(m: ArtManifest) {
  return m.scenes.flatMap((s) =>
    [
      { where: s.id, layers: s.layers },
      ...s.variants.map((v) => ({ where: `${s.id}/${v.id}`, layers: v.layers })),
    ].flatMap(({ where, layers }) =>
      LAYERS.flatMap((l) => (layers[l] ? [{ where: `${where}.${l}`, layer: l, entry: layers[l]! }] : [])),
    ),
  );
}

/** Problems found in a manifest; empty when it is valid. Pure so that it can be tested on bad input. */
function validate(m: ArtManifest, licenses: string, dir: string): string[] {
  const errors: string[] = [];
  const ids = m.scenes.map((s) => s.id);
  for (const s of SCENES) if (!ids.includes(s)) errors.push(`missing scene ${s}`);
  if (new Set(ids).size !== ids.length) errors.push('duplicate scene');
  for (const { where, layer, entry } of declared(m)) {
    for (const f of m.provenance_fields) {
      const v = entry.provenance?.[f];
      if (v === undefined || v === '' || v === false) errors.push(`${where}: provenance.${f} missing`);
    }
    if (!m.spec.formats.some((ext) => entry.file.endsWith(`.${ext}`))) errors.push(`${where}: bad format`);
    const path = join(dir, entry.file);
    if (!existsSync(path)) errors.push(`${where}: file ${entry.file} not found`);
    else if (statSync(path).size > m.spec.max_layer_bytes) errors.push(`${where}: over layer budget`);
    if (!licenses.includes(entry.file)) errors.push(`${where}: ${entry.file} not in LICENSES.md`);
    if (!m.spec.layers[layer]) errors.push(`${where}: unknown layer`);
  }
  return errors;
}

describe('art manifest', () => {
  const licenses = readFileSync(join(ROOT, 'docs/assets/LICENSES.md'), 'utf8');

  it('covers the 11 scenes with the four layers', () => {
    expect(manifest.scenes.map((s) => s.id).sort()).toEqual([...SCENES].sort());
    for (const s of manifest.scenes) expect(Object.keys(s.layers).sort()).toEqual([...LAYERS].sort());
  });

  it('is valid and every declared file has provenance, exists, fits its budget and is licensed', () => {
    expect(validate(manifest, licenses, ART_DIR)).toEqual([]);
  });

  it('has no art file in the bundle that the manifest does not declare', () => {
    const onDisk = existsSync(ART_DIR)
      ? readdirSync(ART_DIR, { recursive: true, encoding: 'utf8' }).filter((f) => /\.(webp|png)$/.test(f))
      : [];
    const files = declared(manifest).map((d) => d.entry.file);
    expect(onDisk.filter((f) => !files.includes(f))).toEqual([]);
  });

  it('keeps one full scene within the memory budget', () => {
    const { width, height, memory_budget_bytes: budget } = manifest.spec;
    expect(width * height * 4 * LAYERS.length).toBeLessThanOrEqual(budget);
  });

  it('declares no asset yet: every scene falls back to the SVG', () => {
    expect(Object.keys(bundledUrls)).toEqual([]);
    for (const s of SCENES) expect(hasArt(s)).toBe(false);
  });

  it('rejects an entry without provenance, a missing file and an unlicensed file', () => {
    const bad = structuredClone(manifest);
    bad.scenes[0]!.layers.bg = { file: 'nope.webp', provenance: { author: 'x' } as never };
    const errors = validate(bad, licenses, ART_DIR);
    expect(errors).toEqual(
      expect.arrayContaining([
        'strike.bg: provenance.tool missing',
        'strike.bg: provenance.no_distinctive_elements missing',
        'strike.bg: file nope.webp not found',
        'strike.bg: nope.webp not in LICENSES.md',
      ]),
    );
  });

  it('lets a variant override a scene layer by layer', () => {
    const m = structuredClone(manifest);
    const prov = { author: 'a', tool: 't', license: 'l', date: 'd', no_distinctive_elements: true };
    const dive = m.scenes.find((s) => s.id === 'dive')!;
    dive.layers.bg = { file: 'dive/bg.webp', provenance: prov };
    dive.variants[0]!.layers.fx = { file: 'dive/save-fx.webp', provenance: prov };
    expect(layersFor(m, 'dive', dive.variants[0]!.id).bg?.file).toBe('dive/bg.webp');
    expect(layersFor(m, 'dive', dive.variants[0]!.id).fx?.file).toBe('dive/save-fx.webp');
    expect(layersFor(m, 'dive').fx).toBeNull();
    expect(resolveUrls(m, {}, 'dive')).toBeNull();
  });
});
