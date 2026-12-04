import { describe, expect, it } from 'vitest';
import { DEFAULT_GESTURES, GestureTracker, guardTouchSurface, prefersTouch, swipeDirection } from './touch';

describe('swipeDirection', () => {
  it('ignores short strokes (taps with a trembling finger)', () => {
    expect(swipeDirection(10, -12, 40)).toBeNull();
  });
  it('maps the dominant axis to an arrow, screen y down', () => {
    expect(swipeDirection(0, -80, 40)).toBe('up');
    expect(swipeDirection(5, 90, 40)).toBe('down');
    expect(swipeDirection(-70, 20, 40)).toBe('left');
    expect(swipeDirection(120, -60, 40)).toBe('right');
  });
  it('rejects non-finite input', () => {
    expect(swipeDirection(Number.NaN, 100, 40)).toBeNull();
  });
});

describe('GestureTracker', () => {
  const at = (x: number, y: number, t: number) => ({ x, y, t });

  it('reports a tap for a quick, short stroke', () => {
    const g = new GestureTracker();
    expect(g.down(1, at(100, 100, 0))).toBe(true);
    expect(g.up(1, at(104, 98, 120))).toEqual({ kind: 'tap' });
    expect(g.active).toBe(false);
  });

  it('reports a swipe for a quick, long stroke', () => {
    const g = new GestureTracker();
    g.down(1, at(300, 200, 0));
    expect(g.up(1, at(300, 120, 180))).toEqual({ kind: 'swipe', dir: 'up' });
  });

  it('reports a hold (power QTE) for a slow stroke, even if the finger slid', () => {
    const g = new GestureTracker();
    g.down(1, at(300, 200, 0));
    expect(g.up(1, at(360, 200, DEFAULT_GESTURES.swipeMaxMs + 400))).toEqual({
      kind: 'hold',
      heldMs: DEFAULT_GESTURES.swipeMaxMs + 400,
    });
  });

  it('lets the first finger own the gesture', () => {
    const g = new GestureTracker();
    expect(g.down(1, at(0, 0, 0))).toBe(true);
    expect(g.down(2, at(50, 50, 10))).toBe(false);
    expect(g.up(2, at(200, 50, 30))).toBeNull();
    expect(g.up(1, at(0, 100, 60))).toEqual({ kind: 'swipe', dir: 'down' });
    // A duplicate up (pointerup + pointerupoutside) is ignored.
    expect(g.up(1, at(0, 100, 70))).toBeNull();
  });

  it('forgets the stroke when cancelled (app sent to background)', () => {
    const g = new GestureTracker();
    g.down(1, at(0, 0, 0));
    g.cancel();
    expect(g.active).toBe(false);
    expect(g.up(1, at(0, -100, 50))).toBeNull();
    expect(g.down(3, at(0, 0, 60))).toBe(true);
  });
});

describe('prefersTouch', () => {
  it('follows the coarse-pointer media query', () => {
    expect(prefersTouch(() => ({ matches: true }))).toBe(true);
    expect(prefersTouch(() => ({ matches: false }))).toBe(false);
    expect(prefersTouch(undefined)).toBe(false);
  });
});

describe('guardTouchSurface', () => {
  it('disables browser gestures on the QTE host and restores them', () => {
    const listeners: Record<string, EventListener> = {};
    const el = {
      style: { touchAction: 'auto' },
      addEventListener: (k: string, f: EventListener) => (listeners[k] = f),
      removeEventListener: (k: string) => delete listeners[k],
    } as unknown as HTMLElement;
    const undo = guardTouchSurface(el);
    expect(el.style.touchAction).toBe('none');
    let prevented = false;
    listeners.contextmenu!({ preventDefault: () => (prevented = true) } as unknown as Event);
    expect(prevented).toBe(true);
    undo();
    expect(el.style.touchAction).toBe('auto');
    expect(Object.keys(listeners)).toEqual([]);
  });
});
