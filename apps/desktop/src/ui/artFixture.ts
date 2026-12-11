// Test fixture (dev gallery with `?fixture`, E2E): flat-colour layers drawn at run time, in memory.
// It is NOT artwork and is never used by the game; it only lets tests mount a raster scene.
import type { SceneArt } from './artLoader';

function flat(color: string, w = 16, h = 10): string {
  const c = document.createElement('canvas');
  c.width = w;
  c.height = h;
  const ctx = c.getContext('2d');
  if (!ctx) return '';
  ctx.fillStyle = color;
  ctx.fillRect(0, 0, w, h);
  return c.toDataURL('image/png');
}

export function fixtureArt(): SceneArt {
  const layer = (color: string) => ({ url: flat(color), width: 16, height: 10, bytes: 16 * 10 * 4 });
  const layers = { bg: layer('#123'), figure: layer('#ccc'), fx: layer('#fff6'), shirt_mask: layer('#fff') };
  return { key: 'fixture', layers, bytes: 4 * 16 * 10 * 4 };
}
