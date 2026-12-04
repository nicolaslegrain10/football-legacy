// Colour helpers for readable text on club colours (WCAG contrast). Display only.

function channel(c: number): number {
  const v = c / 255;
  return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
}

export function luminance(hex: string): number {
  const h = hex.replace('#', '');
  const n = h.length === 3 ? h.replace(/(.)/g, '$1$1') : h;
  const c = (i: number) => channel(parseInt(n.slice(i, i + 2), 16));
  return 0.2126 * c(0) + 0.7152 * c(2) + 0.0722 * c(4);
}

export function contrast(a: string, b: string): number {
  const la = luminance(a);
  const lb = luminance(b);
  return (Math.max(la, lb) + 0.05) / (Math.min(la, lb) + 0.05);
}

/** The preferred ink if it is readable on `background`, else black or white. */
export function readableInk(background: string, preferred: string): string {
  if (contrast(preferred, background) >= 4.5) return preferred;
  return contrast('#ffffff', background) >= contrast('#0b1a14', background) ? '#ffffff' : '#0b1a14';
}
