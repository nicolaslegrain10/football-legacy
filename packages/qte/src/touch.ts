// Pointer / touch input layer shared by every QTE scene (FOO-13).
//
// Phaser already delivers mouse and touch as "pointers"; what a finger cannot
// do is press the arrow keys. This module turns a pointer stroke into the same
// abstract `Control`s as the keyboard: a press/release of `action` for taps
// and holds, plus one direction for a quick swipe. It is pure (no Phaser, no
// DOM) so it can be unit-tested and reused by the new QTE scenes.

import type { Control } from './logic';

export type Direction = Exclude<Control, 'action'>;

export interface PointerSample {
  /** Position in scene units (the 640×300 QTE canvas). */
  x: number;
  y: number;
  /** Timestamp in ms (any monotonic clock). */
  t: number;
}

export interface GestureOptions {
  /** Minimum travel, in scene units, for a stroke to count as a swipe. */
  swipeMinDistance: number;
  /** Strokes slower than this are holds/drags, not swipes. */
  swipeMaxMs: number;
}

/**
 * Defaults tuned for phones: the QTE canvas is 640 units wide and is shown
 * ~330–760 CSS px wide, so 40 units ≈ 20–48 CSS px of finger travel.
 */
export const DEFAULT_GESTURES: GestureOptions = { swipeMinDistance: 40, swipeMaxMs: 700 };

/**
 * Direction of a stroke, or null when it is too short. The dominant axis wins;
 * screen y grows downwards, so a stroke towards the top is `up`.
 */
export function swipeDirection(dx: number, dy: number, minDistance: number): Direction | null {
  if (!Number.isFinite(dx) || !Number.isFinite(dy)) return null;
  if (Math.hypot(dx, dy) < minDistance) return null;
  if (Math.abs(dx) >= Math.abs(dy)) return dx < 0 ? 'left' : 'right';
  return dy < 0 ? 'up' : 'down';
}

export type GestureResult =
  { kind: 'tap' } | { kind: 'hold'; heldMs: number } | { kind: 'swipe'; dir: Direction };

/**
 * Follows one stroke at a time (the first finger down owns the gesture; extra
 * fingers are ignored so a palm or second thumb cannot double-trigger).
 */
export class GestureTracker {
  private start: PointerSample | null = null;
  private pointerId: number | null = null;

  constructor(private readonly opts: GestureOptions = DEFAULT_GESTURES) {}

  get active(): boolean {
    return this.start !== null;
  }

  /**
   * Whether a move of pointer `id` counts: the owner's, or any pointer while
   * no stroke is in progress (a mouse hovering to aim). A second finger never
   * moves the aim of the first.
   */
  owns(id: number): boolean {
    return this.start === null || id === this.pointerId;
  }

  /** Returns false when another pointer already owns the gesture. */
  down(id: number, p: PointerSample): boolean {
    if (this.start) return false;
    this.start = p;
    this.pointerId = id;
    return true;
  }

  /** Ends the stroke owned by `id`; null for foreign pointers or no stroke. */
  up(id: number, p: PointerSample): GestureResult | null {
    if (!this.start || id !== this.pointerId) return null;
    const s = this.start;
    this.cancel();
    const heldMs = Math.max(0, p.t - s.t);
    if (heldMs <= this.opts.swipeMaxMs) {
      const dir = swipeDirection(p.x - s.x, p.y - s.y, this.opts.swipeMinDistance);
      if (dir) return { kind: 'swipe', dir };
    }
    return heldMs <= this.opts.swipeMaxMs ? { kind: 'tap' } : { kind: 'hold', heldMs };
  }

  /** Forget the current stroke (app sent to background, pointer cancelled). */
  cancel(): void {
    this.start = null;
    this.pointerId = null;
  }
}

/** Whether the primary input is a finger (coarse pointer, no hover). */
export function prefersTouch(
  mq: ((q: string) => { matches: boolean }) | undefined = globalThis.matchMedia,
): boolean {
  if (typeof mq !== 'function') return false;
  try {
    return mq('(pointer: coarse)').matches;
  } catch {
    return false;
  }
}

/**
 * Prevents the browser from turning QTE gestures into scrolling, zooming,
 * text selection or the long-press context menu. Returns an undo function.
 */
export function guardTouchSurface(el: HTMLElement): () => void {
  const prev = el.style.touchAction;
  el.style.touchAction = 'none';
  const block = (e: Event) => e.preventDefault();
  el.addEventListener('contextmenu', block);
  el.addEventListener('selectstart', block);
  return () => {
    el.style.touchAction = prev;
    el.removeEventListener('contextmenu', block);
    el.removeEventListener('selectstart', block);
  };
}
