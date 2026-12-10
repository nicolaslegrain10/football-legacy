import { describe, expect, it } from 'vitest';
import type { QteSpec } from '@fl/game-contracts';
import {
  aerialBallHeight,
  ballExposure,
  keeperXOfPx,
  passEndpoints,
  rushGeometry,
  RUSH,
  INTERCEPT_TRACK,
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
  aerialInput,
} from './defence';

const base: QteSpec = {
  kind: 'save',
  difficulty: 0.5,
  window_ms: 80,
  duration_ms: 2000,
  sequence: [],
  target_power: 0.6,
  drift: 0.2,
  untimed: false,
  charge_ms: 0,
  defence: { kind: 'save', release_ms: 800, flight_ms: 850, aim_x: 0.1, aim_y: 0.8, penalty: false },
  cue: null,
};

describe('defensive gesture staging', () => {
  it('reads the cue of the right kind only', () => {
    expect(defenceCue(base, 'save')?.aim_x).toBe(0.1);
    expect(defenceCue(base, 'tackle')).toBeNull();
    expect(defenceCue({ ...base, defence: null }, 'save')).toBeNull();
  });

  it('measures in engine time, untimed mode only slows the staging', () => {
    expect(toEngineMs(1000, base)).toBe(1000);
    const slow = { ...base, untimed: true };
    expect(toEngineMs(2500, slow)).toBe(1000);
    expect(defenceDeadline(slow)).toBe(5000);
  });

  it('maps keys to sides and moves along a track', () => {
    expect(sideOf(true, false)).toBe(-1);
    expect(sideOf(false, true)).toBe(1);
    expect(sideOf(true, true)).toBe(0);
    expect(stepAlong(0.5, 1, 500, 0.6)).toBeCloseTo(0.8);
    expect(stepAlong(0.9, 1, 1000, 0.6)).toBe(1);
  });
});

describe('defensive raw measurements', () => {
  it('tackle: signed error to the ball exposure', () => {
    expect(ballExposure(1000, 1000)).toBe(1);
    expect(ballExposure(600, 1000)).toBeLessThan(0.1);
    expect(tackleInput(940.4, 1000, -1)).toEqual({ kind: 'tackle', error_ms: -60, side: -1 });
  });

  it('interception: ball reaches the track at cross time, no move reported as cross time', () => {
    expect(passProgress(500, 700, 1300)).toBe(0);
    expect(passProgress(1300, 700, 1300)).toBe(0.5);
    expect(interceptInput(0.72, 812.6, 1300)).toEqual({ kind: 'intercept', position: 0.72, moved_ms: 813 });
    expect(interceptInput(0.5, null, 1300)).toEqual({ kind: 'intercept', position: 0.5, moved_ms: 1300 });
  });

  it('aerial: jump time relative to the peak', () => {
    expect(aerialInput(1.3, 1000, 1100)).toEqual({ kind: 'aerial', position: 1, error_ms: -100 });
  });

  it('save: the ball flies from the shooter to the aimed point', () => {
    const cue = defenceCue(base, 'save')!;
    const start = shotPosition(800, cue);
    const end = shotPosition(800 + 850, cue);
    expect(start.progress).toBe(0);
    expect(end.progress).toBe(1);
    expect(end.x).toBeCloseTo(0.1);
    expect(end.y).toBeCloseTo(0.8);
    expect(saveInput({ x: 0.2, y: 0.7 }, 700, 800)).toEqual({
      kind: 'save',
      dive_x: 0.2,
      dive_y: 0.7,
      dive_ms: -100,
    });
  });

  it('rush-out: sends the raw keeper position, never an offset to a rule', () => {
    expect(rushOutInput(0.2, 1200, 1100)).toEqual({ kind: 'rush_out', keeper_x: 0.2, error_ms: 100 });
    expect(rushOutInput(3, 1100, 1100)).toEqual({ kind: 'rush_out', keeper_x: 1, error_ms: 0 });
  });

  it('rush-out: the drawn ball-goal line crosses the keeper column where the engine expects him', () => {
    // Engine geometry (Rust `closed_angle_x`): attacker_x * depth.
    const cue = {
      kind: 'rush_out',
      attacker_x: 0.8,
      touch_ms: 1100,
      depth: 0.4,
      speed: 1,
      assist: true,
    } as const;
    for (const ballX of [300, 400, 560]) {
      const g = rushGeometry(cue, ballX);
      expect(keeperXOfPx(g.lineY)).toBeCloseTo(0.8 * 0.4, 6);
      // The column is exactly `depth` of the way from the goal to the ball.
      expect((g.columnX - RUSH.goalX) / (ballX - RUSH.goalX)).toBeCloseTo(0.4, 6);
    }
    // The old front-end rule (0.5 * attacker_x) did not match the drawing.
    expect(keeperXOfPx(rushGeometry(cue, 300).lineY)).not.toBeCloseTo(0.5 * 0.8, 2);
  });

  it('aerial: the ball is at heading height exactly at the peak, then drops below', () => {
    expect(aerialBallHeight(0, 1100)).toBe(1);
    expect(aerialBallHeight(1100, 1100)).toBe(0);
    expect(aerialBallHeight(2200, 1100)).toBeLessThan(0);
    let last = Number.POSITIVE_INFINITY;
    for (let t = 0; t <= 1100; t += 50) {
      const h = aerialBallHeight(t, 1100);
      expect(h).toBeLessThan(last);
      last = h;
    }
    // Seen on screen (y = head - h * 140): head height at `peak`, not at 0 or 2 * peak.
    expect(aerialBallHeight(550, 1100)).toBeGreaterThan(0.5);
    expect(aerialBallHeight(2200, 1100)).toBeGreaterThanOrEqual(-0.4);
  });

  it('interception: the drawn pass crosses the track exactly at the lane, whatever the lane', () => {
    for (const lane of [0, 0.1, 0.2, 0.5, 0.8, 0.9, 1]) {
      const { passer, receiver } = passEndpoints(lane);
      const mid = (passer.y + receiver.y) / 2;
      expect(mid).toBeCloseTo(INTERCEPT_TRACK.y0 + lane * INTERCEPT_TRACK.h, 6);
      // Mid-line is the track (x 320), and both ends stay on the pitch.
      expect((passer.x + receiver.x) / 2).toBe(INTERCEPT_TRACK.x);
      for (const e of [passer, receiver]) expect(e.y).toBeGreaterThanOrEqual(30);
      for (const e of [passer, receiver]) expect(e.y).toBeLessThanOrEqual(270);
    }
  });

  it('interception: the time bar ends when the ball crosses the track', () => {
    const spec: QteSpec = {
      ...base,
      kind: 'intercept',
      duration_ms: 1900,
      defence: {
        kind: 'intercept',
        pass_ms: 700,
        cross_ms: 1300,
        lane: 0.7,
        start: 0.5,
        speed: 0.6,
        reach: 0.08,
      },
    };
    expect(defenceDeadline(spec)).toBe(1300);
    expect(defenceDeadline({ ...spec, untimed: true })).toBe(3250);
  });

  it('distribution: power rises then falls while held, targets cycle', () => {
    expect(distributionPower(0)).toBe(0);
    expect(distributionPower(1200)).toBe(1);
    expect(distributionPower(1800)).toBeCloseTo(0.5);
    expect(nextTarget(0, -1, 3)).toBe(2);
    expect(nextTarget(2, 1, 3)).toBe(0);
    expect(distributionInput(1.2, 1.4)).toEqual({ kind: 'distribution', target: 1, power: 1 });
  });
});
