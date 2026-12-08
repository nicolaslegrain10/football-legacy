// Shared QTE palette (FOO-30). Display only: no game rule, no measurement.
//
// Every QTE scene draws on the same mown pitch. The player's marks must stay
// readable whatever the club colour, and targets must be recognisable by their
// shape, not only by a hue (WCAG 1.4.1 and 1.4.11: non-text contrast ≥ 3:1).
//
// - The moving cursor is chalk with a dark outline: its contrast never depends
//   on the club. The club colour only appears as a thin ring around it.
// - Target zones are opaque, framed in chalk and notched at both ends.
// - `mark` is the club colour when it reads on the pitch, chalk otherwise: use
//   it for any other player mark (reticle, gauge fill, own player…).

import { type Control, controlFor, DEFAULT_KEYMAP, type KeyMap } from './logic';

/** Minimum contrast for graphical objects (WCAG 1.4.11). */
export const MIN_NON_TEXT_CONTRAST = 3;

/** Base colours, as CSS hex strings. */
export const QTE_COLORS = {
  chalk: '#f1efe6',
  ink: '#0b1a14',
  pitch: '#1d3a2f',
  pitchDark: '#16302a',
  /** Opaque target zone: ≥ 3:1 against both the pitch and the chalk cursor. */
  zone: '#4f8f6a',
  good: '#9fe2a8',
  bad: '#ff8c7a',
  /** Fallback accent when no club colour is given. */
  flood: '#ffd27a',
} as const;

function channel(c: number): number {
  const v = c / 255;
  return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
}

function parseHex(hex: string): [number, number, number] | null {
  const h = hex.trim().replace('#', '');
  const n = h.length === 3 ? h.replace(/(.)/g, '$1$1') : h;
  if (!/^[0-9a-fA-F]{6}$/.test(n)) return null;
  return [0, 2, 4].map((i) => Number.parseInt(n.slice(i, i + 2), 16)) as [number, number, number];
}

/** WCAG relative luminance of a `#rrggbb` (or `#rgb`) colour. */
export function relativeLuminance(hex: string): number {
  const rgb = parseHex(hex);
  if (!rgb) throw new Error(`invalid colour: ${hex}`);
  return 0.2126 * channel(rgb[0]) + 0.7152 * channel(rgb[1]) + 0.0722 * channel(rgb[2]);
}

/** WCAG contrast ratio between two colours (1 to 21). */
export function contrastRatio(a: string, b: string): number {
  const la = relativeLuminance(a);
  const lb = relativeLuminance(b);
  return (Math.max(la, lb) + 0.05) / (Math.min(la, lb) + 0.05);
}

/** Phaser colour integer from a CSS hex string. */
export function toPhaser(hex: string): number {
  const rgb = parseHex(hex);
  if (!rgb) throw new Error(`invalid colour: ${hex}`);
  return (rgb[0] << 16) | (rgb[1] << 8) | rgb[2];
}

export interface QtePalette {
  pitch: string;
  pitchDark: string;
  /** Bar / gauge frame. */
  frame: string;
  zoneFill: string;
  zoneBorder: string;
  zoneBorderWidth: number;
  /** Start and end notches of the zone, drawn across the frame. */
  notch: string;
  notchLength: number;
  cursorFill: string;
  cursorOutline: string;
  cursorOutlineWidth: number;
  /** Club colour, decorative ring only: never the sole carrier of information. */
  cursorRing: string;
  /** Club colour if readable on the pitch, chalk otherwise. */
  mark: string;
  /** Frozen press marker and its label. */
  feedback: string;
  feedbackOutline: string;
}

function isColor(c: string | undefined): c is string {
  return !!c && parseHex(c) !== null;
}

/** Whether `color` reaches 3:1 against both pitch stripes. */
export function readsOnPitch(color: string): boolean {
  return (
    contrastRatio(color, QTE_COLORS.pitch) >= MIN_NON_TEXT_CONTRAST &&
    contrastRatio(color, QTE_COLORS.pitchDark) >= MIN_NON_TEXT_CONTRAST
  );
}

/**
 * Palette for a QTE scene. `accent` is the club's primary colour; it only
 * changes decorative elements, so every contrast guarantee holds for any club.
 * `highContrast` thickens borders and notches (the zone is framed in any mode).
 */
export function qtePalette(accent?: string, opts: { highContrast?: boolean } = {}): QtePalette {
  const club = isColor(accent) ? accent : QTE_COLORS.flood;
  const hc = opts.highContrast === true;
  return {
    pitch: QTE_COLORS.pitch,
    pitchDark: QTE_COLORS.pitchDark,
    frame: QTE_COLORS.chalk,
    zoneFill: QTE_COLORS.zone,
    zoneBorder: QTE_COLORS.chalk,
    zoneBorderWidth: hc ? 3 : 2,
    notch: QTE_COLORS.chalk,
    notchLength: hc ? 12 : 9,
    cursorFill: QTE_COLORS.chalk,
    cursorOutline: QTE_COLORS.ink,
    cursorOutlineWidth: 2,
    cursorRing: club,
    mark: readsOnPitch(club) ? club : QTE_COLORS.chalk,
    feedback: QTE_COLORS.chalk,
    feedbackOutline: QTE_COLORS.ink,
  };
}

/** Contrast ratios that the palette must keep at ≥ 3:1 (checked by tests). */
export function paletteContrasts(p: QtePalette): Record<string, number> {
  return {
    cursorVsZone: contrastRatio(p.cursorFill, p.zoneFill),
    cursorVsPitch: contrastRatio(p.cursorFill, p.pitch),
    cursorVsPitchDark: contrastRatio(p.cursorFill, p.pitchDark),
    cursorOutlineVsZone: contrastRatio(p.cursorOutline, p.zoneFill),
    zoneVsPitch: contrastRatio(p.zoneFill, p.pitch),
    zoneVsPitchDark: contrastRatio(p.zoneFill, p.pitchDark),
    zoneBorderVsPitch: contrastRatio(p.zoneBorder, p.pitch),
    zoneBorderVsPitchDark: contrastRatio(p.zoneBorder, p.pitchDark),
    markVsPitch: contrastRatio(p.mark, p.pitch),
    markVsPitchDark: contrastRatio(p.mark, p.pitchDark),
    feedbackVsZone: contrastRatio(p.feedback, p.zoneFill),
    feedbackVsPitch: contrastRatio(p.feedback, p.pitch),
  };
}

// Canvas size, gamepad and keyboard wiring, and the marks of the defensive
// scenes (FOO-8). No rendering and no game rule.
export const W = 640;
export const H = 300;
export const CHALK = 0xf1efe6;
export const PITCH = 0x1d3a2f;
export const PITCH_DARK = 0x16302a;
export const GOOD = 0x9fe2a8;
export const BAD = 0xff8c7a;
export const OPPONENT = 0xd9534f;
export const MATE = 0x7fb8ff;

export function hex(c: string | undefined, fallback: number): number {
  if (!c) return fallback;
  const n = Number.parseInt(c.replace('#', ''), 16);
  return Number.isFinite(n) ? n : fallback;
}

/** Gamepad buttons (standard mapping) to controls. */
export const PAD_MAP: Record<number, Control> = {
  0: 'action',
  12: 'up',
  13: 'down',
  14: 'left',
  15: 'right',
};

/** Window keyboard listeners for a QTE; returns the cleanup. */
export function bindKeys(
  keymap: KeyMap | undefined,
  control: (c: Control, down: boolean) => void,
): () => void {
  const map = keymap ?? DEFAULT_KEYMAP;
  const handler = (down: boolean) => (e: KeyboardEvent) => {
    const c = controlFor(e.code, map);
    if (!c) return;
    e.preventDefault();
    if (e.repeat) return;
    control(c, down);
  };
  const onDown = handler(true);
  const onUp = handler(false);
  window.addEventListener('keydown', onDown);
  window.addEventListener('keyup', onUp);
  return () => {
    window.removeEventListener('keydown', onDown);
    window.removeEventListener('keyup', onUp);
  };
}

type PadPlugin = { on: (event: string, fn: (pad: unknown, button: { index: number }) => void) => void };

/** Routes gamepad buttons to controls. */
export function bindPad(input: unknown, control: (c: Control, down: boolean) => void): void {
  const pad = (input as { gamepad?: PadPlugin }).gamepad;
  for (const down of [true, false]) {
    pad?.on(down ? 'down' : 'up', (_p, b) => {
      const c = PAD_MAP[b.index];
      if (c) control(c, down);
    });
  }
}

/**
 * Non-text marks of the defensive scenes: the colour and opacity they are
 * drawn with, checked against the pitch for WCAG 1.4.11 (3:1).
 */
export const NON_TEXT_MARKS = {
  guide: { color: CHALK, alpha: 1 },
  passLine: { color: CHALK, alpha: 1 },
  defenderLine: { color: CHALK, alpha: 1 },
  shotAngle: { color: BAD, alpha: 1 },
  ideal: { color: GOOD, alpha: 1 },
} as const;
