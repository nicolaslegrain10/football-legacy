// Shirt tinting by mask: a grayscale mask (white = shirt) selects where a team colour is multiplied in.
// `shirt_mask` is the club's shirts, `rival_mask` the opponent's.
export function parseHex(hex: string): [number, number, number] {
  const h = hex.replace('#', '');
  const f = h.length === 3 ? [...h].map((c) => c + c).join('') : h;
  if (!/^[0-9a-f]{6}$/i.test(f)) return [255, 255, 255];
  const n = parseInt(f, 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
}

interface MaskedColour {
  mask: Uint8ClampedArray;
  colour: string;
}

/**
 * Returns a new RGBA buffer: figure pixels multiplied by `colour`, weighted by the mask luminance.
 * An optional second mask tints the opposing team's shirts the same way.
 */
export function tintPixels(
  figure: Uint8ClampedArray,
  mask: Uint8ClampedArray,
  colour: string,
  rival?: MaskedColour,
): Uint8ClampedArray<ArrayBuffer> {
  const out = new Uint8ClampedArray(figure.length);
  out.set(figure);
  for (const { mask: m, colour: c } of [{ mask, colour }, ...(rival ? [rival] : [])]) {
    const [r, g, b] = parseHex(c);
    const n = Math.min(figure.length, m.length);
    for (let i = 0; i < n; i += 4) {
      const w = (m[i]! * 0.299 + m[i + 1]! * 0.587 + m[i + 2]! * 0.114) / 255;
      if (w === 0) continue;
      const [fr, fg, fb] = [out[i]!, out[i + 1]!, out[i + 2]!];
      out[i] = fr * (1 - w) + ((fr * r) / 255) * w;
      out[i + 1] = fg * (1 - w) + ((fg * g) / 255) * w;
      out[i + 2] = fb * (1 - w) + ((fb * b) / 255) * w;
    }
  }
  return out;
}

type Source = CanvasImageSource & { width: number; height: number };

function pixels(img: Source, w: number, h: number): ImageData | null {
  const c = document.createElement('canvas');
  c.width = w;
  c.height = h;
  const ctx = c.getContext('2d');
  if (!ctx) return null;
  ctx.drawImage(img, 0, 0, w, h);
  return ctx.getImageData(0, 0, w, h);
}

/**
 * Draws the figure into a canvas tinted by the shirt mask (club) and, when given, the rival mask
 * (opponent). Returns false when no 2D canvas is available (the untinted figure is then shown).
 */
export function tintInto(
  canvas: HTMLCanvasElement,
  figure: Source,
  mask: Source | null,
  colour: string,
  rivalMask: Source | null = null,
  rivalColour = '#1f2937',
): boolean {
  const w = figure.width;
  const h = figure.height;
  canvas.width = w;
  canvas.height = h;
  const ctx = canvas.getContext('2d');
  const fig = pixels(figure, w, h);
  const m = mask ? pixels(mask, w, h) : null;
  const rm = rivalMask ? pixels(rivalMask, w, h) : null;
  if (!ctx || !fig || (mask && !m) || (rivalMask && !rm)) return false;
  const out = tintPixels(
    fig.data,
    m?.data ?? new Uint8ClampedArray(fig.data.length),
    colour,
    rm ? { mask: rm.data, colour: rivalColour } : undefined,
  );
  ctx.putImageData(new ImageData(out, w, h), 0, 0);
  return true;
}
