// Layered raster scene: bg (parallax back), figure (shirt tinted by mask), fx (parallax front + particles).
// Parallax and particles are off under reduced motion.
import { useEffect, useId, useRef, useState, type PointerEvent } from 'react';
import { budget, loadSceneArt, hasArt, type SceneArt } from './artLoader';
import { tintInto } from './tint';
import type { Scene } from './Illustration';

export function prefersReducedMotion(): boolean {
  if (typeof document !== 'undefined' && document.documentElement.classList.contains('reduced-motion')) {
    return true;
  }
  return typeof matchMedia !== 'undefined' && matchMedia('(prefers-reduced-motion: reduce)').matches;
}

/**
 * null while loading, when there is no art for the scene, or when mounting it would exceed the
 * decoded-memory budget (the caller then shows the SVG). The memory is held while mounted.
 * With `enabled` false (SVG forced) nothing is loaded or reserved.
 */
export function useSceneArt(scene: Scene, variant?: string, enabled = true): SceneArt | null {
  const [state, setState] = useState<{ key: string; art: SceneArt | null }>({ key: '', art: null });
  const id = useId();
  const key = `${scene}:${variant ?? ''}`;
  useEffect(() => {
    if (!enabled || !hasArt(scene, variant)) return;
    let live = true;
    void loadSceneArt(scene, variant).then((art) => {
      if (!live) return;
      setState({ key, art: art && budget.acquire(id, art.bytes) ? art : null });
    });
    return () => {
      live = false;
      budget.release(id);
    };
  }, [scene, variant, key, id, enabled]);
  return enabled && state.key === key ? state.art : null;
}

const PARTICLES = 14;
/** Deterministic particle layout (no RNG): positions derive from the index. */
const particle = (i: number) => ({
  left: `${(i * 37) % 100}%`,
  delay: `${((i * 53) % 30) / 10}s`,
  size: 2 + (i % 3),
});

export function ArtScene({
  art,
  scene,
  shirt,
  rival,
  label,
  maxWidth,
  banner,
  className,
  reducedMotion = prefersReducedMotion(),
}: {
  art: SceneArt;
  scene: Scene;
  shirt: string;
  rival: string;
  label: string;
  maxWidth: number;
  banner: boolean;
  className: string;
  reducedMotion?: boolean;
}) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const [tinted, setTinted] = useState(false);
  const [shift, setShift] = useState<[number, number]>([0, 0]);
  const { bg, fx, figure, shirt_mask: mask, rival_mask: rivalMask } = art.layers;

  useEffect(() => {
    setTinted(false);
    if (!figure || (!mask && !rivalMask) || !canvas.current) return;
    const c = canvas.current;
    const load = (url: string) =>
      new Promise<HTMLImageElement>((ok, ko) => {
        const img = new Image();
        img.onload = () => ok(img);
        img.onerror = ko;
        img.src = url;
      });
    let live = true;
    void Promise.all([load(figure.url), mask ? load(mask.url) : null, rivalMask ? load(rivalMask.url) : null])
      .then(([f, m, rm]) => live && setTinted(tintInto(c, f, m, shirt, rm, rival)))
      .catch(() => undefined);
    return () => {
      live = false;
    };
  }, [figure, mask, rivalMask, shirt, rival]);

  const move = (e: PointerEvent<HTMLDivElement>) => {
    if (reducedMotion) return;
    const r = e.currentTarget.getBoundingClientRect();
    setShift([(e.clientX - r.left) / r.width - 0.5, (e.clientY - r.top) / r.height - 0.5]);
  };
  const at = (depth: number) =>
    reducedMotion ? undefined : { transform: `translate(${shift[0] * depth}px, ${shift[1] * depth}px)` };

  return (
    <div
      className={`ill ill-art ${className}`}
      role="img"
      aria-label={label}
      data-scene={scene}
      data-render="art"
      data-parallax={reducedMotion ? 'off' : 'on'}
      data-tinted={tinted ? 'true' : 'false'}
      style={{ width: '100%', maxWidth, aspectRatio: banner ? '8 / 3' : '5 / 3' }}
      onPointerMove={move}
    >
      {bg && <img className="ill-layer" src={bg.url} alt="" draggable={false} style={at(-8)} />}
      {figure && (
        <>
          <img
            className="ill-layer"
            src={figure.url}
            alt=""
            draggable={false}
            style={{ ...at(4), visibility: tinted ? 'hidden' : 'visible' }}
          />
          <canvas
            className="ill-layer"
            ref={canvas}
            style={{ ...at(4), visibility: tinted ? 'visible' : 'hidden' }}
          />
        </>
      )}
      {fx && <img className="ill-layer" src={fx.url} alt="" draggable={false} style={at(12)} />}
      {!reducedMotion && (
        <div className="ill-particles" data-testid="art-particles" aria-hidden="true">
          {Array.from({ length: PARTICLES }, (_, i) => {
            const p = particle(i);
            return (
              <span
                key={i}
                style={{ left: p.left, animationDelay: p.delay, width: p.size, height: p.size }}
              />
            );
          })}
        </div>
      )}
    </div>
  );
}
