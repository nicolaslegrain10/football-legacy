// Phaser staging of the defensive and goalkeeper gesture QTEs (FOO-8).
// Measurement helpers live in ./defence; the engine decides the outcome.
import Phaser from 'phaser';
import type { QteInput } from '@fl/game-contracts';
import { clamp01, type Control, controlFor, DEFAULT_KEYMAP, type KeyMap } from './logic';
import {
  aerialBallHeight,
  aerialInput,
  ballExposure,
  closedAngleX,
  defenceCue,
  defenceDeadline,
  distributionInput,
  distributionPower,
  interceptInput,
  nextTarget,
  passProgress,
  rushOutInput,
  saveInput,
  shotPosition,
  sideOf,
  stepAlong,
  tackleInput,
  toEngineMs,
} from './defence';
import type { QteMountOptions } from './scene';

const W = 640;
const H = 300;
const CHALK = 0xf1efe6;
const PITCH = 0x1d3a2f;
const PITCH_DARK = 0x16302a;
const GOOD = 0x9fe2a8;
const BAD = 0xff8c7a;
const OPPONENT = 0xd9534f;
const MATE = 0x7fb8ff;

/** Goal frame on screen (save QTE), in pixels. */
const GOAL = { x: 160, y: 60, w: 320, h: 160 };

function hex(c: string | undefined, fallback: number): number {
  if (!c) return fallback;
  const n = Number.parseInt(c.replace('#', ''), 16);
  return Number.isFinite(n) ? n : fallback;
}

export class DefenceScene extends Phaser.Scene {
  private g!: Phaser.GameObjects.Graphics;
  private elapsed = 0;
  private finished = false;
  private held: Partial<Record<Control, boolean>> = {};
  private pointer: { x: number; y: number } | null = null;
  private accent: number;
  private keymap: KeyMap;
  // Gesture state.
  private pos = 0.5; // intercept / aerial track position
  private movedAt: number | null = null; // intercept: first move (engine ms)
  private reticle = { x: 0.5, y: 0.5 }; // save: goal units
  private dive: { x: number; y: number } | null = null;
  private keeperX = 0; // rush-out: goal half-widths
  private rushed = false;
  private target = 0; // distribution
  private chargeFrom: number | null = null;
  private tackleSide: number | null = null;
  private onKeyDown = (e: KeyboardEvent) => this.handleKey(e, true);
  private onKeyUp = (e: KeyboardEvent) => this.handleKey(e, false);

  constructor(private readonly opts: QteMountOptions) {
    super('qte-defence');
    this.accent = hex(opts.accent, 0xffd27a);
    this.keymap = opts.keymap ?? DEFAULT_KEYMAP;
    const start = defenceCue(opts.spec, 'intercept');
    if (start) this.pos = start.start;
    const dist = defenceCue(opts.spec, 'distribution');
    if (dist)
      this.target = Math.max(
        0,
        dist.targets.findIndex((t) => !t.marked),
      );
  }

  create(): void {
    this.g = this.add.graphics();
    window.addEventListener('keydown', this.onKeyDown);
    window.addEventListener('keyup', this.onKeyUp);
    this.input.on('pointerdown', (p: Phaser.Input.Pointer) => {
      this.pointer = { x: p.x, y: p.y };
      this.pointerAction(true);
    });
    this.input.on('pointerup', () => this.pointerAction(false));
    this.input.on('pointermove', (p: Phaser.Input.Pointer) => {
      this.pointer = { x: p.x, y: p.y };
    });
    const pad = (this.input as unknown as { gamepad?: Phaser.Input.Gamepad.GamepadPlugin }).gamepad;
    const padMap: Record<number, Control> = { 0: 'action', 12: 'up', 13: 'down', 14: 'left', 15: 'right' };
    pad?.on('down', (_p: unknown, b: { index: number }) => {
      const c = padMap[b.index];
      if (c) this.control(c, true);
    });
    pad?.on('up', (_p: unknown, b: { index: number }) => {
      const c = padMap[b.index];
      if (c) this.control(c, false);
    });
    this.events.once('shutdown', () => this.cleanup());
    this.events.once('destroy', () => this.cleanup());
  }

  private cleanup(): void {
    window.removeEventListener('keydown', this.onKeyDown);
    window.removeEventListener('keyup', this.onKeyUp);
  }

  private handleKey(e: KeyboardEvent, down: boolean): void {
    const c = controlFor(e.code, this.keymap);
    if (!c) return;
    e.preventDefault();
    if (e.repeat) return;
    this.control(c, down);
  }

  /** Engine time (ms) since the QTE started. */
  private get t(): number {
    return toEngineMs(this.elapsed, this.opts.spec);
  }

  private done(input: QteInput): void {
    if (this.finished) return;
    this.finished = true;
    this.cleanup();
    this.time.delayedCall(this.opts.reducedMotion ? 60 : 420, () => this.opts.onDone(input));
  }

  private pointerAction(down: boolean): void {
    const spec = this.opts.spec;
    const p = this.pointer;
    if (!p) return;
    switch (spec.defence?.kind) {
      case 'tackle':
        if (down) this.tackle(p.y < 120 ? -1 : p.y > 180 ? 1 : 0);
        break;
      case 'save':
        if (down) {
          this.reticle = { x: (p.x - GOAL.x) / GOAL.w, y: (p.y - GOAL.y) / GOAL.h };
          this.diveNow();
        }
        break;
      case 'distribution': {
        const cue = defenceCue(spec, 'distribution');
        if (cue && down) {
          // Pick the closest target, then hold to charge.
          let best = this.target;
          let bestD = Number.POSITIVE_INFINITY;
          cue.targets.forEach((tg, i) => {
            const tp = this.targetPx(tg.x, tg.distance);
            const d = Math.hypot(tp.x - p.x, tp.y - p.y);
            if (d < bestD) {
              bestD = d;
              best = i;
            }
          });
          this.target = best;
        }
        this.control('action', down);
        break;
      }
      default:
        this.control('action', down);
    }
  }

  private control(c: Control, down: boolean): void {
    if (this.finished) return;
    this.held[c] = down;
    const spec = this.opts.spec;
    const t = this.t;
    switch (spec.defence?.kind) {
      case 'tackle':
        if (down && c === 'action') this.tackle(0);
        if (down && c === 'up') this.tackle(-1);
        if (down && c === 'down') this.tackle(1);
        break;
      case 'aerial': {
        const cue = defenceCue(spec, 'aerial');
        if (cue && down && c === 'action') this.done(aerialInput(this.pos, t, cue.peak_ms));
        break;
      }
      case 'save':
        if (down && c === 'action') this.diveNow();
        break;
      case 'rush_out': {
        const cue = defenceCue(spec, 'rush_out');
        if (cue && down && c === 'action' && !this.rushed) {
          this.rushed = true;
          this.done(rushOutInput(this.keeperX, cue.attacker_x, t, cue.touch_ms));
        }
        break;
      }
      case 'distribution': {
        const cue = defenceCue(spec, 'distribution');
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

  private tackle(side: -1 | 0 | 1): void {
    const cue = defenceCue(this.opts.spec, 'tackle');
    if (!cue || this.tackleSide !== null) return;
    this.tackleSide = side;
    this.done(tackleInput(this.t, cue.exposed_ms, side));
  }

  private diveNow(): void {
    const cue = defenceCue(this.opts.spec, 'save');
    if (!cue || this.dive) return;
    this.dive = { ...this.reticle };
    this.done(saveInput(this.dive, this.t, cue.release_ms));
  }

  override update(_time: number, delta: number): void {
    const before = this.t;
    if (!this.finished) this.elapsed += delta;
    const t = this.t;
    const dt = t - before;
    if (!this.finished) {
      this.move(dt);
      this.deadlines(t);
    }
    this.draw(t);
  }

  /** Continuous movement from held keys or the pointer. */
  private move(dt: number): void {
    const spec = this.opts.spec;
    const kind = spec.defence?.kind;
    if (kind === 'intercept') {
      const cue = defenceCue(spec, 'intercept')!;
      let dir = sideOf(this.held.up, this.held.down);
      if (dir === 0 && this.pointer && this.held.action) {
        const target = clamp01((this.pointer.y - 40) / 220);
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
        const target = clamp01((this.pointer.x - 80) / 480);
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
        this.reticle = { x: (this.pointer.x - GOAL.x) / GOAL.w, y: (this.pointer.y - GOAL.y) / GOAL.h };
      }
      this.reticle.x = Math.max(-0.2, Math.min(1.2, this.reticle.x));
      this.reticle.y = Math.max(-0.2, Math.min(1.1, this.reticle.y));
    } else if (kind === 'rush_out') {
      let dir = sideOf(this.held.up, this.held.down);
      if (dir === 0 && this.pointer) {
        const target = (this.pointer.y - 150) / 60;
        dir = Math.abs(target - this.keeperX) < 0.03 ? 0 : target < this.keeperX ? -1 : 1;
      }
      this.keeperX = Math.max(-1, Math.min(1, this.keeperX + (dir * 1.2 * dt) / 1000));
    }
  }

  /** Every gesture resolves on its own at its deadline: never a soft-lock. */
  private deadlines(t: number): void {
    const spec = this.opts.spec;
    const cue = spec.defence;
    if (!cue) return;
    if (cue.kind === 'intercept' && t >= cue.cross_ms) {
      this.done(interceptInput(this.pos, this.movedAt, cue.cross_ms));
      return;
    }
    if (spec.untimed && cue.kind !== 'save') return;
    if (this.elapsed < defenceDeadline(spec)) return;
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
        this.done(rushOutInput(this.keeperX, cue.attacker_x, t, cue.touch_ms));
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

  private draw(t: number): void {
    const g = this.g;
    g.clear();
    g.fillStyle(PITCH, 1).fillRect(0, 0, W, H);
    for (let i = 0; i < 8; i += 2) g.fillStyle(PITCH_DARK, 1).fillRect(i * 80, 0, 80, H);
    switch (this.opts.spec.defence?.kind) {
      case 'tackle':
        this.drawTackle(t);
        break;
      case 'intercept':
        this.drawIntercept(t);
        break;
      case 'aerial':
        this.drawAerial(t);
        break;
      case 'save':
        this.drawSave(t);
        break;
      case 'rush_out':
        this.drawRushOut(t);
        break;
      case 'distribution':
        this.drawDistribution(t);
        break;
      default:
        break;
    }
    if (!this.opts.spec.untimed) this.timeBar(this.elapsed / defenceDeadline(this.opts.spec));
  }

  private player(x: number, y: number, color: number, r = 13): void {
    this.g.fillStyle(color, 1).fillCircle(x, y, r);
    this.g.lineStyle(2, 0x0d1a16, 0.8).strokeCircle(x, y, r);
  }

  private ball(x: number, y: number, r = 6): void {
    this.g.fillStyle(CHALK, 1).fillCircle(x, y, r);
  }

  private drawTackle(t: number): void {
    const cue = defenceCue(this.opts.spec, 'tackle')!;
    const g = this.g;
    // The attacker runs at the defender; each push exposes the ball.
    const ax = Math.max(250, 560 - (t / Math.max(1, cue.exposed_ms)) * 280);
    const ex = ballExposure(t, cue.exposed_ms);
    const bx = ax - 18 - ex * 46;
    const by = 150 + cue.attacker_side * ex * 34;
    g.lineStyle(2, CHALK, 0.25).lineBetween(190, 116, 190, 184);
    this.player(ax, 150, OPPONENT);
    this.ball(bx, by);
    // Defender, stretched towards the chosen side once he commits.
    const side = this.tackleSide ?? 0;
    const dx = this.tackleSide === null ? 0 : cue.sliding ? 60 : 36;
    this.player(190 + dx, 150 + side * 30, this.accent);
    g.lineStyle(3, ex > 0.6 ? GOOD : CHALK, 0.8).strokeCircle(bx, by, 12);
  }

  private drawIntercept(t: number): void {
    const cue = defenceCue(this.opts.spec, 'intercept')!;
    const g = this.g;
    const laneY = 40 + cue.lane * 220;
    const passer = { x: 80, y: 150 };
    const receiver = { x: 560, y: Math.max(30, Math.min(270, 2 * laneY - 150)) };
    // Defender's track.
    g.lineStyle(2, CHALK, 0.3).lineBetween(320, 40, 320, 260);
    this.player(passer.x, passer.y, OPPONENT);
    this.player(receiver.x, receiver.y, OPPONENT);
    const p = passProgress(t, cue.pass_ms, cue.cross_ms);
    if (p > 0) g.lineStyle(2, CHALK, 0.35).lineBetween(passer.x, passer.y, receiver.x, receiver.y);
    const bx = passer.x + (receiver.x - passer.x) * p + (p === 0 ? 16 : 0);
    const by = passer.y + (receiver.y - passer.y) * p;
    const dy = 40 + this.pos * 220;
    g.fillStyle(this.accent, 0.18).fillRect(306, dy - cue.reach * 220, 28, cue.reach * 440);
    this.player(320, dy, this.accent);
    this.ball(bx, by);
  }

  private drawAerial(t: number): void {
    const cue = defenceCue(this.opts.spec, 'aerial')!;
    const g = this.g;
    const ground = 240;
    const x = (v: number) => 80 + v * 480;
    g.lineStyle(3, CHALK, 0.8).lineBetween(40, ground, 600, ground);
    // Ball shadow marks the drop; it sharpens as the ball comes down.
    const h = aerialBallHeight(t, cue.peak_ms);
    const near = clamp01(t / Math.max(1, cue.peak_ms));
    g.fillStyle(0x0d1a16, 0.25 + 0.45 * near).fillEllipse(
      x(cue.landing),
      ground + 4,
      26 + 20 * (1 - near),
      8,
    );
    this.ball(x(cue.landing), ground - 60 - h * 140, 7);
    // Attacker and defender (heads at heading height when jumping).
    this.player(x(cue.attacker_at), ground - 30, OPPONENT);
    const jumped = this.finished ? 26 : 0;
    this.player(x(this.pos), ground - 30 - jumped, this.accent);
    g.lineStyle(2, GOOD, 0.6).lineBetween(40, ground - 60, 600, ground - 60);
  }

  private drawSave(t: number): void {
    const cue = defenceCue(this.opts.spec, 'save')!;
    const g = this.g;
    g.lineStyle(5, CHALK, 1).strokeRect(GOAL.x, GOAL.y, GOAL.w, GOAL.h);
    g.lineStyle(1, CHALK, 0.2);
    for (let i = 1; i < 6; i++)
      g.lineBetween(GOAL.x + (GOAL.w / 6) * i, GOAL.y, GOAL.x + (GOAL.w / 6) * i, GOAL.y + GOAL.h);
    g.lineStyle(3, CHALK, 0.8).lineBetween(40, GOAL.y + GOAL.h, 600, GOAL.y + GOAL.h);
    // Keeper: central, then stretched towards his dive.
    const kx = GOAL.x + GOAL.w / 2;
    const ky = GOAL.y + GOAL.h - 50;
    if (this.dive) {
      const tx = GOAL.x + this.dive.x * GOAL.w;
      const ty = GOAL.y + this.dive.y * GOAL.h;
      g.lineStyle(14, this.accent, 1).lineBetween(kx, ky + 20, kx + (tx - kx) * 0.8, ky + (ty - ky) * 0.8);
    } else {
      g.fillStyle(this.accent, 1)
        .fillRoundedRect(kx - 18, ky - 30, 36, 80, 10)
        .fillCircle(kx, ky - 42, 13);
    }
    if (t < cue.release_ms) {
      // Run-up: the shooter approaches the ball.
      const run = clamp01(t / cue.release_ms);
      this.player(kx - 70 + run * 50, 290 - run * 10, OPPONENT, 11);
      this.ball(kx, 286, 7);
    } else {
      const s = shotPosition(t, cue);
      this.ball(GOAL.x + s.x * GOAL.w, GOAL.y + s.y * GOAL.h, 5 + 6 * s.progress);
    }
    if (!this.dive) {
      const rx = GOAL.x + this.reticle.x * GOAL.w;
      const ry = GOAL.y + this.reticle.y * GOAL.h;
      g.lineStyle(3, this.accent, 1).strokeCircle(rx, ry, 16);
    }
  }

  private drawRushOut(t: number): void {
    const cue = defenceCue(this.opts.spec, 'rush_out')!;
    const g = this.g;
    // Top-down: goal on the left, attacker coming from the right.
    const post = (s: number) => ({ x: 40, y: 150 + s * 40 });
    g.lineStyle(5, CHALK, 1).lineBetween(post(-1).x, post(-1).y, post(1).x, post(1).y);
    g.lineStyle(2, CHALK, 0.5).strokeRect(40, 90, 70, 120);
    const run = clamp01(t / Math.max(1, cue.touch_ms));
    const ax = 560 - run * 300;
    const ay = 150 + cue.attacker_x * 70;
    const loose = t > cue.touch_ms ? Math.min(60, (t - cue.touch_ms) / 6) : 0;
    const bx = ax - 16 - loose;
    // Shooting angle from the ball to both posts.
    g.fillStyle(BAD, 0.12).fillTriangle(bx, ay, post(-1).x, post(-1).y, post(1).x, post(1).y);
    this.player(ax, ay, OPPONENT);
    this.ball(bx, ay);
    const kx = this.rushed ? 150 : 80;
    const ky = 150 + this.keeperX * 60;
    // Ideal spot hint only on easier settings (wide window).
    if (this.opts.spec.window_ms >= 140) {
      g.lineStyle(2, GOOD, 0.5).strokeCircle(80, 150 + closedAngleX(cue.attacker_x) * 60, 16);
    }
    this.player(kx, ky, this.accent);
  }

  private targetPx(x: number, distance: number): { x: number; y: number } {
    return { x: 320 + x * 260, y: 270 - distance * 230 };
  }

  private drawDistribution(t: number): void {
    const cue = defenceCue(this.opts.spec, 'distribution')!;
    const g = this.g;
    const from = { x: 320, y: 278 };
    cue.targets.forEach((tg, i) => {
      const p = this.targetPx(tg.x, tg.distance);
      if (tg.marked) this.player(p.x + 16, p.y - 12, OPPONENT, 10);
      this.player(p.x, p.y, MATE, 11);
      if (i === this.target) g.lineStyle(3, this.accent, 1).strokeCircle(p.x, p.y, 20);
    });
    const tgt = cue.targets[this.target];
    if (tgt) {
      const p = this.targetPx(tgt.x, tgt.distance);
      const power = this.chargeFrom === null ? 0 : distributionPower(t - this.chargeFrom);
      // The dosed ball lands along the line towards the target.
      const len = Math.hypot(p.x - from.x, p.y - from.y) / Math.max(0.05, tgt.distance);
      const ux = (p.x - from.x) / Math.max(1, Math.hypot(p.x - from.x, p.y - from.y));
      const uy = (p.y - from.y) / Math.max(1, Math.hypot(p.x - from.x, p.y - from.y));
      g.lineStyle(2, CHALK, 0.35).lineBetween(from.x, from.y, p.x, p.y);
      this.ball(from.x + ux * len * power, from.y + uy * len * power, 6);
    }
    this.player(from.x, from.y, this.accent, 12);
  }

  private timeBar(ratio: number): void {
    const r = clamp01(1 - ratio);
    this.g.fillStyle(CHALK, 0.2).fillRect(80, 292, 480, 5);
    this.g.fillStyle(this.accent, 0.9).fillRect(80, 292, 480 * r, 5);
  }
}
