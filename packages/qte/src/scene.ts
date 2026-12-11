// Phaser rendering of the QTE kinds (incl. the FOO-6 strike, contact and penalty). Measurement logic lives in ./logic.
import Phaser from 'phaser';
import type { QteInput, QteKey, QteSpec } from '@fl/game-contracts';
import {
  type Aim,
  aimFromScreen,
  ballArc,
  chargePower,
  clampAim,
  contactClock,
  contactError,
  contactInput,
  deadlineMs,
  effectiveCharge,
  effectiveFlight,
  flightProgress,
  type GoalRect,
  hasExpired,
  penaltyInput,
  powerTolerance,
  screenFromAim,
  StillnessTracker,
  strikeInput,
  ballProgress,
  clamp01,
  controlInput,
  cueOf,
  cushionAt,
  defenderLean,
  dribbleInput,
  engineMs,
  type GestureSide,
  dosageZone,
  isGestureKind,
  matePosition,
  passFlightMs,
  passInput,
  passPower,
  pointerOrientation,
  sideFromKeys,
  timeScale,
  type Control,
  DEFAULT_KEYMAP,
  directionResult,
  drift,
  effectivePeriod,
  type KeyMap,
  pingPong,
  powerAt,
  SequenceTracker,
  timingError,
} from './logic';
import { DefenceScene } from './defence-scene';
import { GestureTracker, guardTouchSurface } from './touch';
import {
  bindKeys,
  bindPad,
  BAD,
  CHALK,
  GOOD,
  H,
  hex,
  PITCH,
  PITCH_DARK,
  qtePalette,
  toPhaser,
  type QtePalette,
  W,
} from './palette';
import { type Shape, TIMING_BAR, timingFeedback, type TimingFeedback, timingLayout } from './timing-view';

export { mountOutcome, type OutcomeMountOptions } from './defence-outcome-scene';

export interface QteMountOptions {
  spec: QteSpec;
  onDone: (input: QteInput) => void;
  keymap?: KeyMap;
  reducedMotion?: boolean;
  /** Club colour used for the player's marks. */
  accent?: string;
  /**
   * Element that mirrors the scene state in `data-*` attributes (phase, cue
   * moment, ball position), so tests and tools can read what is staged.
   */
  stateTarget?: HTMLElement;
  /** High-contrast display preference: thicker zone borders and notches. */
  highContrast?: boolean;
  /** Localised feedback labels shown at the press position (timing QTE). */
  feedbackLabels?: Partial<Record<TimingFeedback, string>>;
  /** Called with the feedback shown, e.g. to announce it to screen readers. */
  onFeedback?: (feedback: TimingFeedback) => void;
}

/** Goal on screen for strike/penalty (aim area extends around it). */
const SHOT_GOAL: GoalRect = { left: 200, top: 70, width: 240, height: 120 };
/** Goal on screen for contact (ball arriving from a cross). */
const CONTACT_GOAL: GoalRect = { left: 220, top: 36, width: 200, height: 100 };
const CONTACT_POINT = { x: 320, y: 232 };
const AIM_SPEED = 0.9; // goal widths per second with keys / d-pad
const OPPONENT = 0x0d1a16;
const MATE = 0x7fc8f8;
/** Dribble animation: the escape lasts this many engine ms. */
const ESCAPE_MS = 400;
/** Dribble and control: the protagonist's spot on screen. */
const DRIBBLER = { x: 220, y: 150 };
const RECEIVER = { x: 430, y: 170 };
/** Pass: run line of the teammate, and the passer. */
const RUN = { x0: 90, x1: 600, y: 80 };
const PASSER = { x: 120, y: 240 };

export class QteScene extends Phaser.Scene {
  private g!: Phaser.GameObjects.Graphics;
  /** Time the player acted in: stops when the QTE ends. Measurements use it. */
  private elapsed = 0;
  /** Display clock: never stops, so the result keeps animating after the gesture. */
  private clock = 0;
  private lastBall = { x: 0, y: 0 };
  /** True once the mouse was used (clicked) during this QTE. */
  private pointerUsed = false;
  private finished = false;
  private reticle = { x: 0.5, y: 0.5 };
  private held: Partial<Record<Control, boolean>> = {};
  private powerStart: number | null = null;
  private tracker: SequenceTracker;
  private flashes: { idx: number; ok: boolean }[] = [];
  private accent: number;
  private palette: QtePalette;
  /** Timing QTE: elapsed time at the press, freezes the cursor and its marker. */
  private pressedAt: number | null = null;
  private keymap: KeyMap;
  private pointer: { x: number; y: number } | null = null;
  private dribbleSide: GestureSide | null = null;
  private dribbleAt = 0;
  private passAim = 0.6;
  private passRelease: { aim: number; power: number; at: number } | null = null;
  private touchAt: number | null = null;
  /** Strike/penalty reticle (player-controlled, before drift), goal units. */
  private aim: Aim = { x: 0.5, y: 0.5 };
  private contactAim = 0.5;
  private stillness = new StillnessTracker();
  /** Visual follow-through after the measurement (no game rule). */
  private ballTo: { x: number; y: number; t0: number } | null = null;
  private unbindKeys: (() => void) | null = null;
  /** The first finger down owns the gesture; extra fingers are ignored (FOO-13). */
  private gestures = new GestureTracker();
  /** True while the app is in the background: the QTE clock is frozen. */
  private suspended = false;

  constructor(private readonly opts: QteMountOptions) {
    super('qte');
    this.tracker = new SequenceTracker(opts.spec.sequence);
    this.accent = hex(opts.accent, 0xffd27a);
    this.palette = qtePalette(opts.accent, { highContrast: opts.highContrast });
    this.keymap = opts.keymap ?? DEFAULT_KEYMAP;
  }

  create(): void {
    this.g = this.add.graphics();
    this.unbindKeys = bindKeys(this.keymap, (c, down) => {
      // The keyboard takes over from a mouse used earlier in this QTE.
      if (down) this.pointerUsed = false;
      this.control(c, down);
    });
    this.input.on('pointerdown', (p: Phaser.Input.Pointer) => {
      if (!this.gestures.down(p.id, { x: p.x, y: p.y, t: this.elapsed })) return;
      this.pointerUsed = true;
      this.pointerTo(p);
      this.control('action', true);
    });
    const release = (p: Phaser.Input.Pointer) => {
      const g = this.gestures.up(p.id, { x: p.x, y: p.y, t: this.elapsed });
      if (!g) return;
      // A quick swipe is an arrow, but only where the QTE reads arrows as
      // discrete steps: elsewhere the stroke position is the aim itself.
      if (g.kind === 'swipe' && this.opts.spec.kind === 'sequence') {
        this.control(g.dir, true);
        this.control(g.dir, false);
      }
      this.control('action', false);
    };
    this.input.on('pointerup', release);
    // A release outside the canvas must still end the charge, or the power
    // would be whatever the deadline happens to catch.
    this.input.on('pointerupoutside', release);
    // App sent to the background (Android home, call, notification shade):
    // freeze the QTE clock and drop held inputs so nothing resolves alone.
    if (typeof document !== 'undefined' && document.hidden) this.suspended = true;
    this.game.events.on(Phaser.Core.Events.HIDDEN, this.suspend, this);
    this.game.events.on(Phaser.Core.Events.VISIBLE, this.resume, this);
    this.game.events.on(Phaser.Core.Events.BLUR, this.interrupt, this);
    this.input.on('pointermove', (p: Phaser.Input.Pointer) => {
      if (this.gestures.owns(p.id)) this.pointerTo(p);
    });
    bindPad(this.input, (c, down) => this.control(c, down));
    this.events.once('shutdown', () => this.cleanup());
    this.events.once('destroy', () => this.cleanup());
  }

  private cleanup(): void {
    this.unbindKeys?.();
    this.unbindKeys = null;
    this.game?.events.off(Phaser.Core.Events.HIDDEN, this.suspend, this);
    this.game?.events.off(Phaser.Core.Events.VISIBLE, this.resume, this);
    this.game?.events.off(Phaser.Core.Events.BLUR, this.interrupt, this);
  }

  /** Phaser only relies on the browser throttling frames, which a WebView does not guarantee. */
  private suspend(): void {
    this.interrupt();
    this.suspended = true;
  }

  private resume(): void {
    this.suspended = false;
  }

  /** Cancels an in-progress press without submitting anything. */
  private interrupt(): void {
    this.gestures.cancel();
    this.held = {};
    this.powerStart = null;
    this.touchAt = null;
    // The scene does not update while suspended: publish the dropped press now.
    this.publishState();
  }

  private pointerTo(p: Phaser.Input.Pointer): void {
    this.pointer = { x: p.x, y: p.y };
    if (this.opts.spec.kind === 'pass' && !this.passRelease) {
      this.passAim = clamp01((p.x - RUN.x0) / (RUN.x1 - RUN.x0));
    }
    switch (this.opts.spec.kind) {
      case 'direction':
        this.reticle.x = clamp01((p.x - 160) / 320);
        this.reticle.y = clamp01((p.y - 60) / 160);
        break;
      case 'strike':
      case 'penalty':
        if (!this.finished) this.aim = aimFromScreen(p.x, p.y, SHOT_GOAL);
        break;
      case 'contact':
        if (!this.finished) this.contactAim = clamp01((p.x - CONTACT_GOAL.left) / CONTACT_GOAL.width);
        break;
      default:
        break;
    }
  }

  private done(input: QteInput, showMs = 380): void {
    if (this.finished) return;
    this.finished = true;
    this.cleanup();
    // Leave the final frames visible (the display clock keeps running) so the
    // player sees what happened.
    this.time.delayedCall(this.opts.reducedMotion ? 60 : showMs, () => this.opts.onDone(input));
  }

  /** Engine time on the display clock: keeps running after the gesture. */
  private displayNow(): number {
    return engineMs(this.clock, this.opts.spec);
  }

  /** Engine time elapsed since the QTE started. */
  private now(): number {
    return engineMs(this.elapsed, this.opts.spec);
  }

  private dribble(side: GestureSide): void {
    const cue = cueOf(this.opts.spec, 'dribble');
    if (!cue || this.dribbleSide !== null) return;
    this.dribbleSide = side;
    this.dribbleAt = this.clock;
    const showMs = ESCAPE_MS * timeScale(this.opts.spec) + 150;
    this.done(dribbleInput(side, this.now(), cue.commit_ms), showMs);
  }

  private releasePass(): void {
    const cue = cueOf(this.opts.spec, 'pass');
    if (!cue || this.passRelease || this.powerStart === null) return;
    const power = passPower(engineMs(this.elapsed - this.powerStart, this.opts.spec), cue.charge_ms);
    this.passRelease = { aim: this.passAim, power, at: this.clock };
    // The whole flight stays visible, also in slow (untimed) mode.
    const flight = passFlightMs(cue, power) * timeScale(this.opts.spec);
    this.done(passInput(this.passAim, power, this.now()), flight + 250);
  }

  /** Orientation pointed by the mouse around row `y` (0 if unused or neutral). */
  private pointerSide(y: number): GestureSide {
    return pointerOrientation(this.pointer?.y ?? null, y, this.pointerUsed);
  }

  private releaseControl(): void {
    const cue = cueOf(this.opts.spec, 'control');
    if (!cue || this.touchAt === null) return;
    const cushion = cushionAt(engineMs(this.elapsed - this.touchAt, this.opts.spec), cue.cushion_full_ms);
    const turn = this.turnChoice();
    const touch = engineMs(this.touchAt, this.opts.spec);
    this.done(controlInput(touch, cue.arrival_ms, cushion, turn), 480);
  }

  private control(c: Control, down: boolean): void {
    if (this.finished) return;
    this.held[c] = down;
    const spec = this.opts.spec;
    switch (spec.kind) {
      case 'timing':
        if (c === 'action' && down) {
          const error_ms = timingError(this.elapsed, effectivePeriod(spec));
          this.showTimingFeedback(error_ms);
          this.done({ kind: 'timing', error_ms });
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
      case 'dribble':
        if (down && c === 'up') this.dribble(-1);
        else if (down && c === 'down') this.dribble(1);
        else if (down && c === 'action') {
          const side = this.pointerSide(DRIBBLER.y);
          if (side !== 0) this.dribble(side);
        }
        break;
      case 'pass':
        if (c === 'action' && down && this.powerStart === null) this.powerStart = this.elapsed;
        if (c === 'action' && !down) this.releasePass();
        break;
      case 'control':
        if (c === 'action' && down && this.touchAt === null) this.touchAt = this.elapsed;
        if (c === 'action' && !down) this.releaseControl();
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
    if (this.suspended) return;
    this.clock += delta;
    if (!this.finished) this.elapsed += delta;
    const spec = this.opts.spec;
    const timed = !spec.untimed;
    // A gesture QTE without its cue cannot be played: let the engine decide.
    if (!this.finished && isGestureKind(spec.kind) && !cueOf(spec, spec.kind)) {
      this.done({ kind: 'auto' }, 0);
    }
    // Timeouts: `deadlineMs` is the only source for the classic and shot
    // kinds. The action resolves anyway; it is never a soft-lock.
    if (!this.finished && hasExpired(spec, this.elapsed)) this.resolveOnDeadline();
    if (!this.finished && timed) {
      if (spec.kind === 'dribble' && this.now() > spec.duration_ms) {
        // No move: the defender arrives and takes the ball.
        this.dribble(0);
      } else if (spec.kind === 'pass' && this.now() > spec.duration_ms) {
        if (this.powerStart === null) this.powerStart = this.elapsed;
        this.releasePass();
      } else if (spec.kind === 'control' && this.now() > spec.duration_ms) {
        if (this.touchAt === null) this.touchAt = this.elapsed;
        this.releaseControl();
      }
    }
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
    if (spec.kind === 'pass' && !this.passRelease && !this.finished) {
      const v = (delta / 1000) * 0.45;
      if (this.held.left) this.passAim = clamp01(this.passAim - v);
      if (this.held.right) this.passAim = clamp01(this.passAim + v);
    }
    if (spec.kind === 'direction' && !this.finished) {
      const v = (delta / 1000) * 0.7;
      if (this.held.left) this.reticle.x = clamp01(this.reticle.x - v);
      if (this.held.right) this.reticle.x = clamp01(this.reticle.x + v);
      if (this.held.up) this.reticle.y = clamp01(this.reticle.y - v);
      if (this.held.down) this.reticle.y = clamp01(this.reticle.y + v);
    }
    this.draw();
    this.publishState();
  }

  /** Is the moment the player must read here? (defender committed / ball arrived) */
  private cueReady(): boolean {
    const spec = this.opts.spec;
    const dribble = cueOf(spec, 'dribble');
    if (dribble) return this.displayNow() >= dribble.commit_ms;
    const control = cueOf(spec, 'control');
    if (control) return this.displayNow() >= control.arrival_ms;
    return true;
  }

  /** Mirrors the staged state into data attributes (read by E2E tests). */
  private publishState(): void {
    const el = this.opts.stateTarget;
    if (!el) return;
    const set = (k: string, v: string) => {
      if (el.dataset[k] !== v) el.dataset[k] = v;
    };
    set('phase', this.finished ? 'done' : 'playing');
    // Is a press in progress? Read by the E2E tests to see that a finger is really down.
    set('held', String(!!this.held.action));
    set('cueReady', String(this.cueReady()));
    set('ballX', String(Math.round(this.lastBall.x)));
    set('ballY', String(Math.round(this.lastBall.y)));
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
      case 'dribble':
        this.drawDribble();
        break;
      case 'pass':
        this.drawPass();
        break;
      case 'control':
        this.drawControl();
        break;
    }
  }

  /** The protagonist or a mate: filled disc with a chalk outline (readable on any club colour). */
  private player(x: number, y: number, color: number, ring = false): void {
    this.g.fillStyle(color, 1).fillCircle(x, y, 15);
    if (ring) this.g.lineStyle(3, CHALK, 0.9).strokeCircle(x, y, 19);
    else this.g.lineStyle(2, CHALK, 1).strokeCircle(x, y, 15);
  }

  /** Filled rectangle in the club colour, outlined in chalk (WCAG 1.4.11). */
  private accentRect(x: number, y: number, w: number, h: number): void {
    if (w <= 0 || h <= 0) return;
    this.g.fillStyle(this.accent, 1).fillRect(x, y, w, h);
    this.g.lineStyle(2, CHALK, 1).strokeRect(x, y, w, h);
  }

  /** A line in the club colour over a chalk underlay. */
  private accentLine(x0: number, y0: number, x1: number, y1: number, width = 3): this {
    this.g.lineStyle(width + 4, CHALK, 0.85).lineBetween(x0, y0, x1, y1);
    this.g.lineStyle(width, this.accent, 1).lineBetween(x0, y0, x1, y1);
    return this;
  }

  private ball(x: number, y: number, shadowY?: number): void {
    this.lastBall = { x, y };
    if (shadowY !== undefined) this.g.fillStyle(0x000000, 0.25).fillEllipse(x, shadowY, 16, 6);
    this.g.fillStyle(CHALK, 1).fillCircle(x, y, 7);
  }

  /** Diagonal hatching: a danger zone marked by a pattern, not by colour alone. */
  private hatch(x: number, y: number, w: number, h: number): void {
    this.g.lineStyle(1, CHALK, 0.55);
    for (let o = -h; o < w; o += 10) {
      const x0 = Math.max(0, o);
      const y0 = o < 0 ? -o : 0;
      const len = Math.min(w - x0, h - y0);
      if (len > 0) this.g.lineBetween(x + x0, y + y0, x + x0 + len, y + y0 + len);
    }
  }

  /** A cross marking where the defender goes (danger). */
  private cross(x: number, y: number, r = 9): void {
    this.g
      .lineStyle(4, CHALK, 1)
      .lineBetween(x - r, y - r, x + r, y + r)
      .lineBetween(x - r, y + r, x + r, y - r);
  }

  /** Filled triangle: the weaker foot's side at the dribble (it points to that side). */
  private weakMarker(x: number, y: number): void {
    this.g.fillStyle(CHALK, 1).fillTriangle(x, y - 9, x - 9, y + 7, x + 9, y + 7);
  }

  /** Filled square: the weaker foot at the pass and the control. Not a direction. */
  private weakFootMark(x: number, y: number): void {
    this.g.fillStyle(CHALK, 1).fillRect(x - 7, y - 7, 14, 14);
  }

  private drawDribble(): void {
    const g = this.g;
    const cue = cueOf(this.opts.spec, 'dribble');
    if (!cue) return;
    const t = this.now();
    // The defender closes in, then commits to his side (display clock).
    const dt = this.displayNow();
    const approach = clamp01(dt / (cue.commit_ms + 400));
    const lean = defenderLean(dt, cue.commit_ms);
    const dx = 470 - approach * 160;
    const dy = DRIBBLER.y + cue.defender_side * 55 * lean;
    // Danger lane: hatched once the defender commits.
    if (lean > 0) {
      const ly = DRIBBLER.y + (cue.defender_side < 0 ? -110 : 10);
      g.fillStyle(BAD, 0.18 * lean).fillRect(dx - 60, ly, 140, 100);
      if (lean > 0.5) this.hatch(dx - 60, ly, 140, 100);
      g.lineStyle(3, BAD, lean).lineBetween(dx, DRIBBLER.y, dx, dy);
      if (lean >= 1) this.cross(dx, dy + cue.defender_side * 34);
    }
    let px = DRIBBLER.x;
    let py = DRIBBLER.y;
    if (this.dribbleSide !== null) {
      // The escape plays on the display clock, so it animates after the gesture.
      const k = clamp01(engineMs(this.clock - this.dribbleAt, this.opts.spec) / ESCAPE_MS);
      px += k * 170;
      py += this.dribbleSide * 70 * k;
      // Geometry only: the engine, not the scene, rules on the outcome.
      g.lineStyle(3, CHALK, 0.9).lineBetween(DRIBBLER.x, DRIBBLER.y, px, py);
    }
    this.player(dx, dy, OPPONENT, true);
    this.player(px, py, this.accent);
    this.ball(px + 20, py + 10, py + 18);
    // Escape hints: up / down. A filled triangle marks the weaker foot's side.
    for (const side of [-1, 1] as const) {
      const ty = DRIBBLER.y + side * 70;
      const iy = DRIBBLER.y + side * 55;
      if (cue.weak_side === side) {
        g.fillStyle(CHALK, 0.85).fillTriangle(DRIBBLER.x, ty, DRIBBLER.x - 10, iy, DRIBBLER.x + 10, iy);
      } else {
        g.lineStyle(2, CHALK, 0.5).strokeTriangle(DRIBBLER.x, ty, DRIBBLER.x - 10, iy, DRIBBLER.x + 10, iy);
      }
    }
    if (!this.opts.spec.untimed) this.timeBar(t / this.opts.spec.duration_ms);
  }

  private drawPass(): void {
    const g = this.g;
    const spec = this.opts.spec;
    const cue = cueOf(spec, 'pass');
    if (!cue) return;
    const t = this.now();
    // The teammate keeps running while the ball flies (display clock).
    const dt = this.displayNow();
    const lx = (v: number) => RUN.x0 + v * (RUN.x1 - RUN.x0);
    // Run line, interceptor and his reach (hatched).
    g.lineStyle(2, CHALK, 0.4).lineBetween(RUN.x0, RUN.y, RUN.x1, RUN.y);
    const ix = lx(cue.interceptor);
    const reach = cue.interceptor_reach * (RUN.x1 - RUN.x0);
    g.fillStyle(BAD, 0.2).fillRect(ix - reach, RUN.y - 22, reach * 2, 44);
    this.hatch(ix - reach, RUN.y - 22, reach * 2, 44);
    this.player(ix, RUN.y + 36, OPPONENT, true);
    // Teammate on the run.
    this.player(lx(matePosition(cue.mate_from, cue.mate_speed, dt)), RUN.y, MATE);
    this.player(PASSER.x, PASSER.y, this.accent);
    if (cue.weak_foot) this.weakFootMark(PASSER.x - 28, PASSER.y + 4);
    const aim = this.passRelease?.aim ?? this.passAim;
    g.lineStyle(7, CHALK, 0.85).strokeCircle(lx(aim), RUN.y, 13);
    g.lineStyle(3, this.accent, 1).strokeCircle(lx(aim), RUN.y, 13);
    this.accentLine(PASSER.x, PASSER.y, lx(aim), RUN.y, 1);
    // Ball: at the passer's feet, then in flight towards the aimed point.
    if (this.passRelease) {
      const flight = passFlightMs(cue, this.passRelease.power);
      const k = clamp01(engineMs(this.clock - this.passRelease.at, spec) / flight);
      this.ball(PASSER.x + (lx(aim) - PASSER.x) * k, PASSER.y + (RUN.y - PASSER.y) * k);
    } else {
      this.ball(PASSER.x + 20, PASSER.y + 8);
    }
    // Pace gauge with the ideal dosage band (the engine's effective tolerance)
    // and the pace above which the ball goes through the interceptor.
    const x = 580;
    const y0 = 270;
    const h = 120;
    const zone = dosageZone(spec.target_power, cue.tolerance);
    g.lineStyle(2, CHALK, 0.9).strokeRect(x, y0 - h, 24, h);
    g.fillStyle(GOOD, 0.35).fillRect(x, y0 - zone.hi * h, 24, (zone.hi - zone.lo) * h);
    g.lineStyle(3, CHALK, 1)
      .lineBetween(x - 6, y0 - zone.hi * h, x + 30, y0 - zone.hi * h)
      .lineBetween(x - 6, y0 - zone.lo * h, x + 30, y0 - zone.lo * h);
    const ty = y0 - cue.through_power * h;
    g.lineStyle(2, CHALK, 0.9);
    for (let i = 0; i < 24; i += 8) g.lineBetween(x - 14 + i, ty, x - 8 + i, ty);
    const p =
      this.passRelease?.power ??
      (this.powerStart === null
        ? 0
        : passPower(engineMs(this.elapsed - this.powerStart, spec), cue.charge_ms));
    this.accentRect(x + 4, y0 - p * h, 16, p * h);
    if (!spec.untimed) this.timeBar(t / spec.duration_ms);
  }

  private drawControl(): void {
    const g = this.g;
    const spec = this.opts.spec;
    const cue = cueOf(spec, 'control');
    if (!cue) return;
    const t = this.now();
    const dt = this.displayNow();
    // Presser coming from his side.
    if (cue.pressure_side !== 0) {
      const k = clamp01(dt / (cue.arrival_ms + 600));
      this.player(RECEIVER.x + 90 - k * 40, RECEIVER.y + cue.pressure_side * (110 - k * 50), OPPONENT, true);
    }
    // Incoming ball: trajectory read from height and pace.
    const k =
      this.touchAt === null
        ? ballProgress(t, cue.arrival_ms)
        : ballProgress(engineMs(this.touchAt, spec), cue.arrival_ms);
    const x0 = 40;
    const bx = x0 + (RECEIVER.x - 20 - x0) * k;
    const by = RECEIVER.y + 10 - ballArc(k, cue.ball_height) * 120;
    for (let i = 0; i <= 20; i++) {
      const q = i / 20;
      g.fillStyle(CHALK, 0.4).fillCircle(
        x0 + (RECEIVER.x - 20 - x0) * q,
        RECEIVER.y + 10 - ballArc(q, cue.ball_height) * 120,
        1.5,
      );
    }
    // Speed streaks: the harder the ball, the longer.
    g.lineStyle(2, CHALK, 0.5).lineBetween(bx - 10 - cue.ball_pace * 40, by, bx - 10, by);
    this.player(RECEIVER.x, RECEIVER.y, this.accent);
    if (cue.weak_foot) this.weakFootMark(RECEIVER.x - 28, RECEIVER.y + 4);
    this.ball(bx, by, RECEIVER.y + 18);
    // Cushion gauge while the touch is held.
    const held =
      this.touchAt === null ? 0 : cushionAt(engineMs(this.elapsed - this.touchAt, spec), cue.cushion_full_ms);
    g.lineStyle(2, CHALK, 0.9).strokeRect(560, 150, 24, 120);
    this.accentRect(564, 270 - held * 120, 16, held * 120);
    // Chosen orientation: an arrow (geometry only; the engine rules on it).
    const turn = this.turnChoice();
    if (turn !== 0) {
      const ex = RECEIVER.x + 50;
      const ey = RECEIVER.y + turn * 50;
      g.lineStyle(4, CHALK, 0.95).lineBetween(RECEIVER.x, RECEIVER.y, ex, ey);
      g.fillStyle(CHALK, 0.95).fillTriangle(
        ex + 8,
        ey + turn * 8,
        ex - 10,
        ey - turn * 2,
        ex + 4,
        ey - turn * 8 + 2,
      );
    }
    if (!spec.untimed) this.timeBar(t / spec.duration_ms);
  }

  /** Orientation currently chosen: held keys first, then a mouse used in this QTE. */
  private turnChoice(): GestureSide {
    const keys = sideFromKeys(this.held.up, this.held.down);
    return keys !== 0 ? keys : this.pointerSide(RECEIVER.y);
  }

  /** Goal frame and net grid of the shot and contact scenes (FOO-6). */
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
    this.deadlineBar();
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
    this.deadlineBar();
  }

  /** Timing QTE (FOO-30): shared palette, framed zone, chalk cursor. */
  private drawTiming(): void {
    this.drawShapes(timingLayout(this.opts.spec, this.elapsed, this.palette, this.pressedAt));
  }

  /** Freezes the cursor and writes "Early" / "Late" / "Perfect" above it. Display only. */
  private showTimingFeedback(errorMs: number): void {
    if (this.pressedAt !== null) return;
    this.pressedAt = this.elapsed;
    const fb = timingFeedback(errorMs, this.opts.spec);
    this.opts.onFeedback?.(fb);
    const label = this.opts.feedbackLabels?.[fb];
    if (!label) return;
    const x =
      TIMING_BAR.x0 +
      pingPong(this.pressedAt, effectivePeriod(this.opts.spec)) * (TIMING_BAR.x1 - TIMING_BAR.x0);
    this.add
      .text(x, TIMING_BAR.y - TIMING_BAR.half - 22, label, {
        fontFamily: '"Barlow Condensed", "Arial Narrow", sans-serif',
        fontSize: '24px',
        fontStyle: 'bold',
        color: this.palette.feedback,
        stroke: this.palette.feedbackOutline,
        strokeThickness: 4,
      })
      .setOrigin(0.5, 1)
      .setDepth(1);
  }

  private drawShapes(shapes: Shape[]): void {
    const g = this.g;
    for (const s of shapes) {
      switch (s.kind) {
        case 'rect':
          g.fillStyle(toPhaser(s.fill), 1).fillRect(s.x, s.y, s.w, s.h);
          break;
        case 'frame':
          g.lineStyle(s.width, toPhaser(s.stroke), 1).strokeRect(s.x, s.y, s.w, s.h);
          break;
        case 'line':
          g.lineStyle(s.width, toPhaser(s.stroke), 1).lineBetween(s.x1, s.y1, s.x2, s.y2);
          break;
        case 'circle':
          g.fillStyle(toPhaser(s.fill), 1).fillCircle(s.x, s.y, s.r);
          break;
        case 'ring':
          g.lineStyle(s.width, toPhaser(s.stroke), 1).strokeCircle(s.x, s.y, s.r);
          break;
      }
    }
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
    g.lineStyle(7, CHALK, 0.85).strokeCircle(x, y, 16);
    g.lineStyle(3, this.accent, 1).strokeCircle(x, y, 16);
    this.accentLine(x - 24, y, x - 8, y).accentLine(x + 8, y, x + 24, y);
    this.accentLine(x, y - 24, x, y - 8).accentLine(x, y + 8, x, y + 24);
    this.deadlineBar();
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
    this.deadlineBar();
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
    this.accentRect(x + 6, y0 - p * h, 28, p * h);
  }

  /** Time bar of the kinds whose deadline comes from `deadlineMs`. */
  private deadlineBar(): void {
    const deadline = deadlineMs(this.opts.spec);
    if (deadline === null) return;
    this.timeBar(this.elapsed / deadline);
  }

  private timeBar(ratio: number): void {
    const r = clamp01(1 - ratio);
    this.g.fillStyle(CHALK, 0.2).fillRect(80, 280, 480, 6);
    if (r > 0) this.accentRect(80, 280, 480 * r, 6);
  }
}

/** Mounts a QTE into `parent`; returns a disposer. */
export function mountQte(parent: HTMLElement, opts: QteMountOptions): () => void {
  // No scrolling, zoom or long-press menu from the QTE surface.
  const unguard = guardTouchSurface(parent);
  const game = new Phaser.Game({
    type: Phaser.AUTO,
    parent,
    width: W,
    height: H,
    backgroundColor: '#1d3a2f',
    scale: { mode: Phaser.Scale.FIT, autoCenter: Phaser.Scale.CENTER_BOTH },
    input: { gamepad: true, activePointers: 2 },
    audio: { noAudio: true },
    banner: false,
    // Defensive and goalkeeper gestures have their own staging (FOO-8).
    scene: opts.spec.defence
      ? new DefenceScene(opts)
      : new QteScene({ ...opts, stateTarget: opts.stateTarget ?? parent }),
  });
  return () => {
    unguard();
    game.destroy(true);
  };
}
