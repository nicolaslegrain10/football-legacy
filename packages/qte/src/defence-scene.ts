// Phaser staging of the defensive and goalkeeper gesture QTEs (FOO-8).
// What the player does lives in ./defence-gesture (pure, tested) and the
// measurements in ./defence; this file only draws. The engine decides the outcome.
import Phaser from 'phaser';
import { clamp01, type Control } from './logic';
import {
  aerialBallHeight,
  ballExposure,
  defenceCue,
  defenceDeadline,
  distributionPower,
  INTERCEPT_TRACK,
  passEndpoints,
  passProgress,
  rushGeometry,
  RUSH,
  shotPosition,
} from './defence';
import { AERIAL_TRACK, DefenceGesture, GOAL, targetPx } from './defence-gesture';
import {
  bindKeys,
  bindPad,
  CHALK,
  GOOD,
  H,
  hex,
  MATE,
  NON_TEXT_MARKS,
  OPPONENT,
  PITCH,
  PITCH_DARK,
  W,
} from './palette';
import type { QteMountOptions } from './scene';
import { GestureTracker } from './touch';

export class DefenceScene extends Phaser.Scene {
  private g!: Phaser.GameObjects.Graphics;
  private readonly gesture: DefenceGesture;
  private readonly accent: number;
  private unbindKeys: (() => void) | null = null;
  private submitted = false;
  /** The first finger down owns the gesture; a second finger is ignored (FOO-13). */
  private readonly finger = new GestureTracker();
  /** True while the app is in the background: the scene clock is frozen. */
  private suspended = false;

  constructor(private readonly opts: QteMountOptions) {
    super('qte-defence');
    this.accent = hex(opts.accent, 0xffd27a);
    this.gesture = new DefenceGesture(opts.spec);
  }

  create(): void {
    this.g = this.add.graphics();
    const control = (c: Control, down: boolean) => this.gesture.control(c, down);
    this.unbindKeys = bindKeys(this.opts.keymap, control);
    const sample = (p: Phaser.Input.Pointer) => ({ x: p.x, y: p.y, touch: p.wasTouch });
    this.input.on('pointerdown', (p: Phaser.Input.Pointer) => {
      if (!this.finger.down(p.id, { x: p.x, y: p.y, t: this.gesture.elapsed })) return;
      this.gesture.pointerDown(sample(p));
    });
    const release = (p: Phaser.Input.Pointer) => {
      if (!this.finger.up(p.id, { x: p.x, y: p.y, t: this.gesture.elapsed })) return;
      this.gesture.pointerUp();
    };
    this.input.on('pointerup', release);
    // A finger lifted outside the canvas must still end the gesture.
    this.input.on('pointerupoutside', release);
    if (typeof document !== 'undefined' && document.hidden) this.suspended = true;
    this.game.events.on(Phaser.Core.Events.HIDDEN, this.suspend, this);
    this.game.events.on(Phaser.Core.Events.VISIBLE, this.resume, this);
    this.game.events.on(Phaser.Core.Events.BLUR, this.interrupt, this);
    this.input.on('pointermove', (p: Phaser.Input.Pointer) => {
      if (this.finger.owns(p.id)) this.gesture.pointerMove(sample(p));
    });
    bindPad(this.input, control);
    this.events.once('shutdown', () => this.cleanup());
    this.events.once('destroy', () => this.cleanup());
    // Test hook: end-to-end tests wait on the scene's own clock and read the
    // cue instead of sleeping for fixed delays.
    const host = this.game.canvas?.parentElement;
    if (host) {
      host.dataset.qteKind = this.opts.spec.defence?.kind ?? '';
      host.dataset.qteCue = JSON.stringify(this.opts.spec.defence);
      host.dataset.qteT = '0';
    }
  }

  private cleanup(): void {
    this.unbindKeys?.();
    this.unbindKeys = null;
    this.game?.events.off(Phaser.Core.Events.HIDDEN, this.suspend, this);
    this.game?.events.off(Phaser.Core.Events.VISIBLE, this.resume, this);
    this.game?.events.off(Phaser.Core.Events.BLUR, this.interrupt, this);
  }

  private suspend(): void {
    this.interrupt();
    this.suspended = true;
  }

  private resume(): void {
    this.suspended = false;
  }

  /** Forgets the stroke and held inputs without submitting anything. */
  private interrupt(): void {
    this.finger.cancel();
    this.gesture.cancelPress();
  }

  override update(_time: number, delta: number): void {
    if (this.suspended) return;
    const gs = this.gesture;
    gs.tick(delta);
    if (gs.result && !this.submitted) {
      this.submitted = true;
      this.cleanup();
      const input = gs.result;
      // Leave the final frame visible briefly so the player sees what he did.
      this.time.delayedCall(this.opts.reducedMotion ? 60 : 420, () => this.opts.onDone(input));
    }
    const host = this.game.canvas?.parentElement;
    if (host) host.dataset.qteT = String(Math.round(gs.t));
    this.draw(gs.t);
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
    if (!this.opts.spec.untimed) this.timeBar(this.gesture.elapsed / defenceDeadline(this.opts.spec));
  }

  private player(x: number, y: number, color: number, r = 13): void {
    this.g.fillStyle(color, 1).fillCircle(x, y, r);
    // Light outline: the player reads on the pitch at 3:1 or better.
    this.g.lineStyle(2, CHALK, 1).strokeCircle(x, y, r);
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
    const guide = NON_TEXT_MARKS.guide;
    g.lineStyle(2, guide.color, guide.alpha).lineBetween(190, 116, 190, 184);
    this.player(ax, 150, OPPONENT);
    this.ball(bx, by);
    // Defender, stretched towards the chosen side once he commits.
    const side = this.gesture.tackleSide ?? 0;
    const dx = this.gesture.tackleSide === null ? 0 : cue.sliding ? 60 : 36;
    this.player(190 + dx, 150 + side * 30, this.accent);
    g.lineStyle(3, ex > 0.6 ? GOOD : CHALK, 1).strokeCircle(bx, by, 12);
  }

  private drawIntercept(t: number): void {
    const cue = defenceCue(this.opts.spec, 'intercept')!;
    const g = this.g;
    // The drawn pass crosses the defender's track exactly at `lane`.
    const { passer, receiver } = passEndpoints(cue.lane);
    const track = INTERCEPT_TRACK;
    const line = NON_TEXT_MARKS.defenderLine;
    g.lineStyle(2, line.color, line.alpha).lineBetween(track.x, track.y0, track.x, track.y0 + track.h);
    this.player(passer.x, passer.y, OPPONENT);
    this.player(receiver.x, receiver.y, OPPONENT);
    const p = passProgress(t, cue.pass_ms, cue.cross_ms);
    const pass = NON_TEXT_MARKS.passLine;
    if (p > 0) g.lineStyle(2, pass.color, pass.alpha).lineBetween(passer.x, passer.y, receiver.x, receiver.y);
    const bx = passer.x + (receiver.x - passer.x) * p + (p === 0 ? 16 : 0);
    const by = passer.y + (receiver.y - passer.y) * p;
    const dy = track.y0 + this.gesture.pos * track.h;
    g.fillStyle(this.accent, 0.18).fillRect(
      track.x - 14,
      dy - cue.reach * track.h,
      28,
      cue.reach * 2 * track.h,
    );
    this.player(track.x, dy, this.accent);
    this.ball(bx, by);
  }

  private drawAerial(t: number): void {
    const cue = defenceCue(this.opts.spec, 'aerial')!;
    const g = this.g;
    const ground = 240;
    const head = ground - 60;
    const x = (v: number) => AERIAL_TRACK.x0 + v * AERIAL_TRACK.w;
    g.lineStyle(3, CHALK, 1).lineBetween(40, ground, 600, ground);
    // Ball shadow marks the drop; it sharpens as the ball comes down.
    const h = aerialBallHeight(t, cue.peak_ms);
    const near = clamp01(t / Math.max(1, cue.peak_ms));
    g.fillStyle(0x0d1a16, 0.25 + 0.45 * near).fillEllipse(
      x(cue.landing),
      ground + 4,
      26 + 20 * (1 - near),
      8,
    );
    // At heading height (the green line) exactly when the jump is expected.
    this.ball(x(cue.landing), head - h * 140, 7);
    this.player(x(cue.attacker_at), ground - 30, OPPONENT);
    const jumped = this.gesture.finished ? 26 : 0;
    this.player(x(this.gesture.pos), ground - 30 - jumped, this.accent);
    const ideal = NON_TEXT_MARKS.ideal;
    g.lineStyle(2, ideal.color, ideal.alpha).lineBetween(40, head, 600, head);
  }

  private drawSave(t: number): void {
    const cue = defenceCue(this.opts.spec, 'save')!;
    const g = this.g;
    g.lineStyle(5, CHALK, 1).strokeRect(GOAL.x, GOAL.y, GOAL.w, GOAL.h);
    g.lineStyle(1, CHALK, 0.4);
    for (let i = 1; i < 6; i++)
      g.lineBetween(GOAL.x + (GOAL.w / 6) * i, GOAL.y, GOAL.x + (GOAL.w / 6) * i, GOAL.y + GOAL.h);
    g.lineStyle(3, CHALK, 1).lineBetween(40, GOAL.y + GOAL.h, 600, GOAL.y + GOAL.h);
    // Keeper: central, then stretched towards his dive.
    const kx = GOAL.x + GOAL.w / 2;
    const ky = GOAL.y + GOAL.h - 50;
    const dive = this.gesture.dive;
    if (dive) {
      const tx = GOAL.x + dive.x * GOAL.w;
      const ty = GOAL.y + dive.y * GOAL.h;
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
    if (!dive) {
      const r = this.gesture.reticle;
      g.lineStyle(3, this.accent, 1).strokeCircle(GOAL.x + r.x * GOAL.w, GOAL.y + r.y * GOAL.h, 16);
    }
  }

  private drawRushOut(t: number): void {
    const cue = defenceCue(this.opts.spec, 'rush_out')!;
    const g = this.g;
    const gs = this.gesture;
    // Top-down: goal on the left, attacker coming from the right.
    const half = RUSH.halfWidthPx;
    const top = { x: RUSH.goalX, y: RUSH.centreY - half };
    const bottom = { x: RUSH.goalX, y: RUSH.centreY + half };
    g.lineStyle(5, CHALK, 1).lineBetween(top.x, top.y, bottom.x, bottom.y);
    g.lineStyle(2, CHALK, 1).strokeRect(RUSH.goalX, RUSH.centreY - 60, 70, 120);
    const run = clamp01(t / Math.max(1, cue.touch_ms));
    const ax = 560 - run * 276;
    const geo = rushGeometry(cue, ax);
    const loose = t > cue.touch_ms ? Math.min(60, (t - cue.touch_ms) / 6) : 0;
    const bx = ax - 16 - loose;
    // Shooting angle from the ball to both posts, outlined to be readable.
    const angle = NON_TEXT_MARKS.shotAngle;
    g.fillStyle(angle.color, 0.15).fillTriangle(bx, geo.ballY, top.x, top.y, bottom.x, bottom.y);
    g.lineStyle(2, angle.color, angle.alpha)
      .lineBetween(bx, geo.ballY, top.x, top.y)
      .lineBetween(bx, geo.ballY, bottom.x, bottom.y);
    // The line the keeper closes: ball to the goal centre. His ideal spot is
    // where it crosses his column (the engine computes it from the same cue).
    g.lineStyle(2, CHALK, 1).lineBetween(bx, geo.ballY, RUSH.goalX, RUSH.centreY);
    this.player(ax, geo.ballY, OPPONENT);
    this.ball(bx, geo.ballY);
    const kx = gs.rushed ? geo.columnX + 70 : geo.columnX;
    const ky = RUSH.centreY + gs.keeperX * half;
    if (cue.assist) {
      const ideal = NON_TEXT_MARKS.ideal;
      g.lineStyle(3, ideal.color, ideal.alpha).strokeCircle(geo.columnX, geo.lineY, 16);
    }
    this.player(kx, ky, this.accent);
  }

  private drawDistribution(t: number): void {
    const cue = defenceCue(this.opts.spec, 'distribution')!;
    const g = this.g;
    const gs = this.gesture;
    const from = { x: 320, y: 278 };
    cue.targets.forEach((tg, i) => {
      const p = targetPx(tg.x, tg.distance);
      if (tg.marked) this.player(p.x + 16, p.y - 12, OPPONENT, 10);
      this.player(p.x, p.y, MATE, 11);
      if (i === gs.target) g.lineStyle(3, this.accent, 1).strokeCircle(p.x, p.y, 20);
    });
    const tgt = cue.targets[gs.target];
    if (tgt) {
      const p = targetPx(tgt.x, tgt.distance);
      const power = gs.chargeFrom === null ? 0 : distributionPower(t - gs.chargeFrom);
      // The dosed ball lands along the line towards the target.
      const len = Math.hypot(p.x - from.x, p.y - from.y) / Math.max(0.05, tgt.distance);
      const ux = (p.x - from.x) / Math.max(1, Math.hypot(p.x - from.x, p.y - from.y));
      const uy = (p.y - from.y) / Math.max(1, Math.hypot(p.x - from.x, p.y - from.y));
      const pass = NON_TEXT_MARKS.passLine;
      g.lineStyle(2, pass.color, pass.alpha).lineBetween(from.x, from.y, p.x, p.y);
      this.ball(from.x + ux * len * power, from.y + uy * len * power, 6);
    }
    this.player(from.x, from.y, this.accent, 12);
  }

  private timeBar(ratio: number): void {
    const r = clamp01(1 - ratio);
    this.g.fillStyle(CHALK, 0.35).fillRect(80, 292, 480, 5);
    this.g.fillStyle(this.accent, 1).fillRect(80, 292, 480 * r, 5);
  }
}
