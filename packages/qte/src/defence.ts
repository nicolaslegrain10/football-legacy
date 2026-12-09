// Defensive and goalkeeper gesture QTEs (FOO-8): pure staging and
// measurement helpers. The engine sends a `DefenceCue` describing what to
// read; the UI stages it and returns raw measurements in engine time
// (untimed mode only slows the staging). No game rule lives here: the Rust
// engine alone decides fouls, failures and quality.

import type { DefenceCue, QteInput, QteSpec } from '@fl/game-contracts';
import { clamp01, pingPong, UNTIMED_FACTOR } from './logic';

export type DefenceKind = DefenceCue['kind'];
export type DefenceCueOf<K extends DefenceKind> = Extract<DefenceCue, { kind: K }>;

/** The cue of a defensive QTE, if `spec` is one of `kind`. */
export function defenceCue<K extends DefenceKind>(spec: QteSpec, kind: K): DefenceCueOf<K> | null {
  const c = spec.defence;
  return c && c.kind === kind ? (c as DefenceCueOf<K>) : null;
}

/** Untimed (accessibility) mode stages the scene slower. */
export function defenceSlowdown(spec: QteSpec): number {
  return spec.untimed ? UNTIMED_FACTOR : 1;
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

/**
 * Ends of the drawn pass (scene pixels, passer on the left, receiver on the
 * right) so that the line crosses the defender's track at mid-line exactly at
 * `lane` (0..1 along the track, which spans y 40..260), for every lane.
 */
export const INTERCEPT_TRACK = { x: 320, y0: 40, h: 220 } as const;
export function passEndpoints(lane: number): {
  passer: { x: number; y: number };
  receiver: { x: number; y: number };
} {
  const laneY = INTERCEPT_TRACK.y0 + clamp01(lane) * INTERCEPT_TRACK.h;
  // Keep both ends on the pitch (y 30..270) whatever the lane.
  const d = Math.min(120, laneY - 30, 270 - laneY);
  return { passer: { x: 80, y: laneY - d }, receiver: { x: 560, y: laneY + d } };
}

export function interceptInput(position: number, movedEngineMs: number | null, crossMs: number): QteInput {
  return {
    kind: 'intercept',
    position: clamp01(position),
    moved_ms: Math.max(0, Math.round(movedEngineMs ?? crossMs)),
  };
}

// --- Aerial duel ----------------------------------------------------------

/**
 * Ball height above heading height while it drops: 1 at the start, exactly 0
 * (heading height) at `peakMs`, then below it (never under -0.4, the ground).
 * The drawn ball therefore is at head height exactly when the engine expects
 * the jump.
 */
export function aerialBallHeight(engineTimeMs: number, peakMs: number): number {
  const t = Math.max(0, engineTimeMs) / Math.max(1, peakMs);
  return Math.max(-0.4, 1 - t * t);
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

/** Top-down layout (scene pixels): goal on the left, lateral axis vertical. */
export const RUSH = { goalX: 40, centreY: 150, halfWidthPx: 50 } as const;

/** Keeper lateral position (goal half-widths) from his vertical pixel. */
export function keeperXOfPx(py: number): number {
  return (py - RUSH.centreY) / RUSH.halfWidthPx;
}

/**
 * The drawn geometry of the rush-out: the line from the ball to the goal
 * centre, and the keeper's column at `depth` of the way along it. Pure
 * drawing: the engine computes the ideal position from the same cue
 * (`attacker_x * depth`), and this line passes through it by construction.
 */
export function rushGeometry(cue: DefenceCueOf<'rush_out'>, ballX: number) {
  const ballY = RUSH.centreY + cue.attacker_x * RUSH.halfWidthPx;
  const columnX = RUSH.goalX + cue.depth * (ballX - RUSH.goalX);
  const lineY = RUSH.centreY + cue.depth * (ballY - RUSH.centreY);
  return { ballY, columnX, lineY };
}

export function rushOutInput(keeperX: number, engineTimeMs: number, touchMs: number): QteInput {
  return {
    kind: 'rush_out',
    keeper_x: Math.max(-1, Math.min(1, keeperX)),
    error_ms: Math.round(engineTimeMs - touchMs),
  };
}

// --- Distribution ---------------------------------------------------------

/** Power while held: rises 0→1 in 1.2 s of engine time, then falls back. */
export function distributionPower(heldEngineMs: number): number {
  return pingPong(heldEngineMs, 2400);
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
  // An interception resolves when the ball crosses the track, not later.
  const end = spec.defence?.kind === 'intercept' ? spec.defence.cross_ms : spec.duration_ms;
  return end * defenceSlowdown(spec);
}
