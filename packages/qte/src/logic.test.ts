import { describe, expect, it } from 'vitest';
import {
  controlFor,
  DEFAULT_KEYMAP,
  directionResult,
  pingPong,
  powerAt,
  SequenceTracker,
  timingError,
} from './logic';

describe('timing', () => {
  it('ping-pong covers 0..1', () => {
    expect(pingPong(0, 1000)).toBe(0);
    expect(pingPong(500, 1000)).toBe(1);
    expect(pingPong(250, 1000)).toBeCloseTo(0.5);
  });
  it('error is zero at the crossing and signed around it', () => {
    expect(timingError(250, 1000)).toBe(0); // going up crosses 0.5 at 250ms
    expect(timingError(750, 1000)).toBe(0); // going down
    expect(timingError(270, 1000)).toBe(20);
    expect(timingError(230, 1000)).toBe(-20);
    expect(Math.abs(timingError(1250 + 40, 1000))).toBe(40);
  });
});

describe('direction', () => {
  it('maps the reticle to zones and offsets', () => {
    expect(directionResult({ x: 1 / 6, y: 0.25 })).toEqual({ zone: 0, offset: 0 });
    expect(directionResult({ x: 0.5, y: 0.75 }).zone).toBe(4);
    expect(directionResult({ x: 0.99, y: 0.99 }).zone).toBe(5);
    const corner = directionResult({ x: 0, y: 0 });
    expect(corner.offset).toBeCloseTo(1);
  });
});

describe('sequence', () => {
  it('counts correct keys and never soft-locks', () => {
    const t = new SequenceTracker(['up', 'left', 'right']);
    expect(t.press('up')).toBe(true);
    expect(t.press('down')).toBe(false);
    expect(t.press('right')).toBe(true);
    expect(t.done).toBe(true);
    expect(t.result(1200)).toEqual({ kind: 'sequence', correct: 2, total: 3, elapsed_ms: 1200 });
  });
});

describe('power & controls', () => {
  it('power peaks at the period', () => {
    expect(powerAt(1000, 1000)).toBe(1);
    expect(powerAt(500, 1000)).toBeCloseTo(0.5);
  });
  it('maps AZERTY and QWERTY keys', () => {
    expect(controlFor('KeyZ', DEFAULT_KEYMAP)).toBe('up');
    expect(controlFor('KeyW', DEFAULT_KEYMAP)).toBe('up');
    expect(controlFor('Space', DEFAULT_KEYMAP)).toBe('action');
    expect(controlFor('KeyP', DEFAULT_KEYMAP)).toBeNull();
  });
});
