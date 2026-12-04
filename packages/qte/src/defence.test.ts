import { describe, expect, it } from 'vitest';
import type { QteSpec } from '@fl/game-contracts';
import {
  ballExposure,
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
  defence: { kind: 'save', release_ms: 800, flight_ms: 850, aim_x: 0.1, aim_y: 0.8, penalty: false },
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

  it('rush-out: offset from the line that closes the angle', () => {
    expect(rushOutInput(0.2, 0.4, 1200, 1100)).toEqual({ kind: 'rush_out', offset: 0, error_ms: 100 });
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
