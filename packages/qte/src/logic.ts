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

/** Staging slow-down: untimed (accessibility) mode plays the scene 2.5x slower. */
export function timeScale(spec: QteSpec): number {
  return spec.untimed ? UNTIMED_FACTOR : 1;
}

/** Marker period of the timed QTEs, slowed down in untimed mode. */
export function effectivePeriod(spec: QteSpec): number {
  return spec.duration_ms * timeScale(spec);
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

// ---------------------------------------------------------------------------
// Gesture QTEs (FOO-6): strike, contact, penalty. Still measurement only: the
// engine decides whether the ball is on target, over the bar or read by the
// goalkeeper.

/**
 * Aim area in goal units: x 0..1 spans the posts, y 0..1 spans crossbar →
 * goal line. The reticle may leave the frame (a wide or high shot is a
 * legitimate measurement).
 */
export const AIM_AREA = { minX: -0.3, maxX: 1.3, minY: -0.4, maxY: 1 } as const;

export interface Aim {
  x: number;
  y: number;
}

export function clampAim(a: Aim): Aim {
  return {
    x: Math.max(AIM_AREA.minX, Math.min(AIM_AREA.maxX, a.x)),
    y: Math.max(AIM_AREA.minY, Math.min(AIM_AREA.maxY, a.y)),
  };
}

/** Goal rectangle on screen, used to convert pointer positions into goal units. */
export interface GoalRect {
  left: number;
  top: number;
  width: number;
  height: number;
}

export function aimFromScreen(px: number, py: number, goal: GoalRect): Aim {
  return clampAim({ x: (px - goal.left) / goal.width, y: (py - goal.top) / goal.height });
}

export function screenFromAim(a: Aim, goal: GoalRect): { x: number; y: number } {
  return { x: goal.left + a.x * goal.width, y: goal.top + a.y * goal.height };
}

/** Power of a charged strike: rises 0→1 in `chargeMs`, then falls back (no soft-lock). */
export function chargePower(heldMs: number, chargeMs: number): number {
  return pingPong(heldMs, Math.max(1, chargeMs) * 2);
}

/** Charge duration, slowed down in untimed (accessibility) mode. */
export function effectiveCharge(spec: QteSpec): number {
  const c = spec.charge_ms > 0 ? spec.charge_ms : 1000;
  return spec.untimed ? c * 2.5 : c;
}

/**
 * Measures how long the reticle has stayed still. Movements smaller than
 * `epsilon` (goal units) are ignored so that drift alone is not "moving".
 */
export class StillnessTracker {
  private since = 0;
  private last: Aim | null = null;
  private frozen: number | null = null;
  constructor(private readonly epsilon = 0.02) {}
  update(tMs: number, aim: Aim): void {
    if (this.frozen !== null) return;
    if (!this.last) {
      this.last = { ...aim };
      this.since = tMs;
      return;
    }
    if (Math.hypot(aim.x - this.last.x, aim.y - this.last.y) > this.epsilon) {
      this.last = { ...aim };
      this.since = tMs;
    }
  }
  /**
   * Stops counting at `tMs` (the moment the charge starts): what the player
   * does while charging is not hesitation, so it must not feed the goalkeeper's
   * reading. Idempotent: the first call wins.
   */
  freeze(tMs: number, aim: Aim): void {
    if (this.frozen !== null) return;
    this.update(tMs, aim);
    this.frozen = this.stillMs(tMs);
  }
  stillMs(tMs: number): number {
    if (this.frozen !== null) return this.frozen;
    return this.last ? Math.max(0, Math.round(tMs - this.since)) : 0;
  }
}

/** Ball flight towards the contact point; 1 = perfect contact instant. */
export function flightProgress(tMs: number, flightMs: number): number {
  return Math.max(0, tMs / Math.max(1, flightMs));
}

/** Flight duration, slowed down in untimed (accessibility) mode. */
export function effectiveFlight(spec: QteSpec): number {
  return spec.untimed ? spec.duration_ms * 2.5 : spec.duration_ms;
}

/**
 * Contact clock. In untimed mode the ball keeps coming back (like the timing
 * marker) instead of imposing a deadline.
 */
export function contactClock(tMs: number, flightMs: number, untimed: boolean): number {
  if (!untimed) return tMs;
  const cycle = Math.max(1, flightMs) * 1.6;
  return tMs % cycle;
}

/** Contact error: negative = too early, positive = too late. */
export function contactError(tMs: number, flightMs: number): number {
  return Math.round(tMs - flightMs);
}

export function strikeInput(aim: Aim, power: number): QteInput {
  const a = clampAim(aim);
  return { kind: 'strike', aim_x: a.x, aim_y: a.y, power: clamp01(power) };
}

export function penaltyInput(aim: Aim, power: number, stillMs: number): QteInput {
  const a = clampAim(aim);
  return {
    kind: 'penalty',
    aim_x: a.x,
    aim_y: a.y,
    power: clamp01(power),
    still_ms: Math.max(0, Math.round(stillMs)),
  };
}

export function contactInput(errorMs: number, aimX: number): QteInput {
  return { kind: 'contact', error_ms: Math.round(errorMs), aim_x: clamp01(aimX) };
}

/** True once a timed QTE has run past its deadline (never in untimed mode). */
export function hasExpired(spec: QteSpec, elapsedMs: number): boolean {
  const d = deadlineMs(spec);
  return d !== null && elapsedMs > d;
}

/**
 * Accessibility guarantee: the elapsed time (ms) after which a QTE resolves
 * by itself, so that no QTE can block the match. `null` in untimed mode,
 * where the player always has a way to finish (action button, auto-execute).
 * Covers the classic QTEs and the shot gestures (strike, contact, penalty);
 * dribble, pass and control keep their own deadline (`duration_ms` of the
 * cue) and the defensive gestures have their own scene: all return `null` here.
 */
export function deadlineMs(spec: QteSpec): number | null {
  if (spec.untimed) return null;
  switch (spec.kind) {
    case 'timing':
      return spec.duration_ms * 2.2;
    case 'direction':
      return spec.duration_ms;
    case 'sequence':
      return spec.duration_ms * 1.6;
    case 'power':
      return spec.duration_ms * 2.5;
    case 'strike':
    case 'penalty':
      // Aim time, then at most one full charge cycle.
      return spec.duration_ms + effectiveCharge(spec) * 2;
    case 'contact':
      return spec.duration_ms * 1.6;
    default:
      return null;
  }
}

// ---------------------------------------------------------------------------
// Field-player gesture QTEs (dribble, pass, control). The engine sends a
// `GestureCue` describing what to read; the UI stages it and returns raw
// measurements expressed in engine time (untimed mode only slows the staging).
// ---------------------------------------------------------------------------

/** Converts scene time (ms) into engine time (ms). */
export function engineMs(sceneMs: number, spec: QteSpec): number {
  return sceneMs / timeScale(spec);
}

export type GestureSide = -1 | 0 | 1;

export type GestureKind = 'dribble' | 'pass' | 'control';
type Cue<K extends GestureKind> = Extract<NonNullable<QteSpec['cue']>, { kind: K }>;

/** Type guard: the cue is the one of `kind` (no forced cast). */
export function isCue<K extends GestureKind>(cue: QteSpec['cue'] | undefined, kind: K): cue is Cue<K> {
  return !!cue && cue.kind === kind;
}

export function cueOf<K extends GestureKind>(spec: QteSpec, kind: K): Cue<K> | null {
  return isCue(spec.cue, kind) ? spec.cue : null;
}

export function isGestureKind(kind: QteSpec['kind']): kind is GestureKind {
  return kind === 'dribble' || kind === 'pass' || kind === 'control';
}

/** Dribble: how far the defender has committed to his side, 0..1. */
export function defenderLean(engineTimeMs: number, commitMs: number): number {
  if (engineTimeMs < commitMs) return 0;
  return clamp01((engineTimeMs - commitMs) / 250);
}

/** Dribble: escape side and reaction time relative to the defender's commitment. */
export function dribbleInput(side: GestureSide, engineTimeMs: number, commitMs: number): QteInput {
  return { kind: 'dribble', side, reaction_ms: Math.round(engineTimeMs - commitMs) };
}

/** Pass: teammate position on his run (0..1). */
export function matePosition(mateFrom: number, mateSpeed: number, engineTimeMs: number): number {
  return Math.min(1, mateFrom + (mateSpeed * engineTimeMs) / 1000);
}

/**
 * Pass: ball flight duration, from the cue's engine-provided slow and fast
 * flights. Used to animate the pass only; the engine decides what it is worth.
 */
export function passFlightMs(
  cue: Pick<Cue<'pass'>, 'flight_fast_ms' | 'flight_slow_ms'>,
  power: number,
): number {
  return cue.flight_slow_ms + (cue.flight_fast_ms - cue.flight_slow_ms) * clamp01(power);
}

/** Pass: pace gauge value after holding the button `heldEngineMs` (rises then falls). */
export function passPower(heldEngineMs: number, chargeMs: number): number {
  return powerAt(heldEngineMs, chargeMs);
}

/** Pass: bounds (0..1) of the green dosage zone, from the engine's effective tolerance. */
export function dosageZone(targetPower: number, tolerance: number): { lo: number; hi: number } {
  return { lo: clamp01(targetPower - tolerance), hi: clamp01(targetPower + tolerance) };
}

export function passInput(aim: number, power: number, releaseEngineMs: number): QteInput {
  return {
    kind: 'pass',
    aim: clamp01(aim),
    power: clamp01(power),
    release_ms: Math.max(0, Math.round(releaseEngineMs)),
  };
}

/** Control: incoming ball progress 0 (far) .. 1 (at the feet). */
export function ballProgress(engineTimeMs: number, arrivalMs: number): number {
  return clamp01(engineTimeMs / Math.max(1, arrivalMs));
}

/** Control: ball height on screen along its arc (0 = ground), for a height 0..1. */
export function ballArc(progress: number, height: number): number {
  return Math.sin(Math.PI * clamp01(progress)) * clamp01(height);
}

/** Control: cushion grows while the touch is held (full after `fullMs` of engine time). */
export function cushionAt(heldEngineMs: number, fullMs: number): number {
  return clamp01(heldEngineMs / Math.max(1, fullMs));
}

export function controlInput(
  touchEngineMs: number,
  arrivalMs: number,
  cushion: number,
  turn: GestureSide,
): QteInput {
  return {
    kind: 'control',
    error_ms: Math.round(touchEngineMs - arrivalMs),
    cushion: clamp01(cushion),
    turn,
  };
}

/** Orientation from held keys: up = -1, down = 1, none/both = 0. */
export function sideFromKeys(up: boolean | undefined, down: boolean | undefined): GestureSide {
  if (up && !down) return -1;
  if (down && !up) return 1;
  return 0;
}

/** Half-height (px) of the neutral band around the player where a pointer means "no side". */
export const POINTER_DEADZONE = 28;

/**
 * Orientation pointed by the mouse relative to the player's row `y`. The
 * pointer counts only if it was used during this QTE (a click), and a neutral
 * band around the player means "shield" (0), so hovering never picks a side.
 */
export function pointerOrientation(
  pointerY: number | null,
  y: number,
  used: boolean,
  deadzone = POINTER_DEADZONE,
): GestureSide {
  if (!used || pointerY === null) return 0;
  if (Math.abs(pointerY - y) <= deadzone) return 0;
  return pointerY < y ? -1 : 1;
}
