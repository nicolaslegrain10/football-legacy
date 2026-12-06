// Timing QTE staging (FOO-30): pure layout, rendered by the Phaser scene and
// snapshotted by tests. Display only: the measurement sent to the engine is
// still `timingError` from ./logic, unchanged.
import type { QteSpec } from '@fl/game-contracts';
import { effectivePeriod, pingPong } from './logic';
import type { QtePalette } from './palette';

export type Shape =
  | { kind: 'rect'; x: number; y: number; w: number; h: number; fill: string }
  | { kind: 'frame'; x: number; y: number; w: number; h: number; stroke: string; width: number }
  | { kind: 'line'; x1: number; y1: number; x2: number; y2: number; stroke: string; width: number }
  | { kind: 'circle'; x: number; y: number; r: number; fill: string }
  | { kind: 'ring'; x: number; y: number; r: number; stroke: string; width: number };

export type TimingFeedback = 'early' | 'late' | 'perfect';

/** Bar geometry, in scene pixels (640×300 canvas). */
export const TIMING_BAR = { x0: 80, x1: 560, y: 150, half: 14 } as const;
export const CURSOR_RADIUS = 9;

/** Half width of the target zone, in bar units (0..1). */
export function timingZoneHalf(spec: QteSpec): number {
  return Math.min(0.45, spec.window_ms / (effectivePeriod(spec) / 2));
}

/**
 * Feedback shown when the player presses: inside the drawn zone is
 * "perfect", otherwise early (negative error) or late. Uses the same zone as
 * the drawing, so what the player sees matches what is written.
 */
export function timingFeedback(errorMs: number, spec: QteSpec): TimingFeedback {
  const zoneMs = timingZoneHalf(spec) * (effectivePeriod(spec) / 2);
  if (Math.abs(errorMs) <= zoneMs) return 'perfect';
  return errorMs < 0 ? 'early' : 'late';
}

/** Cursor position on the bar (0..1) at `elapsedMs`. */
export function timingCursor(spec: QteSpec, elapsedMs: number): number {
  return pingPong(elapsedMs, effectivePeriod(spec));
}

function barX(m: number): number {
  return TIMING_BAR.x0 + m * (TIMING_BAR.x1 - TIMING_BAR.x0);
}

/** Cursor: club ring, dark outline, chalk core. Readable on the zone and the pitch. */
export function cursorShapes(x: number, y: number, p: QtePalette): Shape[] {
  const r = CURSOR_RADIUS;
  return [
    { kind: 'ring', x, y, r: r + p.cursorOutlineWidth + 2, stroke: p.cursorRing, width: 3 },
    { kind: 'circle', x, y, r: r + p.cursorOutlineWidth, fill: p.cursorOutline },
    { kind: 'circle', x, y, r, fill: p.cursorFill },
  ];
}

/** Frozen marker at the press position: chalk line with a dark outline. */
export function pressMarkerShapes(x: number, y: number, p: QtePalette): Shape[] {
  const top = y - TIMING_BAR.half - 16;
  const bottom = y + TIMING_BAR.half + 16;
  return [
    { kind: 'line', x1: x, y1: top, x2: x, y2: bottom, stroke: p.feedbackOutline, width: 6 },
    { kind: 'line', x1: x, y1: top, x2: x, y2: bottom, stroke: p.feedback, width: 2 },
  ];
}

/**
 * Everything drawn for a timing QTE (except the pitch). `pressedAt` freezes
 * the cursor where the player pressed and adds the press marker.
 */
export function timingLayout(
  spec: QteSpec,
  elapsedMs: number,
  p: QtePalette,
  pressedAt: number | null = null,
): Shape[] {
  const { x0, x1, y, half } = TIMING_BAR;
  const zh = timingZoneHalf(spec);
  const zx0 = barX(0.5 - zh);
  const zx1 = barX(0.5 + zh);
  const n = p.notchLength;
  const shapes: Shape[] = [
    // Track, then the opaque zone framed in chalk, with start/end notches.
    { kind: 'frame', x: x0, y: y - half, w: x1 - x0, h: half * 2, stroke: p.frame, width: 3 },
    { kind: 'rect', x: zx0, y: y - half, w: zx1 - zx0, h: half * 2, fill: p.zoneFill },
    {
      kind: 'frame',
      x: zx0,
      y: y - half,
      w: zx1 - zx0,
      h: half * 2,
      stroke: p.zoneBorder,
      width: p.zoneBorderWidth,
    },
    { kind: 'line', x1: zx0, y1: y - half - n, x2: zx0, y2: y + half + n, stroke: p.notch, width: 3 },
    { kind: 'line', x1: zx1, y1: y - half - n, x2: zx1, y2: y + half + n, stroke: p.notch, width: 3 },
    // Ideal instant: short ticks outside the bar, never under the cursor.
    { kind: 'line', x1: 320, y1: y - half - n - 6, x2: 320, y2: y - half - 2, stroke: p.notch, width: 2 },
    { kind: 'line', x1: 320, y1: y + half + 2, x2: 320, y2: y + half + n + 6, stroke: p.notch, width: 2 },
  ];
  const m = timingCursor(spec, pressedAt ?? elapsedMs);
  if (pressedAt !== null) shapes.push(...pressMarkerShapes(barX(m), y, p));
  shapes.push(...cursorShapes(barX(m), y, p));
  return shapes;
}
