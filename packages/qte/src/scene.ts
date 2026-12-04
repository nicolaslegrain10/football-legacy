// Phaser rendering of the four QTE kinds. Measurement logic lives in ./logic.
import Phaser from 'phaser';
import type { QteInput, QteKey, QteSpec } from '@fl/game-contracts';
import {
  clamp01,
  type Control,
  controlFor,
  DEFAULT_KEYMAP,
  directionResult,
  drift,
  effectivePeriod,
  type KeyMap,
  pingPong,
  powerAt,
  powerTolerance,
  SequenceTracker,
  timingError,
} from './logic';
import { GestureTracker, guardTouchSurface } from './touch';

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
  private accent: number;
  private keymap: KeyMap;
  private onKeyDown = (e: KeyboardEvent) => this.handleKey(e, true);
  private onKeyUp = (e: KeyboardEvent) => this.handleKey(e, false);
  private gestures = new GestureTracker();
  /** True while the app is in the background: the QTE clock is frozen. */
  private suspended = false;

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
    // Mouse and touch share one path: tap/hold = action, quick swipe = arrow.
    this.input.on('pointerdown', (p: Phaser.Input.Pointer) => {
      if (!this.gestures.down(p.id, { x: p.x, y: p.y, t: this.elapsed })) return;
      this.pointerTo(p);
      this.control('action', true);
    });
    const release = (p: Phaser.Input.Pointer) => {
      const g = this.gestures.up(p.id, { x: p.x, y: p.y, t: this.elapsed });
      if (!g) return;
      if (g.kind === 'swipe') {
        this.control(g.dir, true);
        this.control(g.dir, false);
      }
      this.control('action', false);
    };
    this.input.on('pointerup', release);
    // A finger lifted outside the canvas must still end the gesture.
    this.input.on('pointerupoutside', release);
    this.input.on('pointermove', (p: Phaser.Input.Pointer) => this.pointerTo(p));
    // App sent to the background (Android home, call, notification shade):
    // the loop sleeps; drop held inputs so nothing resolves on its own.
    if (document.hidden) this.suspended = true; // mounted while in the background
    this.game.events.on(Phaser.Core.Events.HIDDEN, this.suspend, this);
    this.game.events.on(Phaser.Core.Events.VISIBLE, this.resume, this);
    this.game.events.on(Phaser.Core.Events.BLUR, this.interrupt, this);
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
    this.game?.events.off(Phaser.Core.Events.HIDDEN, this.suspend, this);
    this.game?.events.off(Phaser.Core.Events.VISIBLE, this.resume, this);
    this.game?.events.off(Phaser.Core.Events.BLUR, this.interrupt, this);
  }

  /**
   * Background: Phaser only relies on the browser throttling animation
   * frames, which a WebView does not guarantee; freeze the QTE clock here so
   * no timeout can expire while the player is away.
   */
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
  }

  private pointerTo(p: Phaser.Input.Pointer): void {
    if (this.opts.spec.kind !== 'direction') return;
    this.reticle.x = clamp01((p.x - 160) / 320);
    this.reticle.y = clamp01((p.y - 60) / 160);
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
    if (this.finished || this.suspended) return;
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
    }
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
    if (!this.finished) this.elapsed += delta;
    const spec = this.opts.spec;
    const timed = !spec.untimed;
    // Timeouts: the action resolves anyway; it is never a soft-lock.
    if (!this.finished && timed) {
      if (spec.kind === 'timing' && this.elapsed > spec.duration_ms * 2.2) {
        this.done({ kind: 'timing', error_ms: spec.duration_ms });
      } else if (spec.kind === 'direction' && this.elapsed > spec.duration_ms) {
        this.shoot();
      } else if (spec.kind === 'sequence' && this.elapsed > spec.duration_ms * 1.6) {
        this.done(this.tracker.result(this.elapsed));
      } else if (spec.kind === 'power' && this.powerStart === null && this.elapsed > spec.duration_ms * 2.5) {
        this.done({ kind: 'power', power: 0 });
      }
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
    }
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
    if (!this.opts.spec.untimed) this.timeBar(this.elapsed / this.opts.spec.duration_ms);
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
    if (!this.opts.spec.untimed) this.timeBar(this.elapsed / (this.opts.spec.duration_ms * 1.6));
  }

  private drawPower(): void {
    const g = this.g;
    const spec = this.opts.spec;
    const x = 300;
    const y0 = 250;
    const h = 200;
    const tol = powerTolerance(spec);
    g.lineStyle(3, CHALK, 0.9).strokeRect(x, y0 - h, 40, h);
    g.fillStyle(GOOD, 0.35).fillRect(x, y0 - (spec.target_power + tol) * h, 40, tol * 2 * h);
    g.lineStyle(2, GOOD, 1).lineBetween(
      x - 10,
      y0 - spec.target_power * h,
      x + 50,
      y0 - spec.target_power * h,
    );
    const p = this.powerStart === null ? 0 : powerAt(this.elapsed - this.powerStart, effectivePeriod(spec));
    g.fillStyle(this.accent, 1).fillRect(x + 6, y0 - p * h, 28, p * h);
  }

  private timeBar(ratio: number): void {
    const r = clamp01(1 - ratio);
    this.g.fillStyle(CHALK, 0.2).fillRect(80, 280, 480, 6);
    this.g.fillStyle(this.accent, 0.9).fillRect(80, 280, 480 * r, 6);
  }
}

/** Mounts a QTE into `parent`; returns a disposer. */
export function mountQte(parent: HTMLElement, opts: QteMountOptions): () => void {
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
    scene: new QteScene(opts),
  });
  return () => {
    unguard();
    game.destroy(true);
  };
}
