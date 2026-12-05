// Pure QTE measurement logic. No rendering, no game rules: these functions
// only turn what the player did into the raw measurement sent to the engine
// (`QteInput`). The Rust engine converts measurements into execution quality.

import type { QteKey, QteInput, QteSpec } from '@fl/game-contracts';

/** Triangle wave 0→1→0 over `period` ms. */
export function pingPong(tMs: number, periodMs: number): number {
  const p = Math.max(1, periodMs);
  const x = (((tMs % p) + p) % p) / p;
  return x < 0.5 ? x * 2 : 2 - x * 2;
}

/**
 * Timing QTE: the marker travels 0→1→0 in `period` ms; the perfect instant is
 * when the marker crosses `target`. Returns the signed error in ms relative to
 * the closest crossing.
 */
export function timingError(tMs: number, periodMs: number, target = 0.5): number {
  const half = periodMs / 2;
  const cycle = Math.floor(tMs / periodMs);
  const crossings = [
    cycle * periodMs + target * half, // going up
    cycle * periodMs + periodMs - target * half, // going down
    (cycle - 1) * periodMs + periodMs - target * half,
    (cycle + 1) * periodMs + target * half,
  ];
  let best = Number.POSITIVE_INFINITY;
  for (const c of crossings) {
    const e = tMs - c;
    if (Math.abs(e) < Math.abs(best)) best = e;
  }
  return Math.round(best);
}

/** Goal split in 2 rows × 3 columns. Zone index: row * 3 + col (top row first). */
export interface Reticle {
  x: number; // 0..1 across the goal
  y: number; // 0..1 top→bottom
}

export function directionResult(r: Reticle): { zone: number; offset: number } {
  const x = clamp01(r.x);
  const y = clamp01(r.y);
  const col = Math.min(2, Math.floor(x * 3));
  const row = Math.min(1, Math.floor(y * 2));
  const cx = (col + 0.5) / 3;
  const cy = (row + 0.5) / 2;
  // Normalised distance to the zone centre (1 = zone corner).
  const dx = (x - cx) / (1 / 6);
  const dy = (y - cy) / (1 / 4);
  const offset = Math.min(1, Math.hypot(dx, dy) / Math.SQRT2);
  return { zone: row * 3 + col, offset };
}

/** Reticle drift: smooth, deterministic for a given time and amplitude. */
export function drift(tMs: number, amplitude: number): { dx: number; dy: number } {
  const t = tMs / 1000;
  return {
    dx: amplitude * 0.12 * (Math.sin(t * 2.3) + 0.5 * Math.sin(t * 5.1)),
    dy: amplitude * 0.12 * (Math.cos(t * 1.9) + 0.5 * Math.sin(t * 4.3)),
  };
}

export class SequenceTracker {
  private index = 0;
  private correct = 0;
  constructor(private readonly keys: QteKey[]) {}
  get done(): boolean {
    return this.index >= this.keys.length;
  }
  get position(): number {
    return this.index;
  }
  /** Returns whether the key matched. Wrong keys still advance (no soft-lock). */
  press(k: QteKey): boolean {
    if (this.done) return false;
    const ok = this.keys[this.index] === k;
    if (ok) this.correct += 1;
    this.index += 1;
    return ok;
  }
  result(elapsedMs: number): QteInput {
    return {
      kind: 'sequence',
      correct: this.correct,
      total: this.keys.length,
      elapsed_ms: Math.round(elapsedMs),
    };
  }
}

/** Power QTE: power rises 0→1→0 while held. */
export function powerAt(heldMs: number, periodMs: number): number {
  return pingPong(heldMs, periodMs * 2);
}

export function powerTolerance(spec: QteSpec): number {
  return spec.window_ms / 1000;
}

/** Untimed (accessibility) mode stages every QTE this many times slower. */
export const UNTIMED_FACTOR = 2.5;

/** Speed multiplier for untimed (accessibility) mode. */
export function effectivePeriod(spec: QteSpec): number {
  return spec.untimed ? spec.duration_ms * UNTIMED_FACTOR : spec.duration_ms;
}

export function clamp01(v: number): number {
  return Math.max(0, Math.min(1, v));
}

export type Control = 'action' | 'up' | 'down' | 'left' | 'right';

export type KeyMap = Record<Control, string[]>;

export const DEFAULT_KEYMAP: KeyMap = {
  action: ['Space', 'Enter'],
  up: ['ArrowUp', 'KeyW', 'KeyZ'],
  down: ['ArrowDown', 'KeyS'],
  left: ['ArrowLeft', 'KeyA', 'KeyQ'],
  right: ['ArrowRight', 'KeyD'],
};

export function controlFor(code: string, map: KeyMap): Control | null {
  for (const c of Object.keys(map) as Control[]) {
    if (map[c].includes(code)) return c;
  }
  return null;
}
