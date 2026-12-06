// Phaser rendering of the seven QTE kinds (timing, direction, sequence, power, strike, contact, penalty). Measurement logic lives in ./logic.
import Phaser from 'phaser';
import type { QteInput, QteKey, QteSpec } from '@fl/game-contracts';
import {
  type Aim,
  aimFromScreen,
  chargePower,
  clamp01,
  clampAim,
  contactClock,
  contactError,
  contactInput,
  type Control,
  controlFor,
  deadlineMs,
  DEFAULT_KEYMAP,
  directionResult,
  drift,
  effectiveCharge,
  effectiveFlight,
  effectivePeriod,
  flightProgress,
  type GoalRect,
  hasExpired,
  type KeyMap,
  penaltyInput,
  pingPong,
  powerAt,
  powerTolerance,
  screenFromAim,
  SequenceTracker,
  StillnessTracker,
  strikeInput,
  timingError,
} from './logic';

export interface QteMountOptions {
  spec: QteSpec;
  onDone: (input: QteInput) => void;
  keymap?: KeyMap;
  reducedMotion?: boolean;
  /** Club colour used for the player's marks. */
  accent?: string;
}

const W = 640;
const H = 300;
const CHALK = 0xf1efe6;
const PITCH = 0x1d3a2f;
const PITCH_DARK = 0x16302a;
const GOOD = 0x9fe2a8;
const BAD = 0xff8c7a;
/** Goal on screen for strike/penalty (aim area extends around it). */
const SHOT_GOAL: GoalRect = { left: 200, top: 70, width: 240, height: 120 };
/** Goal on screen for contact (ball arriving from a cross). */
const CONTACT_GOAL: GoalRect = { left: 220, top: 36, width: 200, height: 100 };
const CONTACT_POINT = { x: 320, y: 232 };
const AIM_SPEED = 0.9; // goal widths per second with keys / d-pad

function hex(c: string | undefined, fallback: number): number {
  if (!c) return fallback;
  const n = Number.parseInt(c.replace('#', ''), 16);
  return Number.isFinite(n) ? n : fallback;
}

class QteScene extends Phaser.Scene {
  private g!: Phaser.GameObjects.Graphics;
  private elapsed = 0;
  private finished = false;
  private reticle = { x: 0.5, y: 0.5 };
  private held: Partial<Record<Control, boolean>> = {};
  private powerStart: number | null = null;
  private tracker: SequenceTracker;
  private flashes: { idx: number; ok: boolean }[] = [];
  /** Strike/penalty reticle (player-controlled, before drift), goal units. */
  private aim: Aim = { x: 0.5, y: 0.5 };
  private contactAim = 0.5;
  private stillness = new StillnessTracker();
  /** Visual follow-through after the measurement (no game rule). */
  private ballTo: { x: number; y: number; t0: number } | null = null;
  /** Render clock, keeps running after the measurement (animations only). */
  private clock = 0;
  private accent: number;
  private keymap: KeyMap;
  private onKeyDown = (e: KeyboardEvent) => this.handleKey(e, true);
  private onKeyUp = (e: KeyboardEvent) => this.handleKey(e, false);

  constructor(private readonly opts: QteMountOptions) {
    super('qte');
    this.tracker = new SequenceTracker(opts.spec.sequence);
    this.accent = hex(opts.accent, 0xffd27a);
    this.keymap = opts.keymap ?? DEFAULT_KEYMAP;
  }

  create(): void {
    this.g = this.add.graphics();
    window.addEventListener('keydown', this.onKeyDown);
    window.addEventListener('keyup', this.onKeyUp);
    this.input.on('pointerdown', (p: Phaser.Input.Pointer) => {
      this.pointerTo(p);
      this.control('action', true);
    });
    this.input.on('pointerup', () => this.control('action', false));
    // A release outside the canvas must still end the charge, or the power
    // would be whatever the deadline happens to catch.
    this.input.on('pointerupoutside', () => this.control('action', false));
    this.input.on('pointermove', (p: Phaser.Input.Pointer) => this.pointerTo(p));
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

  private pointerTo(p: Phaser.Input.Pointer): void {
    if (this.finished) return;
    switch (this.opts.spec.kind) {
      case 'direction':
        this.reticle.x = clamp01((p.x - 160) / 320);
        this.reticle.y = clamp01((p.y - 60) / 160);
        break;
      case 'strike':
      case 'penalty':
        this.aim = aimFromScreen(p.x, p.y, SHOT_GOAL);
        break;
      case 'contact':
        this.contactAim = clamp01((p.x - CONTACT_GOAL.left) / CONTACT_GOAL.width);
        break;
      default:
        break;
    }
  }

  private handleKey(e: KeyboardEvent, down: boolean): void {
    const c = controlFor(e.code, this.keymap);
    if (!c) return;
    e.preventDefault();
    if (e.repeat) return;
    this.control(c, down);
  }

  private done(input: QteInput): void {
    if (this.finished) return;
    this.finished = true;
    this.cleanup();
    // Leave the final frame visible briefly so the player sees what happened.
    this.time.delayedCall(this.opts.reducedMotion ? 60 : 380, () => this.opts.onDone(input));
  }

  private control(c: Control, down: boolean): void {
    if (this.finished) return;
    this.held[c] = down;
    const spec = this.opts.spec;
    switch (spec.kind) {
      case 'timing':
        if (c === 'action' && down) {
          this.done({ kind: 'timing', error_ms: timingError(this.elapsed, effectivePeriod(spec)) });
        }
        break;
      case 'direction':
        if (c === 'action' && down) this.shoot();
        break;
      case 'sequence':
        if (down && c !== 'action') {
          const idx = this.tracker.position;
          const ok = this.tracker.press(c as QteKey);
          this.flashes.push({ idx, ok });
          if (this.tracker.done) this.done(this.tracker.result(this.elapsed));
        }
        break;
      case 'power':
        if (c === 'action' && down && this.powerStart === null) this.powerStart = this.elapsed;
        if (c === 'action' && !down && this.powerStart !== null) {
          const power = powerAt(this.elapsed - this.powerStart, effectivePeriod(spec));
          this.done({ kind: 'power', power });
        }
        break;
      case 'strike':
      case 'penalty':
        // Hold to charge, release to strike.
        if (c === 'action' && down && this.powerStart === null) {
          this.powerStart = this.elapsed;
          // Hesitation is what the goalkeeper reads: stop counting when the charge starts.
          this.stillness.freeze(this.elapsed, this.aim);
        }
        if (c === 'action' && !down && this.powerStart !== null) this.strike();
        break;
      case 'contact':
        if (c === 'action' && down) this.meet();
        break;
    }
  }

  private currentCharge(): number {
    if (this.powerStart === null) return 0;
    return chargePower(this.elapsed - this.powerStart, effectiveCharge(this.opts.spec));
  }

  /** Strike or penalty: measures aim (with drift), power and stillness. */
  private strike(): void {
    const aimed = this.aimedShot();
    const power = this.currentCharge();
    const input =
      this.opts.spec.kind === 'penalty'
        ? penaltyInput(aimed, power, this.stillness.stillMs(this.elapsed))
        : strikeInput(aimed, power);
    this.ballTo = { ...screenFromAim(aimed, SHOT_GOAL), t0: this.clock };
    this.done(input);
  }

  /** Contact: timing relative to the ball's arrival, plus the side aimed. */
  private meet(): void {
    const spec = this.opts.spec;
    const flight = effectiveFlight(spec);
    const t = contactClock(this.elapsed, flight, spec.untimed);
    this.ballTo = {
      x: CONTACT_GOAL.left + this.contactAim * CONTACT_GOAL.width,
      y: CONTACT_GOAL.top + CONTACT_GOAL.height * 0.7,
      t0: this.clock,
    };
    this.done(contactInput(contactError(t, flight), this.contactAim));
  }

  private aimedShot(): Aim {
    // The drift comes from the engine's spec only: the measured difficulty
    // must not depend on a display preference.
    const d = drift(this.elapsed, this.opts.spec.drift);
    // Drift is expressed for the 0..1 direction grid; scale it to the goal.
    return clampAim({ x: this.aim.x + d.dx * 1.2, y: this.aim.y + d.dy * 1.2 });
  }

  private aimed(): { x: number; y: number } {
    const d = drift(
      this.elapsed,
      this.opts.reducedMotion ? this.opts.spec.drift * 0.5 : this.opts.spec.drift,
    );
    return { x: clamp01(this.reticle.x + d.dx), y: clamp01(this.reticle.y + d.dy) };
  }

  private shoot(): void {
    const r = directionResult(this.aimed());
    this.done({ kind: 'direction', zone: r.zone, offset: r.offset });
  }

  override update(_time: number, delta: number): void {
    if (!this.finished) this.elapsed += delta;
    this.clock += delta;
    const spec = this.opts.spec;
    // Timeouts: `deadlineMs` is the only source. The action resolves anyway;
    // it is never a soft-lock.
    if (!this.finished && hasExpired(spec, this.elapsed)) this.resolveOnDeadline();
    if ((spec.kind === 'strike' || spec.kind === 'penalty') && !this.finished) {
      const v = (delta / 1000) * AIM_SPEED;
      const a = { ...this.aim };
      if (this.held.left) a.x -= v;
      if (this.held.right) a.x += v;
      if (this.held.up) a.y -= v * 0.6;
      if (this.held.down) a.y += v * 0.6;
      this.aim = clampAim(a);
      this.stillness.update(this.elapsed, this.aim);
    }
    if (spec.kind === 'contact' && !this.finished) {
      const v = (delta / 1000) * AIM_SPEED;
      if (this.held.left) this.contactAim = clamp01(this.contactAim - v);
      if (this.held.right) this.contactAim = clamp01(this.contactAim + v);
    }
    if (spec.kind === 'direction' && !this.finished) {
      const v = (delta / 1000) * 0.7;
      if (this.held.left) this.reticle.x = clamp01(this.reticle.x - v);
      if (this.held.right) this.reticle.x = clamp01(this.reticle.x + v);
      if (this.held.up) this.reticle.y = clamp01(this.reticle.y - v);
      if (this.held.down) this.reticle.y = clamp01(this.reticle.y + v);
    }
    this.draw();
  }

  private resolveOnDeadline(): void {
    const spec = this.opts.spec;
    switch (spec.kind) {
      case 'timing':
        this.done({ kind: 'timing', error_ms: spec.duration_ms });
        break;
      case 'direction':
        this.shoot();
        break;
      case 'sequence':
        this.done(this.tracker.result(this.elapsed));
        break;
      case 'power': {
        // A charge still held at the deadline counts as it is; none counts as 0.
        const power =
          this.powerStart === null ? 0 : powerAt(this.elapsed - this.powerStart, effectivePeriod(spec));
        this.done({ kind: 'power', power });
        break;
      }
      case 'strike':
      case 'penalty':
        this.strike();
        break;
      case 'contact':
        this.meet();
        break;
    }
  }

  private draw(): void {
    const g = this.g;
    g.clear();
    g.fillStyle(PITCH, 1).fillRect(0, 0, W, H);
    // Mown stripes.
    for (let i = 0; i < 8; i += 2) g.fillStyle(PITCH_DARK, 1).fillRect(i * 80, 0, 80, H);
    switch (this.opts.spec.kind) {
      case 'timing':
        this.drawTiming();
        break;
      case 'direction':
        this.drawDirection();
        break;
      case 'sequence':
        this.drawSequence();
        break;
      case 'power':
        this.drawPower();
        break;
      case 'strike':
      case 'penalty':
        this.drawShot();
        break;
      case 'contact':
        this.drawContact();
        break;
    }
  }

  private drawGoal(goal: GoalRect, groundY: number): void {
    const g = this.g;
    g.lineStyle(1, CHALK, 0.22);
    for (let i = 1; i < 6; i++) {
      const x = goal.left + (goal.width / 6) * i;
      g.lineBetween(x, goal.top, x, goal.top + goal.height);
    }
    for (let i = 1; i < 3; i++) {
      const y = goal.top + (goal.height / 3) * i;
      g.lineBetween(goal.left, y, goal.left + goal.width, y);
    }
    g.lineStyle(3, CHALK, 0.8).lineBetween(40, groundY, 600, groundY);
    g.lineStyle(5, CHALK, 1);
    g.lineBetween(goal.left, goal.top + goal.height, goal.left, goal.top);
    g.lineBetween(goal.left, goal.top, goal.left + goal.width, goal.top);
    g.lineBetween(goal.left + goal.width, goal.top, goal.left + goal.width, goal.top + goal.height);
  }

  private drawKeeper(goal: GoalRect): void {
    // Neutral stance: the keeper never reveals the dive before the strike.
    const cx = goal.left + goal.width / 2;
    const bottom = goal.top + goal.height;
    this.g
      .fillStyle(0x0d1a16, 0.85)
      .fillRoundedRect(cx - 16, bottom - 76, 32, 76, 8)
      .fillCircle(cx, bottom - 88, 12);
  }

  private drawBallFlight(fromX: number, fromY: number): void {
    if (!this.ballTo) return;
    const k = this.opts.reducedMotion ? 1 : clamp01((this.clock - this.ballTo.t0) / 300);
    const x = fromX + (this.ballTo.x - fromX) * k;
    const y = fromY + (this.ballTo.y - fromY) * k;
    this.g.fillStyle(0xffffff, 1).fillCircle(x, y, 7);
  }

  private drawShot(): void {
    const g = this.g;
    const spec = this.opts.spec;
    const groundY = SHOT_GOAL.top + SHOT_GOAL.height;
    this.drawGoal(SHOT_GOAL, groundY);
    this.drawKeeper(SHOT_GOAL);
    // Penalty spot / ball.
    if (!this.ballTo) g.fillStyle(0xffffff, 1).fillCircle(320, 270, 7);
    this.drawBallFlight(320, 270);
    if (!this.finished) {
      const p = screenFromAim(this.aimedShot(), SHOT_GOAL);
      g.lineStyle(3, this.accent, 1).strokeCircle(p.x, p.y, 13);
      g.lineBetween(p.x - 20, p.y, p.x - 6, p.y).lineBetween(p.x + 6, p.y, p.x + 20, p.y);
      g.lineBetween(p.x, p.y - 20, p.x, p.y - 6).lineBetween(p.x, p.y + 6, p.x, p.y + 20);
    }
    // Power gauge with the dosing band.
    const x = 560;
    const y0 = 250;
    const h = 180;
    const tol = powerTolerance(spec);
    g.lineStyle(3, CHALK, 0.9).strokeRect(x, y0 - h, 28, h);
    // Dosing band, kept inside the gauge.
    const hi = clamp01(spec.target_power + tol);
    const lo = clamp01(spec.target_power - tol);
    g.fillStyle(GOOD, 0.35).fillRect(x, y0 - hi * h, 28, (hi - lo) * h);
    const pw = this.currentCharge();
    g.fillStyle(this.accent, 1).fillRect(x + 5, y0 - pw * h, 18, pw * h);
    this.timeBar();
  }

  private drawContact(): void {
    const g = this.g;
    const spec = this.opts.spec;
    const flight = effectiveFlight(spec);
    const goal = CONTACT_GOAL;
    this.drawGoal(goal, goal.top + goal.height);
    this.drawKeeper(goal);
    // Side aimed, on the goal line.
    const ax = goal.left + this.contactAim * goal.width;
    g.lineStyle(2, this.accent, 0.9).lineBetween(
      CONTACT_POINT.x,
      CONTACT_POINT.y - 14,
      ax,
      goal.top + goal.height - 8,
    );
    g.fillStyle(this.accent, 1).fillTriangle(
      ax - 8,
      goal.top + goal.height,
      ax + 8,
      goal.top + goal.height,
      ax,
      goal.top + goal.height - 14,
    );
    // Contact ring: lights up while the ball is inside the contact window.
    const t = contactClock(this.elapsed, flight, spec.untimed);
    const inWindow = Math.abs(t - flight) <= spec.window_ms;
    g.lineStyle(inWindow ? 4 : 2, inWindow ? GOOD : CHALK, inWindow ? 1 : 0.7).strokeCircle(
      CONTACT_POINT.x,
      CONTACT_POINT.y,
      18,
    );
    if (this.ballTo) {
      this.drawBallFlight(CONTACT_POINT.x, CONTACT_POINT.y);
      return;
    }
    // Incoming cross: quadratic arc from the wing to the contact point, then beyond.
    const k = flightProgress(t, flight);
    const sx = 40;
    const sy = 70;
    const cx = 170;
    const cy = -10;
    let bx: number;
    let by: number;
    if (k <= 1) {
      const u = 1 - k;
      bx = u * u * sx + 2 * u * k * cx + k * k * CONTACT_POINT.x;
      by = u * u * sy + 2 * u * k * cy + k * k * CONTACT_POINT.y;
    } else {
      // Missed: the ball carries on along its final direction.
      const dx = 2 * (CONTACT_POINT.x - cx);
      const dy = 2 * (CONTACT_POINT.y - cy);
      bx = CONTACT_POINT.x + dx * (k - 1);
      by = CONTACT_POINT.y + dy * (k - 1);
    }
    g.fillStyle(0x000000, 0.25).fillEllipse(bx, CONTACT_POINT.y + 30, 14, 5);
    g.fillStyle(0xffffff, 1).fillCircle(bx, by, 7);
    this.timeBar();
  }

  private drawTiming(): void {
    const g = this.g;
    const spec = this.opts.spec;
    const period = effectivePeriod(spec);
    const x0 = 80;
    const x1 = 560;
    const y = 150;
    const halfWin = Math.min(0.45, spec.window_ms / (period / 2));
    g.lineStyle(3, CHALK, 0.9).strokeRect(x0, y - 14, x1 - x0, 28);
    g.fillStyle(GOOD, 0.35).fillRect(x0 + (0.5 - halfWin) * (x1 - x0), y - 14, halfWin * 2 * (x1 - x0), 28);
    g.lineStyle(2, GOOD, 1).lineBetween(320, y - 22, 320, y + 22);
    const m = pingPong(this.elapsed, period);
    g.fillStyle(this.accent, 1).fillCircle(x0 + m * (x1 - x0), y, 11);
  }

  private drawDirection(): void {
    const g = this.g;
    // Goal frame and net grid.
    g.lineStyle(5, CHALK, 1).strokeRect(160, 60, 320, 160);
    g.lineStyle(1, CHALK, 0.25);
    for (let i = 1; i < 3; i++) g.lineBetween(160 + (320 / 3) * i, 60, 160 + (320 / 3) * i, 220);
    g.lineBetween(160, 140, 480, 140);
    g.lineStyle(3, CHALK, 0.8).lineBetween(40, 220, 600, 220);
    // Keeper silhouette (no hint about the dive).
    g.fillStyle(0x0d1a16, 0.85).fillRoundedRect(300, 120, 40, 100, 10).fillCircle(320, 108, 15);
    const a = this.aimed();
    const x = 160 + a.x * 320;
    const y = 60 + a.y * 160;
    g.lineStyle(3, this.accent, 1).strokeCircle(x, y, 16);
    g.lineBetween(x - 24, y, x - 8, y).lineBetween(x + 8, y, x + 24, y);
    g.lineBetween(x, y - 24, x, y - 8).lineBetween(x, y + 8, x, y + 24);
    this.timeBar();
  }

  private drawSequence(): void {
    const g = this.g;
    const keys = this.opts.spec.sequence;
    const size = 56;
    const gap = 18;
    const total = keys.length * size + (keys.length - 1) * gap;
    const x0 = (W - total) / 2;
    keys.forEach((k, i) => {
      const cx = x0 + i * (size + gap) + size / 2;
      const cy = 150;
      const flash = this.flashes.find((f) => f.idx === i);
      const current = i === this.tracker.position;
      const color = flash ? (flash.ok ? GOOD : BAD) : current ? this.accent : CHALK;
      g.lineStyle(current ? 4 : 2, color, flash || current ? 1 : 0.6).strokeRoundedRect(
        cx - size / 2,
        cy - size / 2,
        size,
        size,
        8,
      );
      g.fillStyle(color, flash || current ? 1 : 0.6);
      const r = 14;
      const pts: Record<QteKey, number[]> = {
        up: [cx, cy - r, cx - r, cy + r * 0.6, cx + r, cy + r * 0.6],
        down: [cx, cy + r, cx - r, cy - r * 0.6, cx + r, cy - r * 0.6],
        left: [cx - r, cy, cx + r * 0.6, cy - r, cx + r * 0.6, cy + r],
        right: [cx + r, cy, cx - r * 0.6, cy - r, cx - r * 0.6, cy + r],
      };
      const p = pts[k];
      g.fillTriangle(p[0]!, p[1]!, p[2]!, p[3]!, p[4]!, p[5]!);
    });
    this.timeBar();
  }

  private drawPower(): void {
    const g = this.g;
    const spec = this.opts.spec;
    const x = 300;
    const y0 = 250;
    const h = 200;
    const tol = powerTolerance(spec);
    g.lineStyle(3, CHALK, 0.9).strokeRect(x, y0 - h, 40, h);
    const hi = clamp01(spec.target_power + tol);
    const lo = clamp01(spec.target_power - tol);
    g.fillStyle(GOOD, 0.35).fillRect(x, y0 - hi * h, 40, (hi - lo) * h);
    g.lineStyle(2, GOOD, 1).lineBetween(
      x - 10,
      y0 - spec.target_power * h,
      x + 50,
      y0 - spec.target_power * h,
    );
    const p = this.powerStart === null ? 0 : powerAt(this.elapsed - this.powerStart, effectivePeriod(spec));
    g.fillStyle(this.accent, 1).fillRect(x + 6, y0 - p * h, 28, p * h);
  }

  private timeBar(): void {
    const deadline = deadlineMs(this.opts.spec);
    if (deadline === null) return;
    const r = clamp01(1 - this.elapsed / deadline);
    this.g.fillStyle(CHALK, 0.2).fillRect(80, 280, 480, 6);
    this.g.fillStyle(this.accent, 0.9).fillRect(80, 280, 480 * r, 6);
  }
}

/** Mounts a QTE into `parent`; returns a disposer. */
export function mountQte(parent: HTMLElement, opts: QteMountOptions): () => void {
  const game = new Phaser.Game({
    type: Phaser.AUTO,
    parent,
    width: W,
    height: H,
    backgroundColor: '#1d3a2f',
    scale: { mode: Phaser.Scale.FIT, autoCenter: Phaser.Scale.CENTER_BOTH },
    input: { gamepad: true },
    audio: { noAudio: true },
    banner: false,
    scene: new QteScene(opts),
  });
  return () => game.destroy(true);
}
