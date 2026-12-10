// Shirt tinting by mask: the grayscale mask (white = shirt) selects where the club colour is multiplied in.
export function parseHex(hex: string): [number, number, number] {
  const h = hex.replace('#', '');
  const f = h.length === 3 ? [...h].map((c) => c + c).join('') : h;
  if (!/^[0-9a-f]{6}$/i.test(f)) return [255, 255, 255];
  const n = parseInt(f, 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
}

/** Returns a new RGBA buffer: figure pixels multiplied by `colour`, weighted by the mask luminance. */
export function tintPixels(
  figure: Uint8ClampedArray,
  mask: Uint8ClampedArray,
  colour: string,
): Uint8ClampedArray<ArrayBuffer> {
  const [r, g, b] = parseHex(colour);
  const out = new Uint8ClampedArray(figure.length);
  out.set(figure);
  const n = Math.min(figure.length, mask.length);
  for (let i = 0; i < n; i += 4) {
    const w = (mask[i]! * 0.299 + mask[i + 1]! * 0.587 + mask[i + 2]! * 0.114) / 255;
    if (w === 0) continue;
    const [fr, fg, fb] = [figure[i]!, figure[i + 1]!, figure[i + 2]!];
    out[i] = fr * (1 - w) + ((fr * r) / 255) * w;
    out[i + 1] = fg * (1 - w) + ((fg * g) / 255) * w;
    out[i + 2] = fb * (1 - w) + ((fb * b) / 255) * w;
  }
  return out;
}

type Source = CanvasImageSource & { width: number; height: number };

/** Draws figure + mask into a canvas and tints it. Returns false when no 2D canvas is available. */
export function tintInto(canvas: HTMLCanvasElement, figure: Source, mask: Source, colour: string): boolean {
  const w = figure.width;
  const h = figure.height;
  canvas.width = w;
  canvas.height = h;
  const ctx = canvas.getContext('2d');
  const scratch = document.createElement('canvas');
  scratch.width = w;
  scratch.height = h;
  const sctx = scratch.getContext('2d');
  if (!ctx || !sctx) return false;
  ctx.drawImage(figure, 0, 0, w, h);
  sctx.drawImage(mask, 0, 0, w, h);
  const fig = ctx.getImageData(0, 0, w, h);
  const m = sctx.getImageData(0, 0, w, h);
  ctx.putImageData(new ImageData(tintPixels(fig.data, m.data, colour), w, h), 0, 0);
  return true;
}
