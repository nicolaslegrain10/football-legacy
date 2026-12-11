// State of a defensive or goalkeeper gesture (FOO-8), without any rendering:
// keyboard, gamepad and pointer (mouse or touch) controls become the raw
// measurement sent to the engine. Phaser only draws this state. No game rule
// lives here: positions, times and the QteInput are measurements.

import type { QteInput, QteSpec } from '@fl/game-contracts';
import { clamp01, type Control } from './logic';
import {
  aerialInput,
  defenceCue,
  defenceDeadline,
  distributionInput,
  distributionPower,
  interceptInput,
  INTERCEPT_TRACK,
  keeperXOfPx,
  nextTarget,
  rushOutInput,
  saveInput,
  sideOf,
  stepAlong,
  tackleInput,
  toEngineMs,
} from './defence';

/** Screen layout (scene pixels) the pointer is mapped through. */
export const GOAL = { x: 160, y: 60, w: 320, h: 160 };
export const AERIAL_TRACK = { x0: 80, w: 480 };

export interface PointerSample {
  x: number;
  y: number;
  /** Finger rather than mouse: there is no hover, so a touch only moves. */
  touch: boolean;
}

/** Pixel of a distribution target (also used to draw it). */
export function targetPx(x: number, distance: number): { x: number; y: number } {
  return { x: 320 + x * 260, y: 270 - distance * 230 };
}

export class DefenceGesture {
  /** Scene time (ms), including the untimed slowdown. */
  elapsed = 0;
  /** Set once, when the gesture is over. */
  result: QteInput | null = null;
  held: Partial<Record<Control, boolean>> = {};
  pointer: { x: number; y: number } | null = null;
  pos = 0.5; // intercept / aerial position along the track
  movedAt: number | null = null; // intercept: first move (engine ms)
  reticle = { x: 0.5, y: 0.5 }; // save, goal units
  dive: { x: number; y: number } | null = null;
  keeperX = 0; // rush-out, goal half-widths
  rushed = false;
  target = 0; // distribution
  chargeFrom: number | null = null;
  tackleSide: number | null = null;
  private touching = false;

  constructor(readonly spec: QteSpec) {
    const intercept = defenceCue(spec, 'intercept');
    if (intercept) this.pos = intercept.start;
    const aerial = defenceCue(spec, 'aerial');
    if (aerial) this.pos = aerial.start;
    const dist = defenceCue(spec, 'distribution');
    if (dist)
      this.target = Math.max(
        0,
        dist.targets.findIndex((t) => !t.marked),
      );
  }

  get finished(): boolean {
    return this.result !== null;
  }

  /** Engine time (ms) since the QTE started. */
  get t(): number {
    return toEngineMs(this.elapsed, this.spec);
  }

  private done(input: QteInput): void {
    if (this.result === null) this.result = input;
  }

  // --- Inputs -------------------------------------------------------------

  control(c: Control, down: boolean): void {
    if (this.finished) return;
    this.held[c] = down;
    const t = this.t;
    switch (this.spec.defence?.kind) {
      case 'tackle':
        if (down && c === 'action') this.tackle(0);
        if (down && c === 'up') this.tackle(-1);
        if (down && c === 'down') this.tackle(1);
        break;
      case 'aerial': {
        const cue = defenceCue(this.spec, 'aerial');
        if (cue && down && c === 'action') this.done(aerialInput(this.pos, t, cue.peak_ms));
        break;
      }
      case 'save':
        if (down && c === 'action') this.diveNow();
        break;
      case 'rush_out': {
        const cue = defenceCue(this.spec, 'rush_out');
        if (cue && down && c === 'action' && !this.rushed) {
          this.rushed = true;
          this.done(rushOutInput(this.keeperX, t, cue.touch_ms));
        }
        break;
      }
      case 'distribution': {
        const cue = defenceCue(this.spec, 'distribution');
        if (!cue) break;
        if (down && (c === 'left' || c === 'up') && this.chargeFrom === null) {
          this.target = nextTarget(this.target, -1, cue.targets.length);
        }
        if (down && (c === 'right' || c === 'down') && this.chargeFrom === null) {
          this.target = nextTarget(this.target, 1, cue.targets.length);
        }
        if (c === 'action' && down && this.chargeFrom === null) this.chargeFrom = t;
        if (c === 'action' && !down && this.chargeFrom !== null) {
          this.done(distributionInput(this.target, distributionPower(t - this.chargeFrom)));
        }
        break;
      }
      default:
        break;
    }
  }

  /**
   * Drops an in-progress press without submitting anything (app sent to the
   * background): held keys, a charge in progress and a finger placed on the
   * defender.
   */
  cancelPress(): void {
    this.held = {};
    this.chargeFrom = null;
    this.touching = false;
  }

  pointerMove(p: PointerSample): void {
    this.pointer = { x: p.x, y: p.y };
  }

  /**
   * Mouse: the click is the action. Finger: with no hover the first contact
   * can only place the defender (aerial duel, rush-out); the action comes on
   * release, so that the player moves before he jumps or leaves the line.
   */
  pointerDown(p: PointerSample): void {
    if (this.finished) return;
    this.pointer = { x: p.x, y: p.y };
    this.touching = p.touch;
    switch (this.spec.defence?.kind) {
      case 'tackle':
        this.tackle(p.y < 120 ? -1 : p.y > 180 ? 1 : 0);
        break;
      case 'save':
        this.reticle = { x: (p.x - GOAL.x) / GOAL.w, y: (p.y - GOAL.y) / GOAL.h };
        this.diveNow();
        break;
      case 'distribution': {
        const cue = defenceCue(this.spec, 'distribution');
        if (cue) {
          let best = this.target;
          let bestD = Number.POSITIVE_INFINITY;
          cue.targets.forEach((tg, i) => {
            const tp = targetPx(tg.x, tg.distance);
            const d = Math.hypot(tp.x - p.x, tp.y - p.y);
            if (d < bestD) {
              bestD = d;
              best = i;
            }
          });
          this.target = best;
        }
        this.control('action', true);
        break;
      }
      case 'aerial':
      case 'rush_out':
        if (p.touch) this.held.action = true;
        else this.control('action', true);
        break;
      default:
        this.control('action', true);
    }
  }

  pointerUp(): void {
    if (this.finished) return;
    const kind = this.spec.defence?.kind;
    if (this.touching && (kind === 'aerial' || kind === 'rush_out')) {
      this.touching = false;
      this.held.action = false;
      this.control('action', true);
      return;
    }
    if (kind === 'tackle' || kind === 'save') return;
    this.control('action', false);
  }

  private tackle(side: -1 | 0 | 1): void {
    const cue = defenceCue(this.spec, 'tackle');
    if (!cue || this.tackleSide !== null) return;
    this.tackleSide = side;
    this.done(tackleInput(this.t, cue.exposed_ms, side));
  }

  private diveNow(): void {
    const cue = defenceCue(this.spec, 'save');
    if (!cue || this.dive) return;
    this.dive = { ...this.reticle };
    this.done(saveInput(this.dive, this.t, cue.release_ms));
  }

  // --- Time ---------------------------------------------------------------

  /** Advances the scene by `deltaMs` of scene time. */
  tick(deltaMs: number): void {
    if (this.finished) return;
    const before = this.t;
    this.elapsed += deltaMs;
    const dt = this.t - before;
    this.move(dt);
    this.deadlines(this.t);
  }

  /** Continuous movement from held keys or the pointer. */
  private move(dt: number): void {
    const spec = this.spec;
    const kind = spec.defence?.kind;
    if (kind === 'intercept') {
      const cue = defenceCue(spec, 'intercept')!;
      let dir = sideOf(this.held.up, this.held.down);
      if (dir === 0 && this.pointer && this.held.action) {
        const target = clamp01((this.pointer.y - INTERCEPT_TRACK.y0) / INTERCEPT_TRACK.h);
        dir = Math.abs(target - this.pos) < 0.01 ? 0 : target < this.pos ? -1 : 1;
      }
      if (dir !== 0) {
        if (this.movedAt === null) this.movedAt = this.t - dt;
        this.pos = stepAlong(this.pos, dir, dt, cue.speed);
      }
    } else if (kind === 'aerial') {
      const cue = defenceCue(spec, 'aerial')!;
      let dir = sideOf(this.held.left, this.held.right);
      if (dir === 0 && this.pointer) {
        const target = clamp01((this.pointer.x - AERIAL_TRACK.x0) / AERIAL_TRACK.w);
        dir = Math.abs(target - this.pos) < 0.01 ? 0 : target < this.pos ? -1 : 1;
      }
      this.pos = stepAlong(this.pos, dir, dt, cue.speed);
    } else if (kind === 'save') {
      const v = (dt / 1000) * 1.4;
      if (this.held.left) this.reticle.x -= v;
      if (this.held.right) this.reticle.x += v;
      if (this.held.up) this.reticle.y -= v * 1.5;
      if (this.held.down) this.reticle.y += v * 1.5;
      if (this.pointer && !this.held.left && !this.held.right && !this.held.up && !this.held.down) {
        this.reticle = {
          x: (this.pointer.x - GOAL.x) / GOAL.w,
          y: (this.pointer.y - GOAL.y) / GOAL.h,
        };
      }
      this.reticle.x = Math.max(-0.2, Math.min(1.2, this.reticle.x));
      this.reticle.y = Math.max(-0.2, Math.min(1.1, this.reticle.y));
    } else if (kind === 'rush_out') {
      const cue = defenceCue(spec, 'rush_out')!;
      let dir = sideOf(this.held.up, this.held.down);
      if (dir === 0 && this.pointer) {
        const target = keeperXOfPx(this.pointer.y);
        dir = Math.abs(target - this.keeperX) < 0.03 ? 0 : target < this.keeperX ? -1 : 1;
      }
      // At the speed the engine accepts (`cue.speed`, half-widths per second).
      this.keeperX = Math.max(-1, Math.min(1, this.keeperX + (dir * cue.speed * dt) / 1000));
    }
  }

  /** Every gesture resolves on its own at its deadline: never a soft-lock. */
  private deadlines(t: number): void {
    const cue = this.spec.defence;
    if (!cue) return;
    if (cue.kind === 'intercept' && t >= cue.cross_ms) {
      this.done(interceptInput(this.pos, this.movedAt, cue.cross_ms));
      return;
    }
    if (this.spec.untimed && cue.kind !== 'save') return;
    if (this.elapsed < defenceDeadline(this.spec)) return;
    switch (cue.kind) {
      case 'tackle':
        this.tackle(0);
        break;
      case 'aerial':
        this.done(aerialInput(this.pos, t, cue.peak_ms));
        break;
      case 'save':
        this.diveNow();
        break;
      case 'rush_out':
        this.rushed = true;
        this.done(rushOutInput(this.keeperX, t, cue.touch_ms));
        break;
      case 'distribution':
        this.done(
          distributionInput(
            this.target,
            this.chargeFrom === null ? 0 : distributionPower(t - this.chargeFrom),
          ),
        );
        break;
      default:
        break;
    }
  }
}
