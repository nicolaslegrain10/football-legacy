// Typed view of game-data/art/manifest.json (scenes, variants, layers, provenance).
import raw from '../../../../game-data/art/manifest.json';
import type { Scene } from './Illustration';

export const LAYERS = ['bg', 'fx', 'figure', 'shirt_mask', 'rival_mask'] as const;
export type LayerName = (typeof LAYERS)[number];

export interface Provenance {
  author: string;
  tool: string;
  license: string;
  date: string;
  no_distinctive_elements: boolean;
}
export interface LayerEntry {
  /** Path relative to apps/desktop/src/assets/art/. */
  file: string;
  provenance: Provenance;
}
export type LayerSet = Partial<Record<LayerName, LayerEntry | null>>;
export interface SceneEntry {
  id: Scene;
  layers: LayerSet;
  variants: { id: string; layers: LayerSet }[];
}
export interface ArtManifest {
  version: number;
  spec: {
    formats: string[];
    width: number;
    height: number;
    max_layer_bytes: number;
    layers: Record<LayerName, { required: boolean; alpha: boolean }>;
    memory_budget_bytes: number;
    cache_scenes: number;
  };
  provenance_fields: (keyof Provenance)[];
  scenes: SceneEntry[];
}

export const manifest = raw as unknown as ArtManifest;

/** Layers declared for a scene (and optional result variant); the variant wins layer by layer. */
export function layersFor(m: ArtManifest, scene: Scene, variant?: string): LayerSet {
  const s = m.scenes.find((x) => x.id === scene);
  if (!s) return {};
  const v = variant ? s.variants.find((x) => x.id === variant) : undefined;
  return { ...s.layers, ...Object.fromEntries(Object.entries(v?.layers ?? {}).filter(([, e]) => e)) };
}
