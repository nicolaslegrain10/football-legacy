// Phaser staging of the end of a defensive or goalkeeper action (FOO-8). The
// frames come from ./defence-outcome, which follows the engine's outcome.
import Phaser from 'phaser';
import type { DefenceFinish, OutcomeKind } from '@fl/game-contracts';
import { AERIAL_TRACK, GOAL } from './defence-gesture';
import { INTERCEPT_TRACK, RUSH } from './defence';
import { replayFrame } from './defence-outcome';
import { BAD, CHALK, GOOD, H, hex, NON_TEXT_MARKS, OPPONENT, PITCH, PITCH_DARK, W } from './palette';

export interface OutcomeMountOptions {
  finish: DefenceFinish;
  outcome: OutcomeKind;
  accent?: string;
  reducedMotion?: boolean;
}

/** Duration (ms) of the staging. */
export const REPLAY_MS = 1600;

class OutcomeScene extends Phaser.Scene {
  private g!: Phaser.GameObjects.Graphics;
  private elapsed = 0;
  private readonly accent: number;

  constructor(private readonly opts: OutcomeMountOptions) {
    super('qte-outcome');
    this.accent = hex(opts.accent, 0xffd27a);
  }

  create(): void {
    this.g = this.add.graphics();
  }

  override update(_time: number, delta: number): void {
    this.elapsed += delta;
    const p = this.opts.reducedMotion ? 1 : Math.min(1, this.elapsed / REPLAY_MS);
    this.draw(p);
  }

  private mark(x: number, y: number, color: number, r = 12): void {
    this.g.fillStyle(color, 1).fillCircle(x, y, r);
    this.g.lineStyle(2, CHALK, 1).strokeCircle(x, y, r);
  }

  private draw(p: number): void {
    const { finish, outcome } = this.opts;
    const g = this.g;
    const f = replayFrame(p, finish, outcome);
    g.clear();
    g.fillStyle(PITCH, 1).fillRect(0, 0, W, H);
    for (let i = 0; i < 8; i += 2) g.fillStyle(PITCH_DARK, 1).fillRect(i * 80, 0, 80, H);
    const guide = NON_TEXT_MARKS.guide;
    switch (finish.cue.kind) {
      case 'save':
        g.lineStyle(5, CHALK, 1).strokeRect(GOAL.x, GOAL.y, GOAL.w, GOAL.h);
        g.lineStyle(3, guide.color, guide.alpha).lineBetween(40, GOAL.y + GOAL.h, 600, GOAL.y + GOAL.h);
        break;
      case 'rush_out':
        g.lineStyle(5, CHALK, 1).lineBetween(
          RUSH.goalX,
          RUSH.centreY - RUSH.halfWidthPx,
          RUSH.goalX,
          RUSH.centreY + RUSH.halfWidthPx,
        );
        break;
      case 'intercept':
        g.lineStyle(2, guide.color, guide.alpha).lineBetween(
          INTERCEPT_TRACK.x,
          INTERCEPT_TRACK.y0,
          INTERCEPT_TRACK.x,
          INTERCEPT_TRACK.y0 + INTERCEPT_TRACK.h,
        );
        break;
      case 'aerial':
        g.lineStyle(3, CHALK, 1).lineBetween(
          AERIAL_TRACK.x0 - 40,
          240,
          AERIAL_TRACK.x0 + AERIAL_TRACK.w + 40,
          240,
        );
        break;
      default:
        break;
    }
    if (f.other) this.mark(f.other.x, f.other.y, OPPONENT, 11);
    this.mark(f.me.x, f.me.y, this.accent, 13);
    g.fillStyle(CHALK, 1).fillCircle(f.ball.x, f.ball.y, 7);
    // The ending is also drawn, not only coloured: ring for success, cross otherwise.
    if (p >= 1) {
      const good = f.ending === 'success';
      const color = good ? GOOD : BAD;
      if (good) g.lineStyle(4, color, 1).strokeCircle(f.ball.x, f.ball.y, 18);
      else
        g.lineStyle(4, color, 1)
          .lineBetween(f.ball.x - 12, f.ball.y - 12, f.ball.x + 12, f.ball.y + 12)
          .lineBetween(f.ball.x - 12, f.ball.y + 12, f.ball.x + 12, f.ball.y - 12);
    }
    if (f.whistle) {
      g.fillStyle(BAD, 1).fillRect(f.me.x - 6, f.me.y - 40, 12, 12);
      g.lineStyle(2, CHALK, 1).strokeRect(f.me.x - 6, f.me.y - 40, 12, 12);
    }
  }
}

/** Mounts the staging of an action's end into `parent`; returns a disposer. */
export function mountOutcome(parent: HTMLElement, opts: OutcomeMountOptions): () => void {
  const game = new Phaser.Game({
    type: Phaser.AUTO,
    parent,
    width: W,
    height: H,
    backgroundColor: '#1d3a2f',
    scale: { mode: Phaser.Scale.FIT, autoCenter: Phaser.Scale.CENTER_BOTH },
    audio: { noAudio: true },
    banner: false,
    scene: new OutcomeScene(opts),
  });
  return () => game.destroy(true);
}
