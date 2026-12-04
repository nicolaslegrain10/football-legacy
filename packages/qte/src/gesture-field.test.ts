import { describe, expect, it } from 'vitest';
import type { QteSpec } from '@fl/game-contracts';
import {
  ballArc,
  ballProgress,
  controlInput,
  cueOf,
  cushionAt,
  defenderLean,
  dribbleInput,
  engineMs,
  matePosition,
  passFlightMs,
  passInput,
  sideFromKeys,
  timeScale,
} from './logic';

const base: QteSpec = {
  kind: 'dribble',
  difficulty: 0.4,
  window_ms: 350,
  duration_ms: 2200,
  sequence: [],
  target_power: 0.6,
  drift: 0.2,
  untimed: false,
  cue: { kind: 'dribble', defender_side: 1, commit_ms: 900, weak_side: 0 },
};

describe('gesture staging', () => {
  it('untimed mode slows the scene but measures in engine time', () => {
    const untimed = { ...base, untimed: true };
    expect(timeScale(base)).toBe(1);
    expect(timeScale(untimed)).toBe(2.5);
    expect(engineMs(2500, untimed)).toBe(1000);
    expect(engineMs(1000, base)).toBe(1000);
  });
  it('reads the cue of the right kind only', () => {
    expect(cueOf(base, 'dribble')?.commit_ms).toBe(900);
    expect(cueOf(base, 'pass')).toBeNull();
    expect(cueOf({ ...base, cue: null }, 'dribble')).toBeNull();
  });
});

describe('dribble', () => {
  it('the defender only leans once committed', () => {
    expect(defenderLean(800, 900)).toBe(0);
    expect(defenderLean(1025, 900)).toBeCloseTo(0.5);
    expect(defenderLean(2000, 900)).toBe(1);
  });
  it('sends the escape side and a signed reaction time', () => {
    expect(dribbleInput(-1, 1100, 900)).toEqual({ kind: 'dribble', side: -1, reaction_ms: 200 });
    expect(dribbleInput(1, 600, 900)).toEqual({ kind: 'dribble', side: 1, reaction_ms: -300 });
  });
});

describe('pass', () => {
  it('the teammate runs and stops at the end of his run', () => {
    expect(matePosition(0.1, 0.2, 0)).toBeCloseTo(0.1);
    expect(matePosition(0.1, 0.2, 2000)).toBeCloseTo(0.5);
    expect(matePosition(0.1, 0.2, 60_000)).toBe(1);
  });
  it('a harder pass flies faster', () => {
    expect(passFlightMs(1)).toBeLessThan(passFlightMs(0.3));
  });
  it('clamps the raw measure', () => {
    expect(passInput(1.4, -0.2, 1234.6)).toEqual({ kind: 'pass', aim: 1, power: 0, release_ms: 1235 });
  });
});

describe('control', () => {
  it('the ball arrives along an arc', () => {
    expect(ballProgress(600, 1200)).toBeCloseTo(0.5);
    expect(ballProgress(5000, 1200)).toBe(1);
    expect(ballArc(0.5, 0.8)).toBeCloseTo(0.8);
    expect(ballArc(1, 0.8)).toBeCloseTo(0);
  });
  it('cushion grows with the hold and the touch error is signed', () => {
    expect(cushionAt(0)).toBe(0);
    expect(cushionAt(350)).toBeCloseTo(0.5);
    expect(cushionAt(5000)).toBe(1);
    expect(controlInput(1100, 1200, 0.4, 1)).toEqual({
      kind: 'control',
      error_ms: -100,
      cushion: 0.4,
      turn: 1,
    });
  });
  it('orientation comes from the held direction', () => {
    expect(sideFromKeys(true, false)).toBe(-1);
    expect(sideFromKeys(false, true)).toBe(1);
    expect(sideFromKeys(true, true)).toBe(0);
    expect(sideFromKeys(undefined, undefined)).toBe(0);
  });
});
