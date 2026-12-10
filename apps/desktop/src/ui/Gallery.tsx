// Development-only gallery of the illustrations (open /?gallery with `pnpm dev`).
// Shows, for each scene, the raster art when the manifest provides it and the SVG fallback beside it,
// plus the measured decoded-memory footprint against the budget (FOO-11).
import { useEffect, useState } from 'react';
import { Illustration, type Scene } from './Illustration';
import { cache, hasArt, loadSceneArt } from './artLoader';
import { manifest } from './artManifest';

const SCENES: Scene[] = manifest.scenes.map((s) => s.id);

const mb = (b: number) => (b / (1024 * 1024)).toFixed(1);

export function Gallery() {
  const [bytes, setBytes] = useState(0);
  const withArt = SCENES.filter((s) => hasArt(s));
  useEffect(() => {
    let live = true;
    void Promise.all(withArt.map((s) => loadSceneArt(s))).then(() => live && setBytes(cache.bytes));
    return () => {
      live = false;
    };
  }, [withArt.length]); // eslint-disable-line react-hooks/exhaustive-deps
  const budget = manifest.spec.memory_budget_bytes;
  return (
    <main className="content">
      <p className="dim" data-testid="gallery-memory">
        art scenes: {withArt.length}/{SCENES.length} · decoded: {mb(bytes)} MB / budget {mb(budget)} MB ·
        cached scenes: {cache.size}/{manifest.spec.cache_scenes}
      </p>
      <div style={{ display: 'grid', gridTemplateColumns: 'repeat(3, 1fr)', gap: 16 }}>
        {SCENES.map((s) => (
          <figure key={s} style={{ margin: 0 }} data-testid={`gallery-${s}`}>
            <Illustration scene={s} shirt="#2563eb" rival="#b91c1c" label={s} />
            {hasArt(s) && (
              <Illustration scene={s} shirt="#2563eb" rival="#b91c1c" label={`${s} (svg)`} forceSvg />
            )}
            <figcaption className="dim">
              {s} · {hasArt(s) ? 'art + svg' : 'svg fallback'}
            </figcaption>
          </figure>
        ))}
      </div>
    </main>
  );
}
