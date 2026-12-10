// Offline art loader. Files are bundled by Vite (no network access at run time).
// With no asset in the manifest, every lookup yields null and the SVG fallback is used.
import { LAYERS, layersFor, manifest, type ArtManifest, type LayerName } from './artManifest';
import type { Scene } from './Illustration';

export interface LoadedLayer {
  url: string;
  width: number;
  height: number;
  /** Decoded size in memory (RGBA). */
  bytes: number;
}
export interface SceneArt {
  key: string;
  layers: Partial<Record<LayerName, LoadedLayer>>;
  bytes: number;
}
export type ImageProbe = (url: string) => Promise<{ width: number; height: number }>;

/** Bundled files, keyed by path relative to src/assets/art (empty until assets are added). */
const bundled = import.meta.glob('../assets/art/**/*.{webp,png}', {
  eager: true,
  query: '?url',
  import: 'default',
}) as Record<string, string>;
export const bundledUrls: Record<string, string> = Object.fromEntries(
  Object.entries(bundled).map(([k, v]) => [k.replace('../assets/art/', ''), v]),
);

export function probeImage(url: string): Promise<{ width: number; height: number }> {
  return new Promise((resolve, reject) => {
    const img = new Image();
    img.onload = () => resolve({ width: img.naturalWidth, height: img.naturalHeight });
    img.onerror = () => reject(new Error(`cannot load ${url}`));
    img.src = url;
  });
}

/** URLs of a scene's layers, or null when a required layer (bg, figure) is missing from manifest or bundle. */
export function resolveUrls(
  m: ArtManifest,
  urls: Record<string, string>,
  scene: Scene,
  variant?: string,
): Partial<Record<LayerName, string>> | null {
  const layers = layersFor(m, scene, variant);
  const out: Partial<Record<LayerName, string>> = {};
  for (const name of LAYERS) {
    const entry = layers[name];
    const url = entry ? urls[entry.file] : undefined;
    if (url) out[name] = url;
    else if (m.spec.layers[name].required) return null;
  }
  return out;
}

/** Cheap synchronous test used to skip any loading when no art exists. */
export function hasArt(scene: Scene, variant?: string, m = manifest, urls = bundledUrls): boolean {
  return resolveUrls(m, urls, scene, variant) !== null;
}

/** LRU cache of loaded scene descriptions (URLs and sizes); live memory is tracked by `ArtBudget`. */
export class ArtCache {
  private entries = new Map<string, SceneArt>();
  constructor(
    private maxBytes: number,
    private maxScenes: number,
  ) {}
  get(key: string): SceneArt | undefined {
    const e = this.entries.get(key);
    if (e) {
      this.entries.delete(key);
      this.entries.set(key, e);
    }
    return e;
  }
  set(art: SceneArt) {
    this.entries.delete(art.key);
    this.entries.set(art.key, art);
    while (this.entries.size > 1 && (this.entries.size > this.maxScenes || this.bytes > this.maxBytes)) {
      this.entries.delete(this.entries.keys().next().value as string);
    }
  }
  get bytes() {
    let n = 0;
    for (const e of this.entries.values()) n += e.bytes;
    return n;
  }
  get size() {
    return this.entries.size;
  }
}

/**
 * Decoded memory held by the scenes that are mounted right now (layers + tint canvas).
 * A scene that would exceed the budget is refused and the SVG is shown instead.
 */
export class ArtBudget {
  private live = new Map<string, number>();
  rejected = 0;
  constructor(readonly maxBytes: number) {}
  get bytes() {
    let n = 0;
    for (const b of this.live.values()) n += b;
    return n;
  }
  get scenes() {
    return this.live.size;
  }
  acquire(id: string, bytes: number): boolean {
    this.live.delete(id);
    if (this.bytes + bytes > this.maxBytes) {
      this.rejected++;
      return false;
    }
    this.live.set(id, bytes);
    return true;
  }
  release(id: string) {
    this.live.delete(id);
  }
}

export const budget = new ArtBudget(manifest.spec.memory_budget_bytes);
export const cache = new ArtCache(manifest.spec.memory_budget_bytes, manifest.spec.cache_scenes);

/** Loads a scene's layers; resolves to null (SVG fallback) when anything is missing or fails to load. */
export async function loadSceneArt(
  scene: Scene,
  variant?: string,
  opts: { m?: ArtManifest; urls?: Record<string, string>; probe?: ImageProbe; cache?: ArtCache } = {},
): Promise<SceneArt | null> {
  const { m = manifest, urls = bundledUrls, probe = probeImage, cache: c = cache } = opts;
  const resolved = resolveUrls(m, urls, scene, variant);
  if (!resolved) return null;
  const key = `${scene}:${variant ?? ''}`;
  const hit = c.get(key);
  if (hit) return hit;
  try {
    const layers: SceneArt['layers'] = {};
    let bytes = 0;
    for (const [name, url] of Object.entries(resolved) as [LayerName, string][]) {
      const { width, height } = await probe(url);
      const b = width * height * 4;
      layers[name] = { url, width, height, bytes: b };
      bytes += b;
    }
    // A tinted figure is redrawn in a canvas of the same size: it is decoded memory too.
    if (layers.figure && (layers.shirt_mask || layers.rival_mask)) bytes += layers.figure.bytes;
    const art = { key, layers, bytes };
    c.set(art);
    return art;
  } catch {
    return null;
  }
}
