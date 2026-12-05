// Shared by the Phaser QTE scenes: canvas size, palette, gamepad and keyboard
// wiring. No rendering and no game rule.
import { type Control, controlFor, DEFAULT_KEYMAP, type KeyMap } from './logic';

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
