import { describe, expect, it, vi } from 'vitest';
import { BACK_MARK, BACKGROUND_MARK, BackStack, watchBackground } from './lifecycle';

function setVisibility(v: 'hidden' | 'visible') {
  Object.defineProperty(document, 'visibilityState', { configurable: true, get: () => v });
  document.dispatchEvent(new Event('visibilitychange'));
}

describe('watchBackground', () => {
  it('fires when the page becomes hidden, not when it comes back', () => {
    const onHide = vi.fn();
    const stop = watchBackground(onHide, window, 0);
    setVisibility('hidden');
    expect(onHide).toHaveBeenCalledTimes(1);
    setVisibility('visible');
    expect(onHide).toHaveBeenCalledTimes(1);
    stop();
    setVisibility('hidden');
    expect(onHide).toHaveBeenCalledTimes(1);
    setVisibility('visible');
  });

  it('merges visibilitychange and pagehide of the same exit', () => {
    const onHide = vi.fn();
    const stop = watchBackground(onHide, window, 1000);
    setVisibility('hidden');
    window.dispatchEvent(new Event('pagehide'));
    expect(onHide).toHaveBeenCalledTimes(1);
    stop();
    setVisibility('visible');
  });
});

describe('console markers read by the Android smoke test', () => {
  it('logs the background and handled-back lines', () => {
    const info = vi.spyOn(console, 'info').mockImplementation(() => {});
    const stop = watchBackground(() => {}, window, 0);
    setVisibility('hidden');
    stop();
    setVisibility('visible');
    const stack = new BackStack({ pushState: vi.fn() });
    stack.push(() => true);
    stack.onPop();
    expect(info).toHaveBeenCalledWith(BACKGROUND_MARK);
    expect(info).toHaveBeenCalledWith(BACK_MARK);
    info.mockRestore();
  });
});

describe('BackStack', () => {
  it('keeps one guard entry while a handler can consume back', () => {
    const h = { pushState: vi.fn() };
    const stack = new BackStack(h);
    let onPage = true;
    const off = stack.push(() => {
      if (!onPage) return false;
      onPage = false;
      return true;
    });
    const offTop = stack.push(() => false);
    // Only one history entry, however many handlers.
    expect(h.pushState).toHaveBeenCalledTimes(1);
    // The most recent handler wins: it declines, the guard is not re-armed.
    expect(stack.onPop()).toBe(false);
    expect(h.pushState).toHaveBeenCalledTimes(1);
    // Once it is unmounted the earlier handler consumes back again.
    offTop();
    stack.push(() => false)();
    expect(stack.onPop()).toBe(true);
    expect(h.pushState).toHaveBeenCalledTimes(3);
    off();
    expect(stack.size).toBe(0);
  });

  it('re-arms after a consumed back and lets the next one leave the app', () => {
    const h = { pushState: vi.fn() };
    const stack = new BackStack(h);
    let tab = 'player';
    stack.push(() => {
      if (tab === 'hub') return false;
      tab = 'hub';
      return true;
    });
    expect(stack.onPop()).toBe(true);
    expect(tab).toBe('hub');
    expect(h.pushState).toHaveBeenCalledTimes(2);
    expect(stack.onPop()).toBe(false);
    expect(h.pushState).toHaveBeenCalledTimes(2);
  });
});
