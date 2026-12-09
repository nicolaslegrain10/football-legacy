import { useEffect } from 'react';
import { useGame } from '../engine/store';

/**
 * Waiting indicator (FOO-32): once a command has been running for more than
 * SLOW_COMMAND_MS, a thin bar shows at the top of the screen and the visible
 * `main` regions are marked aria-busy. Nothing is announced: the global status
 * region (FOO-29) stays the only live region for engine results.
 */
export function BusyIndicator() {
  const { slow } = useGame();
  useEffect(() => {
    const mains = document.querySelectorAll('main');
    mains.forEach((m) => (slow ? m.setAttribute('aria-busy', 'true') : m.removeAttribute('aria-busy')));
  }, [slow]);
  if (!slow) return null;
  return <div className="busy-bar" aria-hidden data-testid="busy-indicator" />;
}
