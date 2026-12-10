// Layered raster scene: bg (parallax back), figure (shirt tinted by mask), fx (parallax front + particles).
// Parallax and particles are off under reduced motion.
import { useEffect, useRef, useState, type PointerEvent } from 'react';
import { loadSceneArt, hasArt, type SceneArt } from './artLoader';
import { tintInto } from './tint';
import type { Scene } from './Illustration';

export function prefersReducedMotion(): boolean {
  if (typeof document !== 'undefined' && document.documentElement.classList.contains('reduced-motion')) {
    return true;
  }
  return typeof matchMedia !== 'undefined' && matchMedia('(prefers-reduced-motion: reduce)').matches;
}

/** null while loading or when there is no art for the scene (the caller shows the SVG). */
export function useSceneArt(scene: Scene, variant?: string): SceneArt | null {
  const [state, setState] = useState<{ key: string; art: SceneArt | null }>({ key: '', art: null });
  const key = `${scene}:${variant ?? ''}`;
  useEffect(() => {
    if (!hasArt(scene, variant)) return;
    let live = true;
    void loadSceneArt(scene, variant).then((art) => live && setState({ key, art }));
    return () => {
      live = false;
    };
  }, [scene, variant, key]);
  return state.key === key ? state.art : null;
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
  label,
  maxWidth,
  banner,
  className,
  reducedMotion = prefersReducedMotion(),
}: {
  art: SceneArt;
  scene: Scene;
  shirt: string;
  label: string;
  maxWidth: number;
  banner: boolean;
  className: string;
  reducedMotion?: boolean;
}) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const [tinted, setTinted] = useState(false);
  const [shift, setShift] = useState<[number, number]>([0, 0]);
  const { bg, fx, figure, shirt_mask: mask } = art.layers;

  useEffect(() => {
    setTinted(false);
    if (!figure || !mask || !canvas.current) return;
    const c = canvas.current;
    const load = (url: string) =>
      new Promise<HTMLImageElement>((ok, ko) => {
        const img = new Image();
        img.onload = () => ok(img);
        img.onerror = ko;
        img.src = url;
      });
    let live = true;
    void Promise.all([load(figure.url), load(mask.url)])
      .then(([f, m]) => live && setTinted(tintInto(c, f, m, shirt)))
      .catch(() => undefined);
    return () => {
      live = false;
    };
  }, [figure, mask, shirt]);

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
