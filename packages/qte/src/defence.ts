// Defensive and goalkeeper gesture QTEs (FOO-8): pure staging and
// measurement helpers. The engine sends a `DefenceCue` describing what to
// read; the UI stages it and returns raw measurements in engine time
// (untimed mode only slows the staging). No game rule lives here: the Rust
// engine alone decides fouls, failures and quality.

import type { DefenceCue, QteInput, QteSpec } from '@fl/game-contracts';
import { clamp01 } from './logic';

export type DefenceKind = DefenceCue['kind'];
export type DefenceCueOf<K extends DefenceKind> = Extract<DefenceCue, { kind: K }>;

/** The cue of a defensive QTE, if `spec` is one of `kind`. */
export function defenceCue<K extends DefenceKind>(spec: QteSpec, kind: K): DefenceCueOf<K> | null {
  const c = spec.defence;
  return c && c.kind === kind ? (c as DefenceCueOf<K>) : null;
}

/** Untimed (accessibility) mode stages the scene 2.5× slower. */
export function defenceSlowdown(spec: QteSpec): number {
  return spec.untimed ? 2.5 : 1;
}

/** Converts scene time (ms) into engine time (ms). */
export function toEngineMs(sceneMs: number, spec: QteSpec): number {
  return sceneMs / defenceSlowdown(spec);
}

export type Side = -1 | 0 | 1;

/** Side from held keys or a pointer offset: up = -1, down = 1, none/both = 0. */
export function sideOf(up: boolean | undefined, down: boolean | undefined): Side {
  if (up && !down) return -1;
  if (down && !up) return 1;
  return 0;
}

/** Moves a position along a 0..1 track at `speed` (fraction per second). */
export function stepAlong(pos: number, dir: Side, engineDeltaMs: number, speed: number): number {
  return clamp01(pos + (dir * speed * engineDeltaMs) / 1000);
}

// --- Tackle ---------------------------------------------------------------

/** How far the ball is from the attacker's foot, 0..1 (1 when exposed). */
export function ballExposure(engineTimeMs: number, exposedMs: number): number {
  const d = (engineTimeMs - exposedMs) / 220;
  return Math.exp(-d * d);
}

export function tackleInput(engineTimeMs: number, exposedMs: number, side: Side): QteInput {
  return { kind: 'tackle', error_ms: Math.round(engineTimeMs - exposedMs), side };
}

// --- Interception ---------------------------------------------------------

/** Ball progress along the passing line, 0 (passer) .. 1 (receiver). */
export function passProgress(engineTimeMs: number, passMs: number, crossMs: number): number {
  if (engineTimeMs <= passMs) return 0;
  // The defender's track sits at mid-line.
  return clamp01((0.5 * (engineTimeMs - passMs)) / Math.max(1, crossMs - passMs));
}

export function interceptInput(position: number, movedEngineMs: number | null, crossMs: number): QteInput {
  return {
    kind: 'intercept',
    position: clamp01(position),
    moved_ms: Math.max(0, Math.round(movedEngineMs ?? crossMs)),
  };
}

// --- Aerial duel ----------------------------------------------------------

/** Ball height while dropping: rises then reaches heading height at `peakMs`. */
export function aerialBallHeight(engineTimeMs: number, peakMs: number): number {
  const t = engineTimeMs / Math.max(1, peakMs);
  return Math.max(0, Math.sin(Math.PI * 0.5 * Math.min(t, 2)) * (t < 1 ? 1 : 2 - t));
}

export function aerialInput(position: number, engineTimeMs: number, peakMs: number): QteInput {
  return { kind: 'aerial', position: clamp01(position), error_ms: Math.round(engineTimeMs - peakMs) };
}

// --- Save -----------------------------------------------------------------

/** Where the struck ball is, in goal units, during its flight (0 = boot, 1 = line). */
export function shotPosition(
  engineTimeMs: number,
  cue: DefenceCueOf<'save'>,
): { x: number; y: number; progress: number } {
  const progress = clamp01((engineTimeMs - cue.release_ms) / Math.max(1, cue.flight_ms));
  // Starts from the shooter (centre, below the bar), bends towards the aim.
  const bend = Math.sin(Math.PI * progress) * 0.08 * (cue.aim_x < 0.5 ? -1 : 1);
  return {
    x: 0.5 + (cue.aim_x - 0.5) * progress + bend,
    y: 1.25 + (cue.aim_y - 1.25) * progress,
    progress,
  };
}

export function saveInput(dive: { x: number; y: number }, engineTimeMs: number, releaseMs: number): QteInput {
  return {
    kind: 'save',
    dive_x: dive.x,
    dive_y: dive.y,
    dive_ms: Math.round(engineTimeMs - releaseMs),
  };
}

// --- Rush-out -------------------------------------------------------------

/** Keeper lateral position (goal half-widths) that closes the angle. */
export function closedAngleX(attackerX: number): number {
  return attackerX * 0.5;
}

export function rushOutInput(
  keeperX: number,
  attackerX: number,
  engineTimeMs: number,
  touchMs: number,
): QteInput {
  return {
    kind: 'rush_out',
    offset: keeperX - closedAngleX(attackerX),
    error_ms: Math.round(engineTimeMs - touchMs),
  };
}

// --- Distribution ---------------------------------------------------------

/** Power while held: rises 0→1 in 1.2 s of engine time, then falls back. */
export function distributionPower(heldEngineMs: number): number {
  const p = 2400;
  const x = (((heldEngineMs % p) + p) % p) / p;
  return x < 0.5 ? x * 2 : 2 - x * 2;
}

export function nextTarget(current: number, dir: Side, count: number): number {
  if (count <= 0) return 0;
  return (((current + dir) % count) + count) % count;
}

export function distributionInput(target: number, power: number): QteInput {
  return { kind: 'distribution', target: Math.max(0, Math.round(target)), power: clamp01(power) };
}

/** Time limit (scene ms) after which the QTE resolves on its own. */
export function defenceDeadline(spec: QteSpec): number {
  return spec.duration_ms * defenceSlowdown(spec);
}
