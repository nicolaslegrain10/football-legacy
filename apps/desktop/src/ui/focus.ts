// Keyboard focus across screen transitions (FOO-29, WCAG 2.4.3).
// Focus is only moved when a screen or a step appears, never while the player
// is typing or choosing: `onlyIfLost` leaves it where it is unless the element
// that held it has disappeared or been disabled (focus then falls on BODY).
import { useEffect, type DependencyList, type RefObject } from 'react';

/** True when nothing useful holds the keyboard focus. */
export function focusLost(doc: Document = document): boolean {
  const a = doc.activeElement;
  return !a || a === doc.body || a === doc.documentElement || !a.isConnected;
}

/** Moves the focus to `el` (without scrolling the page) and reports success. */
export function focusElement(el: HTMLElement | null | undefined, onlyIfLost = false): boolean {
  if (!el || !el.isConnected) return false;
  if (onlyIfLost && !focusLost(el.ownerDocument)) return false;
  el.focus({ preventScroll: true });
  return el.ownerDocument.activeElement === el;
}

/**
 * Gives the focus to `ref` when the component mounts, and again whenever one
 * of `deps` changes. Headings that receive it need `tabIndex={-1}`.
 */
export function useFocusOnMount(
  ref: RefObject<HTMLElement | null>,
  { onlyIfLost = false, deps = [] }: { onlyIfLost?: boolean; deps?: DependencyList } = {},
) {
  useEffect(() => {
    focusElement(ref.current, onlyIfLost);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, deps);
}

const FOCUSABLE =
  'a[href], button:not(:disabled), input:not(:disabled), select:not(:disabled), textarea:not(:disabled), [tabindex]:not([tabindex="-1"])';

/** Focusable elements inside `root`, in document order. */
export function focusables(root: HTMLElement): HTMLElement[] {
  return [...root.querySelectorAll<HTMLElement>(FOCUSABLE)].filter((e) => !e.hidden);
}

/**
 * Keydown handler that keeps Tab and Shift+Tab inside `root` (focus trap).
 * Returns true when it moved the focus itself.
 */
export function trapTab(root: HTMLElement, e: Pick<KeyboardEvent, 'key' | 'shiftKey' | 'preventDefault'>) {
  if (e.key !== 'Tab') return false;
  const items = focusables(root);
  const active = root.ownerDocument.activeElement as HTMLElement | null;
  const first = items[0];
  const last = items[items.length - 1];
  if (!first || !last) {
    e.preventDefault();
    root.focus();
    return true;
  }
  const inside = !!active && root.contains(active);
  if (e.shiftKey && (!inside || active === first || active === root)) {
    e.preventDefault();
    last.focus();
    return true;
  }
  if (!e.shiftKey && (!inside || active === last)) {
    e.preventDefault();
    first.focus();
    return true;
  }
  return false;
}
