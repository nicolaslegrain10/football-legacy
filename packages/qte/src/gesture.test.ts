import { describe, expect, it } from 'vitest';
import type { QteKind, QteSpec } from '@fl/game-contracts';
import {
  AIM_AREA,
  aimFromScreen,
  chargePower,
  clampAim,
  contactClock,
  contactError,
  contactInput,
  deadlineMs,
  effectiveCharge,
  effectiveFlight,
  hasExpired,
  penaltyInput,
  screenFromAim,
  StillnessTracker,
  strikeInput,
} from './logic';

function spec(kind: QteKind, extra: Partial<QteSpec> = {}): QteSpec {
  return {
    kind,
    difficulty: 0.5,
    window_ms: 80,
    duration_ms: 1200,
    sequence: [],
    target_power: 0.6,
    drift: 0.2,
    untimed: false,
    charge_ms: 1000,
    defence: null,
    cue: null,
    ...extra,
  };
}

const GOAL = { left: 200, top: 70, width: 240, height: 120 };

describe('aim in goal units', () => {
  it('maps the screen to the goal and back', () => {
    expect(aimFromScreen(200, 70, GOAL)).toEqual({ x: 0, y: 0 });
    expect(aimFromScreen(440, 190, GOAL)).toEqual({ x: 1, y: 1 });
    const a = aimFromScreen(320, 130, GOAL);
    expect(a.x).toBeCloseTo(0.5);
    expect(screenFromAim(a, GOAL)).toEqual({ x: 320, y: 130 });
  });
  it('lets the reticle leave the frame but not the aim area', () => {
    const wide = aimFromScreen(170, 130, GOAL);
    expect(wide.x).toBeLessThan(0); // outside the post: a legitimate miss
    const far = clampAim({ x: 9, y: -9 });
    expect(far).toEqual({ x: AIM_AREA.maxX, y: AIM_AREA.minY });
  });
});

describe('strike & penalty measurements', () => {
  it('charge rises to 1 at charge_ms and falls back', () => {
    expect(chargePower(0, 1000)).toBe(0);
    expect(chargePower(1000, 1000)).toBe(1);
    expect(chargePower(500, 1000)).toBeCloseTo(0.5);
    expect(chargePower(1500, 1000)).toBeCloseTo(0.5);
  });
  it('builds raw inputs only (no outcome computed in TS)', () => {
    expect(strikeInput({ x: 0.1, y: 0.2 }, 1.4)).toEqual({
      kind: 'strike',
      aim_x: 0.1,
      aim_y: 0.2,
      power: 1,
    });
    expect(penaltyInput({ x: 0.9, y: 0.8 }, 0.6, 812.4)).toEqual({
      kind: 'penalty',
      aim_x: 0.9,
      aim_y: 0.8,
      power: 0.6,
      still_ms: 812,
    });
  });
  it('measures how long the aim stayed still, ignoring tiny movements', () => {
    const t = new StillnessTracker(0.02);
    expect(t.stillMs(0)).toBe(0);
    t.update(0, { x: 0.5, y: 0.5 });
    t.update(300, { x: 0.51, y: 0.5 }); // below epsilon
    expect(t.stillMs(600)).toBe(600);
    t.update(700, { x: 0.8, y: 0.5 }); // the player moved
    expect(t.stillMs(900)).toBe(200);
  });
  it('stops counting when the charge starts (a long press is not hesitation)', () => {
    const t = new StillnessTracker(0.02);
    t.update(0, { x: 0.5, y: 0.5 });
    t.freeze(400, { x: 0.5, y: 0.5 }); // the player presses after 400 ms of stillness
    // Holding for 1170 ms on a touch screen would exceed a 1150 ms reading threshold.
    expect(t.stillMs(1570)).toBe(400);
    t.update(1000, { x: 0.9, y: 0.1 }); // moving during the charge changes nothing
    expect(t.stillMs(1600)).toBe(400);
    t.freeze(1700, { x: 0.9, y: 0.1 }); // idempotent: the first press wins
    expect(t.stillMs(2000)).toBe(400);
  });
  it('counts a new aim on pointer-down even if no frame has rendered it yet', () => {
    const t = new StillnessTracker();
    t.update(16, { x: 0.5, y: 0.5 });
    t.update(1280, { x: 0.5, y: 0.5 });
    t.freeze(1300, { x: 0.9, y: 0.1 });
    expect(t.stillMs(1700)).toBe(0);
  });
});

describe('contact measurements', () => {
  it('error is signed around the ball arrival', () => {
    expect(contactError(1200, 1200)).toBe(0);
    expect(contactError(1150, 1200)).toBe(-50);
    expect(contactError(1260.4, 1200)).toBe(60);
    expect(contactInput(-40.6, 1.3)).toEqual({
      kind: 'contact',
      error_ms: -41,
      aim_x: 1,
    });
  });
  it('the ball comes back in untimed mode instead of imposing a deadline', () => {
    expect(contactClock(2500, 1000, false)).toBe(2500);
    expect(contactClock(2600, 1000, true)).toBe(1000);
  });
});

describe('accessibility', () => {
  const kinds: QteKind[] = ['timing', 'direction', 'sequence', 'power', 'strike', 'contact', 'penalty'];
  it('every timed QTE resolves by itself (no soft-lock)', () => {
    for (const k of kinds) {
      const d = deadlineMs(spec(k));
      expect(d, k).not.toBeNull();
      expect(d!, k).toBeGreaterThan(0);
      expect(Number.isFinite(d!), k).toBe(true);
    }
  });
  it('untimed mode removes deadlines and slows gestures down', () => {
    for (const k of kinds) expect(deadlineMs(spec(k, { untimed: true })), k).toBeNull();
    expect(effectiveCharge(spec('strike', { untimed: true }))).toBe(2500);
    expect(effectiveFlight(spec('contact', { untimed: true }))).toBe(3000);
  });
  it('the scene resolves every kind at deadlineMs, held power included', () => {
    for (const k of kinds) {
      const d = deadlineMs(spec(k))!;
      expect(hasExpired(spec(k), d), k).toBe(false);
      expect(hasExpired(spec(k), d + 1), k).toBe(true);
      expect(hasExpired(spec(k, { untimed: true }), 1e9), k).toBe(false);
    }
  });
  it('strike deadline leaves time to aim then charge fully', () => {
    const s = spec('strike');
    expect(deadlineMs(s)!).toBeGreaterThanOrEqual(s.duration_ms + effectiveCharge(s));
  });
});
