import { describe, expect, it } from 'vitest';
import type { QteSpec } from '@fl/game-contracts';
import kinematics from './fixtures/engine-kinematics.json';
import {
  ballArc,
  ballProgress,
  controlInput,
  cueOf,
  cushionAt,
  dosageZone,
  effectivePeriod,
  isCue,
  isGestureKind,
  passPower,
  pointerOrientation,
  defenderLean,
  dribbleInput,
  engineMs,
  matePosition,
  passFlightMs,
  passInput,
  sideFromKeys,
  timeScale,
} from './logic';

interface EngineKinematics {
  mate_from: number;
  mate_speed: number;
  flight_fast_ms: number;
  flight_slow_ms: number;
  mate: { t_ms: number; at: number }[];
  flights: { power: number; flight_ms: number }[];
}
const engineKinematics = kinematics as EngineKinematics[];

const base: QteSpec = {
  kind: 'dribble',
  difficulty: 0.4,
  window_ms: 350,
  duration_ms: 2200,
  sequence: [],
  target_power: 0.6,
  drift: 0.2,
  untimed: false,
  charge_ms: 0,
  cue: { kind: 'dribble', defender_side: 1, commit_ms: 900, weak_side: 0 },
  defence: null,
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
  it('the flight follows the cue: slow at zero pace, fast at full pace', () => {
    const cue = { flight_fast_ms: 400, flight_slow_ms: 1100 };
    expect(passFlightMs(cue, 0)).toBe(1100);
    expect(passFlightMs(cue, 1)).toBe(400);
    expect(passFlightMs(cue, 0.5)).toBe(750);
    expect(passFlightMs(cue, 1)).toBeLessThan(passFlightMs(cue, 0.3));
    expect(passFlightMs({ flight_fast_ms: 800, flight_slow_ms: 2000 }, 1)).toBe(800);
  });
  it('draws the teammate and the flight with the engine laws (fixture produced by the Rust engine)', () => {
    // `engine-kinematics.json` is written and checked by `ui_kinematics_fixture_matches_the_engine`
    // (crates/simulation/tests/field_qte.rs) from the real engine functions on real cues.
    expect(engineKinematics.length).toBeGreaterThan(3);
    for (const c of engineKinematics) {
      for (const m of c.mate) {
        expect(matePosition(c.mate_from, c.mate_speed, m.t_ms), `t=${m.t_ms}`).toBeCloseTo(m.at, 2);
      }
      expect(c.mate.at(-1)!.at).toBe(1); // he stops at the end of his run
      for (const f of c.flights) {
        expect(passFlightMs(c, f.power), `power=${f.power}`).toBeCloseTo(f.flight_ms, 3);
      }
    }
  });
  it('the pace gauge is paced by the cue, not by a constant', () => {
    expect(passPower(0, 1400)).toBe(0);
    expect(passPower(700, 1400)).toBeCloseTo(0.5);
    expect(passPower(1400, 1400)).toBeCloseTo(1);
    expect(passPower(700, 700)).toBeCloseTo(1); // a shorter charge peaks earlier
    expect(passPower(350, 1400)).toBeCloseTo(0.25);
  });
  it('the green zone is target +- the engine tolerance, clamped', () => {
    expect(dosageZone(0.6, 0.16)).toEqual({ lo: expect.closeTo(0.44, 6), hi: expect.closeTo(0.76, 6) });
    expect(dosageZone(0.9, 0.2).hi).toBe(1);
    expect(dosageZone(0.1, 0.2).lo).toBe(0);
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
    expect(cushionAt(0, 700)).toBe(0);
    expect(cushionAt(350, 700)).toBeCloseTo(0.5);
    expect(cushionAt(350, 1400)).toBeCloseTo(0.25);
    expect(cushionAt(5000, 700)).toBe(1);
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

describe('pointer orientation (review #7)', () => {
  it('ignores a pointer that was only hovering', () => {
    expect(pointerOrientation(10, 170, false)).toBe(0);
    expect(pointerOrientation(null, 170, true)).toBe(0);
  });
  it('picks a side outside the neutral band, shields inside it', () => {
    expect(pointerOrientation(100, 170, true)).toBe(-1);
    expect(pointerOrientation(250, 170, true)).toBe(1);
    expect(pointerOrientation(190, 170, true)).toBe(0);
    expect(pointerOrientation(170 + 28, 170, true)).toBe(0);
    expect(pointerOrientation(170 + 29, 170, true)).toBe(1);
  });
});

describe('cue / kind consistency (review #13)', () => {
  it('the type guard accepts only the matching cue', () => {
    expect(isCue(base.cue, 'dribble')).toBe(true);
    expect(isCue(base.cue, 'pass')).toBe(false);
    expect(isCue(null, 'control')).toBe(false);
    expect(isCue(undefined, 'control')).toBe(false);
  });
  it('knows the gesture kinds', () => {
    expect(isGestureKind('dribble')).toBe(true);
    expect(isGestureKind('control')).toBe(true);
    expect(isGestureKind('timing')).toBe(false);
  });
});

describe('untimed factor lives in one place (review #14)', () => {
  it('effectivePeriod follows timeScale', () => {
    expect(effectivePeriod(base)).toBe(base.duration_ms * timeScale(base));
    const untimed = { ...base, untimed: true };
    expect(effectivePeriod(untimed)).toBe(base.duration_ms * timeScale(untimed));
    expect(effectivePeriod(untimed)).toBe(5500);
  });
});
