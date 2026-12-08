import { describe, expect, it } from 'vitest';
import type { QteSpec } from '@fl/game-contracts';
import { timingError } from './logic';
import { QTE_COLORS, qtePalette } from './palette';
import { type Shape, TIMING_BAR, timingFeedback, timingLayout, timingZoneHalf } from './timing-view';

const spec = {
  kind: 'timing',
  difficulty: 0.5,
  window_ms: 120,
  duration_ms: 1200,
  sequence: [],
  target_power: 0.7,
  drift: 0,
  untimed: false,
} as unknown as QteSpec;

const zoneEdges = (shapes: Shape[]) => {
  const rect = shapes.find((s) => s.kind === 'rect' && s.fill === QTE_COLORS.zone);
  if (!rect || rect.kind !== 'rect') throw new Error('no zone');
  return { x0: rect.x, x1: rect.x + rect.w };
};

describe('timing QTE layout (FOO-30)', () => {
  it('reference capture: shapes for a blue club, cursor in the zone', () => {
    // 300 ms = cursor at 0.5 (period 1200 ms): the cursor sits on the zone.
    expect(timingLayout(spec, 300, qtePalette('#2563eb'))).toMatchSnapshot();
  });

  it('reference capture: high contrast, frozen after an early press', () => {
    expect(timingLayout(spec, 250, qtePalette('#1d3a2f', { highContrast: true }), 120)).toMatchSnapshot();
  });

  it('draws the zone opaque, framed and notched at both ends (RG2)', () => {
    for (const hc of [false, true]) {
      const shapes = timingLayout(spec, 0, qtePalette('#2563eb', { highContrast: hc }));
      const { x0, x1 } = zoneEdges(shapes);
      const frame = shapes.find((s) => s.kind === 'frame' && s.x === x0 && s.w === x1 - x0);
      expect(frame, 'zone border').toBeDefined();
      const notches = shapes.filter(
        (s) => s.kind === 'line' && (s.x1 === x0 || s.x1 === x1) && s.y1 < TIMING_BAR.y - TIMING_BAR.half,
      );
      expect(notches).toHaveLength(2);
    }
  });

  it('draws the cursor in chalk with a dark outline; the club colour is only the ring', () => {
    const shapes = timingLayout(spec, 300, qtePalette('#2563eb'));
    const circles = shapes.filter((s) => s.kind === 'circle');
    expect(circles.map((c) => (c.kind === 'circle' ? c.fill : ''))).toEqual([
      QTE_COLORS.ink,
      QTE_COLORS.chalk,
    ]);
    expect(shapes.some((s) => s.kind === 'ring' && s.stroke === '#2563eb')).toBe(true);
    // Cursor is drawn last, above the zone.
    expect(shapes.at(-1)).toMatchObject({ kind: 'circle', fill: QTE_COLORS.chalk });
  });

  it('adds a frozen press marker only after the press', () => {
    const before = timingLayout(spec, 200, qtePalette('#2563eb'));
    const after = timingLayout(spec, 260, qtePalette('#2563eb'), 200);
    const marker = (s: Shape[]) => s.filter((x) => x.kind === 'line' && x.width === 6);
    expect(marker(before)).toHaveLength(0);
    expect(marker(after)).toHaveLength(1);
    // Frozen at the press position, not at the current time.
    const m = marker(after)[0]!;
    const cursor = after.at(-1)!;
    expect(cursor.kind === 'circle' && cursor.x).toBe(m.kind === 'line' && m.x1);
  });

  it('labels presses early / late / perfect consistently with the drawn zone', () => {
    const halfMs = timingZoneHalf(spec) * (spec.duration_ms / 2);
    expect(timingFeedback(0, spec)).toBe('perfect');
    expect(timingFeedback(-halfMs, spec)).toBe('perfect');
    expect(timingFeedback(-halfMs - 1, spec)).toBe('early');
    expect(timingFeedback(halfMs + 1, spec)).toBe('late');
    // Pressing too early on the way up: negative error, labelled "early".
    const e = timingError(100, spec.duration_ms);
    expect(e).toBeLessThan(0);
    expect(timingFeedback(e, spec)).toBe('early');
  });

  it('does not change the raw measurement sent to the engine', () => {
    // Same function, same values as before FOO-30.
    expect(timingError(300, 1200)).toBe(0);
    expect(timingError(250, 1200)).toBe(-50);
    expect(timingError(950, 1200)).toBe(50);
  });
});
