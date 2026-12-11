// Mobile life cycle (FOO-13): background saves and the Android back button.
// Pure browser APIs so they work in the dev bridge, in Tauri desktop and in the
// Android WebView alike. No game rule here: the engine decides what to save.
import { useEffect, useRef } from 'react';

/** Console lines read back from logcat by tools/android-smoke.sh: keep them in sync. */
export const BACKGROUND_MARK = '[fl-lifecycle] background';
export const BACK_MARK = '[fl-lifecycle] back handled';

/**
 * Calls `onHide` when the app leaves the screen: tab hidden, Android home or
 * recent-apps button, incoming call, window closed. `visibilitychange` is the
 * reliable signal on mobile; `pagehide` covers a real unload. Both may fire for
 * the same exit: calls closer than `dedupeMs` are merged.
 */
export function watchBackground(onHide: () => void, target: Window = window, dedupeMs = 1000): () => void {
  const doc = target.document;
  let last = Number.NEGATIVE_INFINITY;
  const fire = () => {
    const now = Date.now();
    if (now - last < dedupeMs) return;
    last = now;
    // Observable from outside: the Android emulator smoke test (tools/android-smoke.sh)
    // reads this line from logcat, where the WebView console is relayed.
    console.info(BACKGROUND_MARK);
    onHide();
  };
  const onVisibility = () => {
    if (doc.visibilityState === 'hidden') fire();
  };
  doc.addEventListener('visibilitychange', onVisibility);
  target.addEventListener('pagehide', fire);
  return () => {
    doc.removeEventListener('visibilitychange', onVisibility);
    target.removeEventListener('pagehide', fire);
  };
}

/**
 * Android back button / back gesture. The WebView turns it into a history
 * `back`; with no history left the activity closes. The UI navigates with
 * React state, so a single guard entry is kept in the history while a screen
 * can handle "back" (return to the hub, close a sub-screen…). Handlers form a
 * stack: the most recently mounted one wins. A handler returns `true` when it
 * consumed the event; otherwise the next back press leaves the app.
 */
export class BackStack {
  private handlers: (() => boolean)[] = [];
  private armed = false;

  constructor(private readonly h: Pick<History, 'pushState'> = window.history) {}

  push(handler: () => boolean): () => void {
    this.handlers.push(handler);
    this.arm();
    return () => {
      const i = this.handlers.lastIndexOf(handler);
      if (i >= 0) this.handlers.splice(i, 1);
    };
  }

  get size(): number {
    return this.handlers.length;
  }

  /** To call on `popstate`: the guard entry has just been consumed. */
  onPop(): boolean {
    this.armed = false;
    const top = this.handlers[this.handlers.length - 1];
    const handled = top ? top() : false;
    if (handled) {
      console.info(BACK_MARK);
      this.arm();
    }
    return handled;
  }

  /**
   * Arms the guard again if it was spent. To call as soon as a handler can
   * consume Back again (a tab opened, a match started): the guard entry is
   * consumed by every Back, including one the handlers refused.
   */
  rearm(): void {
    if (this.handlers.length > 0) this.arm();
  }

  private arm(): void {
    if (this.armed) return;
    this.armed = true;
    this.h.pushState({ flBack: true }, '');
  }
}

let shared: BackStack | null = null;
function sharedStack(): BackStack {
  if (!shared) {
    const stack = new BackStack();
    window.addEventListener('popstate', () => stack.onPop());
    shared = stack;
  }
  return shared;
}

/** Registers a back handler while the component is mounted and `enabled`. */
export function useBackHandler(handler: () => boolean, enabled = true, canConsume = false): void {
  const ref = useRef(handler);
  useEffect(() => {
    ref.current = handler;
  });
  useEffect(() => {
    if (!enabled) return;
    return sharedStack().push(() => ref.current());
  }, [enabled]);
  // The guard is spent by every Back, even a refused one: arm it again as soon
  // as this handler has something to consume (tab opened, match started).
  useEffect(() => {
    if (enabled && canConsume) sharedStack().rearm();
  }, [enabled, canConsume]);
}
