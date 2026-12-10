// Development-only gallery of the illustrations (open /?gallery with `pnpm dev`).
// Shows, for each scene, the raster art when the manifest provides it and the SVG fallback beside it,
// plus the decoded memory of the scenes mounted right now against the budget (FOO-11).
// Scenes are mounted only while visible, so that the budget holds even with many assets.
// `/?gallery&fixture` also mounts one in-memory fixture scene (tests of motion settings).
import { useEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import { Illustration, type Scene } from './Illustration';
import { ArtScene, prefersReducedMotion } from './ArtScene';
import { fixtureArt } from './artFixture';
import { budget, cache, hasArt } from './artLoader';
import { manifest } from './artManifest';

const SCENES: Scene[] = manifest.scenes.map((s) => s.id);

const mb = (b: number) => (b / (1024 * 1024)).toFixed(1);

/** Renders children only while the placeholder is on screen (or always without IntersectionObserver). */
function WhenVisible({ children }: { children: ReactNode }) {
  const ref = useRef<HTMLDivElement>(null);
  const [seen, setSeen] = useState(typeof IntersectionObserver === 'undefined');
  useEffect(() => {
    if (typeof IntersectionObserver === 'undefined' || !ref.current) return;
    const io = new IntersectionObserver(([e]) => setSeen(!!e?.isIntersecting), { rootMargin: '100px' });
    io.observe(ref.current);
    return () => io.disconnect();
  }, []);
  return (
    <div ref={ref} style={{ aspectRatio: '5 / 3', maxWidth: 460 }}>
      {seen && children}
    </div>
  );
}

export function Gallery() {
  const [, tick] = useState(0);
  useEffect(() => {
    const i = setInterval(() => tick((n) => n + 1), 500);
    return () => clearInterval(i);
  }, []);
  const withArt = SCENES.filter((s) => hasArt(s));
  const fixture = new URLSearchParams(location.search).has('fixture');
  const fixtureLayers = useMemo(() => (fixture ? fixtureArt() : null), [fixture]);
  const over = budget.bytes > budget.maxBytes;
  return (
    <main className="content">
      <p className="dim" data-testid="gallery-memory">
        art scenes: {withArt.length}/{SCENES.length} · mounted: {budget.scenes} · estimated decoded (w×h×4):{' '}
        {mb(budget.bytes)} MB / budget {mb(budget.maxBytes)} MB · refused (SVG shown): {budget.rejected} ·
        cached scenes: {cache.size}/{manifest.spec.cache_scenes}
        {over && ' · OVER BUDGET'}
      </p>
      {fixtureLayers && (
        <section data-testid="gallery-fixture">
          <ArtScene
            art={fixtureLayers}
            scene="strike"
            shirt="#2563eb"
            rival="#b91c1c"
            label="fixture"
            maxWidth={460}
            banner={false}
            className=""
            reducedMotion={prefersReducedMotion()}
          />
          <p className="dim">test fixture (flat colours, not artwork)</p>
        </section>
      )}
      <div style={{ display: 'grid', gridTemplateColumns: 'repeat(3, 1fr)', gap: 16 }}>
        {SCENES.map((s) => (
          <figure key={s} style={{ margin: 0 }} data-testid={`gallery-${s}`}>
            <WhenVisible>
              <Illustration scene={s} shirt="#2563eb" rival="#b91c1c" label={s} />
              {hasArt(s) && (
                <Illustration scene={s} shirt="#2563eb" rival="#b91c1c" label={`${s} (svg)`} forceSvg />
              )}
            </WhenVisible>
            <figcaption className="dim">
              {s} · {hasArt(s) ? 'art + svg' : 'svg fallback'}
            </figcaption>
          </figure>
        ))}
      </div>
    </main>
  );
}
