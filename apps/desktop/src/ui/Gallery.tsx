// Development-only gallery of the illustrations (open /?gallery with `pnpm dev`).
import { Illustration, type Scene } from './Illustration';

const SCENES: Scene[] = [
  'strike',
  'dribble',
  'header',
  'penalty',
  'press',
  'tackle',
  'dive',
  'throw',
  'celebrate',
  'eye',
  'faceoff',
];

export function Gallery() {
  return (
    <main className="content" style={{ display: 'grid', gridTemplateColumns: 'repeat(3, 1fr)', gap: 16 }}>
      {SCENES.map((s) => (
        <figure key={s} style={{ margin: 0 }}>
          <Illustration scene={s} shirt="#2563eb" rival="#b91c1c" label={s} />
          <figcaption className="dim">{s}</figcaption>
        </figure>
      ))}
    </main>
  );
}
