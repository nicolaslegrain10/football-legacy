// Development-only QTE test bench (open /?qte-lab=<kind> with `pnpm dev`).
// Mounts one QTE with a fixed spec and prints the raw measurement it sends,
// so input layers (keyboard, mouse, touch) can be checked deterministically.
import { useEffect, useRef, useState } from 'react';
import type { QteInput, QteKind, QteSpec } from '@fl/game-contracts';

const BASE: QteSpec = {
  kind: 'timing',
  difficulty: 0.4,
  window_ms: 90,
  duration_ms: 1400,
  sequence: ['up', 'left', 'down', 'right'],
  target_power: 0.6,
  drift: 0.1,
  untimed: false,
  charge_ms: 0,
  defence: null,
  cue: null,
};
const DURATION: Partial<Record<QteKind, number>> = {
  timing: 1400,
  direction: 3200,
  sequence: 6000,
  power: 1500,
  strike: 3000,
};

export function QteLab({ kind }: { kind: QteKind }) {
  const host = useRef<HTMLDivElement>(null);
  const [result, setResult] = useState<QteInput | null>(null);
  useEffect(() => {
    if (!host.current) return;
    const el = host.current;
    let dispose: (() => void) | null = null;
    let cancelled = false;
    void import('@fl/qte/scene').then(({ mountQte }) => {
      if (cancelled) return;
      dispose = mountQte(el, {
        spec: { ...BASE, kind, duration_ms: DURATION[kind] ?? BASE.duration_ms },
        reducedMotion: true,
        onDone: setResult,
      });
    });
    return () => {
      cancelled = true;
      dispose?.();
    };
  }, [kind]);
  return (
    <main className="content stack" data-testid={`qte-lab-${kind}`}>
      <div className="qte-host" ref={host} />
      <output data-testid="qte-lab-result">{result ? JSON.stringify(result) : ''}</output>
    </main>
  );
}
