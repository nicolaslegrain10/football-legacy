import { describe, expect, it } from 'vitest';
import type { DefenceCue, QteKind, QteSpec } from '@fl/game-contracts';
import { DefenceGesture, GOAL } from './defence-gesture';
import { RUSH } from './defence';
import { DEFAULT_KEYMAP, controlFor } from './logic';
import { BAD, CHALK, GOOD, NON_TEXT_MARKS, PITCH, PITCH_DARK } from './palette';

function spec(kind: QteKind, defence: DefenceCue, extra: Partial<QteSpec> = {}): QteSpec {
  return {
    kind,
    difficulty: 0.5,
    window_ms: 80,
    duration_ms: 2500,
    sequence: [],
    target_power: 0.6,
    drift: 0.2,
    untimed: false,
    charge_ms: 0,
    defence,
    cue: null,
    ...extra,
  };
}

const tackle = spec('tackle', { kind: 'tackle', exposed_ms: 1000, attacker_side: 1, sliding: false });
const aerial = spec('aerial', {
  kind: 'aerial',
  start: 0.4,
  landing: 0.3,
  peak_ms: 1100,
  attacker_at: 0.38,
  speed: 0.5,
});
const rush = spec('rush_out', {
  kind: 'rush_out',
  attacker_x: 0.8,
  touch_ms: 1100,
  depth: 0.4,
  speed: 1,
  assist: false,
});
const save = spec('save', {
  kind: 'save',
  release_ms: 800,
  flight_ms: 850,
  aim_x: 0.1,
  aim_y: 0.8,
  penalty: false,
});
const intercept = spec('intercept', {
  kind: 'intercept',
  pass_ms: 700,
  cross_ms: 1300,
  lane: 0.7,
  start: 0.5,
  speed: 0.6,
  reach: 0.08,
});
const distribution = spec('distribution', {
  kind: 'distribution',
  throw: false,
  targets: [
    { x: -0.7, distance: 0.4, marked: true },
    { x: 0, distance: 0.55, marked: false },
    { x: 0.7, distance: 0.9, marked: false },
  ],
});

/** Advances by `ms` in 20 ms scene frames, like the render loop. */
function run(g: DefenceGesture, ms: number) {
  for (let t = 0; t < ms; t += 20) g.tick(20);
}

describe('keyboard and gamepad controls', () => {
  it('the default keymap reaches every control', () => {
    expect(controlFor('ArrowUp', DEFAULT_KEYMAP)).toBe('up');
    expect(controlFor('Space', DEFAULT_KEYMAP)).toBe('action');
  });

  it('tackle: the key picks the side and the time error is measured against the exposure', () => {
    const g = new DefenceGesture(tackle);
    run(g, 1000);
    g.control('up', true);
    expect(g.result).toEqual({ kind: 'tackle', error_ms: 0, side: -1 });
  });

  it('tackle: the measurement is sent once, a second key changes nothing', () => {
    const g = new DefenceGesture(tackle);
    run(g, 900);
    g.control('down', true);
    const first = g.result;
    run(g, 100);
    g.control('up', true);
    g.control('action', true);
    expect(g.result).toBe(first);
    expect(first).toEqual({ kind: 'tackle', error_ms: -100, side: 1 });
  });

  it('tackle: resolves by itself at the deadline, never a soft-lock', () => {
    const g = new DefenceGesture(tackle);
    run(g, 2600);
    expect(g.result).toMatchObject({ kind: 'tackle', side: 0 });
  });

  it('aerial: starts where the cue says, walks with the keys, jumps with the action', () => {
    const g = new DefenceGesture(aerial);
    expect(g.pos).toBe(0.4);
    g.control('left', true);
    run(g, 200);
    g.control('left', false);
    expect(g.pos).toBeCloseTo(0.3, 1);
    run(g, 900);
    g.control('action', true);
    // 200 ms walking + 900 ms waiting: the peak is at 1100 ms.
    expect(g.result).toMatchObject({ kind: 'aerial', error_ms: 0 });
  });

  it('rush-out: sends the raw keeper position at the speed the engine accepts', () => {
    const g = new DefenceGesture(rush);
    g.control('down', true);
    run(g, 400);
    g.control('down', false);
    // Moved 0.4 half-widths at speed 1.
    expect(g.keeperX).toBeCloseTo(0.4, 1);
    run(g, 700);
    g.control('action', true);
    expect(g.result).toMatchObject({ kind: 'rush_out', error_ms: 0 });
    expect((g.result as { keeper_x: number }).keeper_x).toBeCloseTo(0.4, 1);
    // Anything else would have been refused by the engine as unreachable.
  });

  it('save: the dive uses the reticle and the time since the strike', () => {
    const g = new DefenceGesture(save);
    g.control('left', true);
    run(g, 400);
    g.control('left', false);
    run(g, 700);
    g.control('action', true);
    const r = g.result as { kind: string; dive_x: number; dive_ms: number };
    expect(r.kind).toBe('save');
    expect(r.dive_x).toBeLessThan(0.5);
    expect(r.dive_ms).toBe(300);
  });

  it('interception: reports when the defender first moved, resolves when the ball crosses', () => {
    const g = new DefenceGesture(intercept);
    run(g, 800);
    g.control('down', true);
    run(g, 200);
    g.control('down', false);
    run(g, 400);
    expect(g.result).toMatchObject({ kind: 'intercept' });
    const r = g.result as { moved_ms: number; position: number };
    expect(r.moved_ms).toBeGreaterThanOrEqual(780);
    expect(r.moved_ms).toBeLessThanOrEqual(820);
    expect(r.position).toBeGreaterThan(0.5);
  });

  it('distribution: the target is picked, then the power is the hold time', () => {
    const g = new DefenceGesture(distribution);
    expect(g.target).toBe(1);
    g.control('right', true);
    expect(g.target).toBe(2);
    g.control('action', true);
    run(g, 600);
    g.control('action', false);
    expect(g.result).toMatchObject({ kind: 'distribution', target: 2 });
    expect((g.result as { power: number }).power).toBeCloseTo(0.5, 1);
  });

  it('untimed mode slows the staging 2.5x but measures engine time', () => {
    const g = new DefenceGesture({ ...tackle, untimed: true });
    run(g, 2500);
    expect(g.t).toBeCloseTo(1000, -1);
    g.control('action', true);
    expect(g.result).toMatchObject({ error_ms: expect.any(Number) });
    expect(Math.abs((g.result as { error_ms: number }).error_ms)).toBeLessThan(30);
  });
});

describe('pointer controls', () => {
  const finger = (x: number, y: number) => ({ x, y, touch: true });
  const mouse = (x: number, y: number) => ({ x, y, touch: false });

  it('touch, aerial: the first contact moves the defender, the jump comes on release', () => {
    const g = new DefenceGesture(aerial);
    // Finger down far to the right: no jump yet (it used to jump on the spot).
    g.pointerDown(finger(560, 200));
    expect(g.result).toBeNull();
    run(g, 600);
    expect(g.result).toBeNull();
    expect(g.pos).toBeGreaterThan(0.4);
    g.pointerMove(finger(80 + 0.3 * 480, 200));
    run(g, 1000);
    g.pointerUp();
    expect(g.result).toMatchObject({ kind: 'aerial' });
    expect((g.result as { position: number }).position).toBeCloseTo(0.3, 1);
  });

  it('touch, rush-out: the keeper is placed with the finger, he leaves on release', () => {
    const g = new DefenceGesture(rush);
    g.pointerDown(finger(300, RUSH.centreY + 0.3 * RUSH.halfWidthPx));
    expect(g.result).toBeNull();
    run(g, 800);
    g.pointerUp();
    expect(g.result).toMatchObject({ kind: 'rush_out' });
    expect((g.result as { keeper_x: number }).keeper_x).toBeCloseTo(0.3, 1);
  });

  it('mouse: the click is the action, as before', () => {
    const g = new DefenceGesture(aerial);
    g.pointerMove(mouse(80 + 0.3 * 480, 200));
    run(g, 600);
    g.pointerDown(mouse(80 + 0.3 * 480, 200));
    expect(g.result).toMatchObject({ kind: 'aerial' });
  });

  it('touch, save: a tap dives to the tapped point of the goal', () => {
    const g = new DefenceGesture(save);
    run(g, 900);
    g.pointerDown(finger(GOAL.x + GOAL.w * 0.2, GOAL.y + GOAL.h * 0.75));
    const r = g.result as { dive_x: number; dive_y: number };
    expect(r.dive_x).toBeCloseTo(0.2, 6);
    expect(r.dive_y).toBeCloseTo(0.75, 6);
    g.pointerUp();
    expect(g.result).toBe(g.result);
  });

  it('touch, tackle: the side comes from where the finger lands', () => {
    const g = new DefenceGesture(tackle);
    run(g, 1000);
    g.pointerDown(finger(200, 60));
    expect(g.result).toMatchObject({ kind: 'tackle', side: -1 });
  });

  it('touch, distribution: pick the nearest target, hold to charge, release to throw', () => {
    const g = new DefenceGesture(distribution);
    g.pointerDown(finger(320 + 0.7 * 260, 270 - 0.9 * 230));
    run(g, 600);
    g.pointerUp();
    expect(g.result).toMatchObject({ kind: 'distribution', target: 2 });
  });
});

describe('non-text contrast (WCAG 1.4.11)', () => {
  const lin = (c: number) => (c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
  const lum = (rgb: number) =>
    0.2126 * lin(((rgb >> 16) & 255) / 255) +
    0.7152 * lin(((rgb >> 8) & 255) / 255) +
    0.0722 * lin((rgb & 255) / 255);
  const mix = (fg: number, bg: number, a: number) =>
    [16, 8, 0].reduce(
      (acc, sh) => acc | (Math.round(((fg >> sh) & 255) * a + ((bg >> sh) & 255) * (1 - a)) << sh),
      0,
    );
  const ratio = (a: number, b: number) => {
    const hi = Math.max(lum(a), lum(b));
    const lo = Math.min(lum(a), lum(b));
    return (hi + 0.05) / (lo + 0.05);
  };

  it('every line, angle and marker is read at 3:1 or better on both pitch stripes', () => {
    for (const [name, m] of Object.entries(NON_TEXT_MARKS)) {
      for (const bg of [PITCH, PITCH_DARK]) {
        expect(ratio(mix(m.color, bg, m.alpha), bg), `${name} on ${bg.toString(16)}`).toBeGreaterThanOrEqual(
          3,
        );
      }
    }
    expect([CHALK, GOOD, BAD].every((c) => ratio(c, PITCH) >= 3)).toBe(true);
  });
});
