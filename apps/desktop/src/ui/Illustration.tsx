// Animated, procedural sports-manga illustrations (original artwork, pure SVG).
// Vocabulary: focus lines, ink outlines, halftone, impact bursts, motion trails.
// Figures are built from a small joint skeleton and wear the club colours.
import { useId, type ReactNode } from 'react';
import { ArtScene, useSceneArt } from './ArtScene';

export type Scene =
  | 'strike'
  | 'dribble'
  | 'header'
  | 'penalty'
  | 'press'
  | 'tackle'
  | 'dive'
  | 'throw'
  | 'celebrate'
  | 'eye'
  | 'faceoff';

type P = [number, number];
interface Pose {
  head: P;
  neck: P;
  hip: P;
  shoulders: [P, P];
  hips: [P, P];
  backArm: [P, P];
  frontArm: [P, P];
  backLeg: [P, P];
  frontLeg: [P, P];
}

// Local coordinates: origin between the feet, y negative upwards (~165 tall).
const POSES: Record<string, Pose> = {
  kick: {
    head: [-8, -158],
    neck: [-6, -140],
    hip: [-14, -88],
    shoulders: [
      [-22, -138],
      [6, -137],
    ],
    hips: [
      [-24, -86],
      [-4, -88],
    ],
    backArm: [
      [-42, -118],
      [-66, -104],
    ],
    frontArm: [
      [20, -122],
      [38, -138],
    ],
    backLeg: [
      [-4, -46],
      [4, 0],
    ],
    frontLeg: [
      [26, -78],
      [64, -94],
    ],
  },
  dribble: {
    head: [12, -140],
    neck: [8, -122],
    hip: [-6, -74],
    shoulders: [
      [-6, -124],
      [18, -118],
    ],
    hips: [
      [-16, -72],
      [4, -76],
    ],
    backArm: [
      [-30, -108],
      [-46, -90],
    ],
    frontArm: [
      [30, -104],
      [44, -86],
    ],
    backLeg: [
      [-24, -38],
      [-46, -8],
    ],
    frontLeg: [
      [18, -40],
      [22, 0],
    ],
  },
  header: {
    head: [16, -162],
    neck: [6, -144],
    hip: [-10, -96],
    shoulders: [
      [-6, -144],
      [16, -140],
    ],
    hips: [
      [-20, -94],
      [0, -98],
    ],
    backArm: [
      [-28, -136],
      [-46, -150],
    ],
    frontArm: [
      [26, -132],
      [36, -150],
    ],
    backLeg: [
      [-26, -60],
      [-50, -32],
    ],
    frontLeg: [
      [-2, -56],
      [-28, -40],
    ],
  },
  slide: {
    head: [-62, -58],
    neck: [-48, -50],
    hip: [-6, -24],
    shoulders: [
      [-54, -56],
      [-40, -44],
    ],
    hips: [
      [-12, -30],
      [0, -18],
    ],
    backArm: [
      [-74, -30],
      [-82, -8],
    ],
    frontArm: [
      [-30, -72],
      [-18, -92],
    ],
    backLeg: [
      [10, -4],
      [-14, 0],
    ],
    frontLeg: [
      [32, -14],
      [72, -6],
    ],
  },
  dive: {
    head: [62, -120],
    neck: [46, -114],
    hip: [-4, -96],
    shoulders: [
      [40, -124],
      [48, -106],
    ],
    hips: [
      [-8, -104],
      [0, -88],
    ],
    backArm: [
      [78, -136],
      [104, -148],
    ],
    frontArm: [
      [80, -118],
      [108, -128],
    ],
    backLeg: [
      [-32, -106],
      [-64, -118],
    ],
    frontLeg: [
      [-34, -88],
      [-66, -80],
    ],
  },
  sprint: {
    head: [14, -156],
    neck: [9, -138],
    hip: [-4, -86],
    shoulders: [
      [-6, -137],
      [16, -134],
    ],
    hips: [
      [-14, -84],
      [6, -88],
    ],
    backArm: [
      [-26, -116],
      [-42, -98],
    ],
    frontArm: [
      [28, -116],
      [32, -138],
    ],
    backLeg: [
      [-20, -44],
      [-48, -14],
    ],
    frontLeg: [
      [26, -64],
      [20, -28],
    ],
  },
  throw: {
    head: [-4, -158],
    neck: [-4, -140],
    hip: [-6, -88],
    shoulders: [
      [-18, -138],
      [8, -138],
    ],
    hips: [
      [-16, -86],
      [4, -88],
    ],
    backArm: [
      [-28, -162],
      [-12, -186],
    ],
    frontArm: [
      [26, -128],
      [46, -120],
    ],
    backLeg: [
      [-18, -44],
      [-34, 0],
    ],
    frontLeg: [
      [16, -44],
      [30, 0],
    ],
  },
  cheer: {
    head: [0, -150],
    neck: [0, -132],
    hip: [0, -80],
    shoulders: [
      [-14, -130],
      [14, -130],
    ],
    hips: [
      [-10, -78],
      [10, -78],
    ],
    backArm: [
      [-32, -152],
      [-50, -178],
    ],
    frontArm: [
      [32, -152],
      [50, -178],
    ],
    backLeg: [
      [-16, -40],
      [-26, 0],
    ],
    frontLeg: [
      [16, -40],
      [26, 0],
    ],
  },
};

const INK = '#06110d';

function Figure({
  pose,
  x,
  y,
  s = 1,
  flip = false,
  shirt,
  shorts = '#f1efe6',
  className,
  opacity = 1,
}: {
  pose: Pose;
  x: number;
  y: number;
  s?: number;
  flip?: boolean;
  shirt: string;
  shorts?: string;
  className?: string;
  opacity?: number;
}) {
  const seg = (a: P, b: P, w: number, color: string) => (
    <>
      <line x1={a[0]} y1={a[1]} x2={b[0]} y2={b[1]} stroke={INK} strokeWidth={w + 7} strokeLinecap="round" />
      <line x1={a[0]} y1={a[1]} x2={b[0]} y2={b[1]} stroke={color} strokeWidth={w} strokeLinecap="round" />
    </>
  );
  // Upper segment thicker than the lower one: reads as muscle, not as a stick.
  const limb = (a: P, b: P, c: P, w: number, color: string) => (
    <>
      {seg(b, c, w * 0.8, color)}
      {seg(a, b, w * 1.25, color)}
      <circle cx={c[0]} cy={c[1]} r={w * 0.55} fill={color} stroke={INK} strokeWidth="3" />
    </>
  );
  const [sb, sf] = pose.shoulders;
  const [hb, hf] = pose.hips;
  const skin = '#e9d8c8';
  return (
    <g
      transform={`translate(${x} ${y}) scale(${flip ? -s : s} ${s})`}
      className={className}
      opacity={opacity}
    >
      {limb(sb, pose.backArm[0], pose.backArm[1], 10, '#cdb9a6')}
      {limb(hb, pose.backLeg[0], pose.backLeg[1], 15, '#c9c6bb')}
      <polygon
        points={[sb, sf, hf, hb].map((p) => p.join(',')).join(' ')}
        fill={shirt}
        stroke={INK}
        strokeWidth="5"
        strokeLinejoin="round"
      />
      <line
        x1={pose.neck[0]}
        y1={pose.neck[1]}
        x2={pose.head[0]}
        y2={pose.head[1]}
        stroke={INK}
        strokeWidth="12"
        strokeLinecap="round"
      />
      <circle cx={pose.head[0]} cy={pose.head[1]} r="13" fill={skin} stroke={INK} strokeWidth="5" />
      {/* hair: spiky ink strokes */}
      <path
        d={`M${pose.head[0] - 14},${pose.head[1] + 2} l-14,-10 l12,-2 l-6,-14 l14,6 l4,-16 l9,12 l9,-12 l2,15 l14,-4 l-8,14 l10,6 l-14,2 z`}
        fill={INK}
      />
      {limb(hf, pose.frontLeg[0], pose.frontLeg[1], 15, shorts)}
      {limb(sf, pose.frontArm[0], pose.frontArm[1], 10, skin)}
    </g>
  );
}

function Ball({ x, y, r = 10, className }: { x: number; y: number; r?: number; className?: string }) {
  return (
    <g className={className} style={{ transformOrigin: `${x}px ${y}px` }}>
      <circle cx={x} cy={y} r={r} fill="#f8f6ee" stroke={INK} strokeWidth="3" />
      <path
        d={`M${x - r * 0.35},${y - r * 0.2} l${r * 0.35},${-r * 0.3} l${r * 0.35},${r * 0.3} l-${r * 0.15},${r * 0.4} h-${r * 0.4} z`}
        fill={INK}
      />
    </g>
  );
}

/** Concentration lines converging on a focal point (deterministic jitter). */
function FocusLines({
  cx,
  cy,
  inner = 70,
  count = 56,
}: {
  cx: number;
  cy: number;
  inner?: number;
  count?: number;
}) {
  const lines: ReactNode[] = [];
  for (let i = 0; i < count; i++) {
    const j = Math.sin(i * 12.9898) * 43758.5453;
    const rnd = j - Math.floor(j);
    const a = (i / count) * Math.PI * 2 + rnd * 0.08;
    const r0 = inner + rnd * 60;
    const w = 1 + rnd * 3;
    lines.push(
      <line
        key={i}
        x1={cx + Math.cos(a) * r0}
        y1={cy + Math.sin(a) * r0}
        x2={cx + Math.cos(a) * 520}
        y2={cy + Math.sin(a) * 520}
        stroke="#f1efe6"
        strokeOpacity={0.18 + rnd * 0.3}
        strokeWidth={w}
      />,
    );
  }
  return <g className={`ill-lines ill-lines-${count % 2}`}>{lines}</g>;
}

function Burst({
  x,
  y,
  r = 46,
  color,
  className = 'ill-burst',
}: {
  x: number;
  y: number;
  r?: number;
  color: string;
  className?: string;
}) {
  const pts: string[] = [];
  for (let i = 0; i < 16; i++) {
    const a = (i / 16) * Math.PI * 2;
    const rr = i % 2 ? r * 0.45 : r;
    pts.push(`${x + Math.cos(a) * rr},${y + Math.sin(a) * rr}`);
  }
  return (
    <polygon
      points={pts.join(' ')}
      fill={color}
      stroke={INK}
      strokeWidth="4"
      strokeLinejoin="round"
      className={className}
      style={{ transformOrigin: `${x}px ${y}px` }}
    />
  );
}

function Trail({ from, to, className = 'ill-trail' }: { from: P; to: P; className?: string }) {
  const dx = to[0] - from[0];
  const dy = to[1] - from[1];
  return (
    <g className={className}>
      {[-8, 0, 8].map((o) => (
        <line
          key={o}
          x1={from[0]}
          y1={from[1] + o}
          x2={from[0] + dx * 0.85}
          y2={from[1] + dy * 0.85 + o * 0.4}
          stroke="#f1efe6"
          strokeWidth={o === 0 ? 4 : 2}
          strokeLinecap="round"
        />
      ))}
    </g>
  );
}

function Swoosh({ d }: { d: string }) {
  return (
    <g className="ill-trail">
      <path d={d} fill="none" stroke="#f1efe6" strokeWidth="10" strokeLinecap="round" opacity="0.5" />
      <path d={d} fill="none" stroke="#f1efe6" strokeWidth="3" strokeLinecap="round" />
    </g>
  );
}

function Goal({ x, y, w = 120, h = 74, net }: { x: number; y: number; w?: number; h?: number; net: string }) {
  return (
    <g>
      <rect x={x} y={y - h} width={w} height={h} fill={`url(#${net})`} stroke="#f1efe6" strokeWidth="5" />
    </g>
  );
}

function sceneBody(scene: Scene, shirt: string, rival: string, uid: string): { focus: P; body: ReactNode } {
  const net = `net-${uid}`;
  const ground = 222;
  switch (scene) {
    case 'strike':
      return {
        focus: [250, 120],
        body: (
          <>
            <Burst x={262} y={124} color={shirt} />
            <Swoosh d="M150,200 Q200,210 262,124" />
            <Figure pose={POSES.kick!} x={190} y={ground} s={1.15} shirt={shirt} className="ill-shake" />
            <Trail from={[268, 122]} to={[400, 96]} />
            <Ball x={270} y={122} className="ill-ball-fly" />
          </>
        ),
      };
    case 'penalty':
      return {
        focus: [300, 140],
        body: (
          <>
            <Goal x={270} y={ground - 10} net={net} />
            <Figure pose={POSES.dive!} x={300} y={ground - 10} s={0.55} flip shirt={rival} opacity={0.85} />
            <Figure pose={POSES.kick!} x={120} y={ground} s={1.1} shirt={shirt} className="ill-shake" />
            <Trail from={[198, 126]} to={[340, 150]} />
            <Ball x={200} y={124} className="ill-ball-fly" />
          </>
        ),
      };
    case 'dribble':
      return {
        focus: [210, 150],
        body: (
          <>
            {[0.18, 0.35].map((o, i) => (
              <Figure
                key={o}
                pose={POSES.dribble!}
                x={150 - (2 - i) * 34}
                y={ground}
                s={1.1}
                shirt={shirt}
                opacity={o}
                className="ill-ghost"
              />
            ))}
            <Figure pose={POSES.sprint!} x={290} y={ground} s={1.0} flip shirt={rival} opacity={0.9} />
            <Figure pose={POSES.dribble!} x={190} y={ground} s={1.1} shirt={shirt} className="ill-shake" />
            <Ball x={230} y={ground - 10} className="ill-ball-roll" />
          </>
        ),
      };
    case 'header':
      return {
        focus: [210, 50],
        body: (
          <>
            <Burst x={214} y={44} r={38} color={shirt} />
            <Figure
              pose={POSES.header!}
              x={196}
              y={ground - 20}
              s={1.15}
              shirt={shirt}
              className="ill-rise"
            />
            <Trail from={[40, 30]} to={[206, 44]} />
            <Ball x={214} y={42} className="ill-ball-pop" />
          </>
        ),
      };
    case 'press':
      return {
        focus: [260, 150],
        body: (
          <>
            {[0.15, 0.3].map((o, i) => (
              <Figure
                key={o}
                pose={POSES.sprint!}
                x={120 - (2 - i) * 40}
                y={ground}
                s={1.1}
                shirt={shirt}
                opacity={o}
                className="ill-ghost"
              />
            ))}
            <Figure pose={POSES.dribble!} x={300} y={ground} s={1.0} flip shirt={rival} opacity={0.9} />
            <Figure pose={POSES.sprint!} x={170} y={ground} s={1.1} shirt={shirt} className="ill-shake" />
            <Ball x={268} y={ground - 10} />
          </>
        ),
      };
    case 'tackle':
      return {
        focus: [250, 200],
        body: (
          <>
            <Figure pose={POSES.dribble!} x={290} y={ground} s={1.05} flip shirt={rival} opacity={0.9} />
            <Burst x={262} y={ground - 12} r={34} color={shirt} />
            <Swoosh d="M90,214 Q180,226 268,206" />
            <Figure pose={POSES.slide!} x={190} y={ground} s={1.15} shirt={shirt} className="ill-slide" />
            <Ball x={276} y={ground - 12} className="ill-ball-pop" />
            <g className="ill-dust">
              {[0, 1, 2, 3].map((i) => (
                <circle
                  key={i}
                  cx={150 + i * 22}
                  cy={ground + 2}
                  r={6 + i * 2}
                  fill="#f1efe6"
                  opacity={0.35}
                />
              ))}
            </g>
          </>
        ),
      };
    case 'dive':
      return {
        focus: [300, 80],
        body: (
          <>
            <Goal x={150} y={ground} w={220} h={130} net={net} />
            <Burst x={318} y={74} r={34} color={shirt} />
            <Figure pose={POSES.dive!} x={200} y={ground - 20} s={1.1} shirt={shirt} className="ill-dive" />
            <Trail from={[400, 40]} to={[322, 72]} />
            <Ball x={324} y={72} className="ill-ball-pop" />
          </>
        ),
      };
    case 'throw':
      return {
        focus: [190, 40],
        body: (
          <>
            <Figure pose={POSES.throw!} x={180} y={ground} s={1.1} shirt={shirt} className="ill-rise" />
            <Trail from={[172, 18]} to={[400, 60]} />
            <Ball x={168} y={14} className="ill-ball-pop" />
          </>
        ),
      };
    case 'celebrate':
      return {
        focus: [200, 110],
        body: (
          <>
            <Burst x={200} y={110} r={120} color={shirt} className="ill-burst-big" />
            <g className="ill-confetti">
              {Array.from({ length: 18 }, (_, i) => (
                <rect
                  key={i}
                  x={40 + ((i * 53) % 320)}
                  y={20 + ((i * 37) % 120)}
                  width="7"
                  height="12"
                  fill={i % 3 ? '#ffd27a' : '#f1efe6'}
                  transform={`rotate(${i * 29} ${40 + ((i * 53) % 320)} ${20 + ((i * 37) % 120)})`}
                />
              ))}
            </g>
            <Figure pose={POSES.cheer!} x={200} y={ground} s={1.2} shirt={shirt} className="ill-rise" />
          </>
        ),
      };
    case 'faceoff':
      return {
        focus: [200, 120],
        body: (
          <>
            <path
              d="M200,0 L184,90 L214,110 L190,240"
              fill="none"
              stroke="#ffd27a"
              strokeWidth="6"
              className="ill-bolt"
            />
            <Figure pose={POSES.sprint!} x={130} y={ground} s={1.15} shirt={shirt} className="ill-shake" />
            <Figure pose={POSES.sprint!} x={270} y={ground} s={1.15} flip shirt={rival} />
          </>
        ),
      };
    case 'eye':
    default:
      return {
        focus: [200, 120],
        body: (
          <g className="ill-eye">
            <path d="M70,124 Q200,10 330,116 Q200,206 70,124 Z" fill="#f8f6ee" stroke={INK} strokeWidth="8" />
            <circle cx="206" cy="118" r="54" fill={`url(#iris-${uid})`} stroke={INK} strokeWidth="5" />
            <circle
              cx="206"
              cy="118"
              r="20"
              fill={INK}
              className="ill-pupil"
              style={{ transformOrigin: '206px 118px' }}
            />
            <circle cx="226" cy="98" r="10" fill="#fff" className="ill-glint" />
            <path
              d="M58,118 Q200,-6 344,104"
              fill="none"
              stroke={INK}
              strokeWidth="14"
              strokeLinecap="round"
            />
            {[0, 1, 2, 3, 4].map((i) => (
              <line
                key={i}
                x1={300 + i * 10}
                y1={86 + i * 6}
                x2={334 + i * 14}
                y2={64 + i * 4}
                stroke={INK}
                strokeWidth="6"
                strokeLinecap="round"
              />
            ))}
            {[0, 1, 2].map((i) => (
              <line
                key={i}
                x1={110 + i * 26}
                y1={182 + i * 2}
                x2={128 + i * 26}
                y2={168 + i * 2}
                stroke={INK}
                strokeWidth="3"
                strokeLinecap="round"
                opacity="0.6"
              />
            ))}
          </g>
        ),
      };
  }
}

function SvgIllustration({
  scene,
  shirt,
  rival = '#1f2937',
  label,
  maxWidth = 460,
  banner = false,
  className = '',
}: {
  scene: Scene;
  shirt: string;
  rival?: string;
  label: string;
  maxWidth?: number;
  /** Wide, short crop for dialogs and banners. */
  banner?: boolean;
  className?: string;
}) {
  const uid = useId().replace(/:/g, '');
  const { focus, body } = sceneBody(scene, shirt, rival, uid);
  const ids = { tone: `tone-${uid}`, bg: `bg-${uid}`, fade: `fade-${uid}` };
  return (
    <svg
      className={`ill ${className}`}
      viewBox="0 0 400 240"
      preserveAspectRatio={banner ? 'xMidYMid slice' : 'xMidYMid meet'}
      role="img"
      aria-label={label}
      style={{ width: '100%', maxWidth, aspectRatio: banner ? '8 / 3' : '5 / 3' }}
      data-scene={scene}
      data-render="svg"
    >
      <defs>
        <radialGradient id={ids.bg} cx={focus[0] / 400} cy={focus[1] / 240} r="0.85">
          <stop offset="0" stopColor={shirt} stopOpacity="0.55" />
          <stop offset="0.55" stopColor="#0d2a3f" />
          <stop offset="1" stopColor="#050d14" />
        </radialGradient>
        <pattern
          id={ids.tone}
          width="7"
          height="7"
          patternUnits="userSpaceOnUse"
          patternTransform="rotate(30)"
        >
          <circle cx="3.5" cy="3.5" r="1.4" fill="#f1efe6" />
        </pattern>
        <linearGradient id={ids.fade} x1="0" y1="0" x2="1" y2="1">
          <stop offset="0" stopColor="#fff" stopOpacity="0.5" />
          <stop offset="0.6" stopColor="#fff" stopOpacity="0" />
        </linearGradient>
        <mask id={`m-${uid}`}>
          <rect width="400" height="240" fill={`url(#${ids.fade})`} />
        </mask>
        <pattern id={`net-${uid}`} width="10" height="10" patternUnits="userSpaceOnUse">
          <path d="M0,0 L10,10 M10,0 L0,10" stroke="#f1efe6" strokeOpacity="0.35" strokeWidth="1" />
        </pattern>
        <radialGradient id={`iris-${uid}`}>
          <stop offset="0" stopColor="#ffd27a" />
          <stop offset="0.35" stopColor={shirt} />
          <stop offset="1" stopColor="#020a10" />
        </radialGradient>
      </defs>
      <rect width="400" height="240" fill={`url(#${ids.bg})`} />
      <rect width="400" height="240" fill={`url(#${ids.tone})`} mask={`url(#m-${uid})`} opacity="0.5" />
      <FocusLines cx={focus[0]} cy={focus[1]} inner={scene === 'eye' ? 150 : 80} />
      {scene !== 'eye' && <rect y="222" width="400" height="18" fill="#06110d" opacity="0.6" />}
      {scene === 'eye' ? (
        body
      ) : (
        // Shrink towards the ground line so heads and high balls stay in frame.
        <g transform="translate(200 228) scale(0.86) translate(-200 -228)">{body}</g>
      )}
      {/* Panel border, slightly skewed like a manga frame. */}
      <polygon points="2,2 398,2 398,238 2,238" fill="none" stroke="#050d14" strokeWidth="6" />
    </svg>
  );
}

/**
 * Raster art from the manifest when every required layer is bundled and loaded;
 * otherwise (no asset, loading, or load error) the procedural SVG scene.
 */
export function Illustration(props: {
  scene: Scene;
  shirt: string;
  rival?: string;
  label: string;
  maxWidth?: number;
  banner?: boolean;
  className?: string;
  /** Result variant (e.g. `save`, `beaten`), see game-data/art/manifest.json. */
  variant?: string;
  /** Scene to use for the raster art when it differs from the SVG `scene` (see `artForResult`). */
  artScene?: Scene;
  /** Force the SVG (gallery comparison). */
  forceSvg?: boolean;
}) {
  const { variant, forceSvg, artScene, ...svg } = props;
  const art = useSceneArt(artScene ?? props.scene, variant);
  if (art && !forceSvg) {
    return (
      <ArtScene
        art={art}
        scene={artScene ?? props.scene}
        shirt={props.shirt}
        rival={props.rival ?? '#1f2937'}
        label={props.label}
        maxWidth={props.maxWidth ?? 460}
        banner={props.banner ?? false}
        className={props.className ?? ''}
      />
    );
  }
  return <SvgIllustration {...svg} />;
}

/** Which scene illustrates a match situation / outcome. */
export function sceneForSituation(situation: string): Scene {
  switch (situation) {
    case 'edge_of_box':
    case 'in_box_chance':
      return 'strike';
    case 'counterattack':
      return 'dribble';
    case 'cross_incoming':
    case 'aerial_duel':
    case 'keeper_cross':
      return 'header';
    case 'penalty':
      return 'penalty';
    case 'pressing_trigger':
    case 'through_ball_defence':
      return 'press';
    case 'attacker_dribbling':
    case 'shot_to_block':
      return 'tackle';
    case 'keeper_shot':
    case 'keeper_one_on_one':
    case 'penalty_against':
      return 'dive';
    case 'keeper_distribution':
      return 'throw';
    default:
      return 'eye';
  }
}

export function sceneForOutcome(outcome: string): Scene | null {
  switch (outcome) {
    case 'goal':
    case 'penalty_won':
      return 'celebrate';
    case 'keeper_save':
      return 'dive';
    case 'ball_won':
    case 'cleared':
      return 'tackle';
    case 'assist_chance':
      return 'strike';
    default:
      return null;
  }
}

/**
 * Result variant of a scene for an outcome (names in game-data/art/manifest.json), or null when
 * the scene has no variant for it.
 */
export function variantForOutcome(scene: Scene, outcome: string): string | null {
  const shot = ['saved', 'blocked', 'wide'].includes(outcome);
  switch (scene) {
    case 'strike':
    case 'header':
      return outcome === 'goal' ? 'goal' : shot ? 'miss' : null;
    case 'penalty':
      return outcome === 'goal' ? 'goal' : outcome === 'saved' ? 'saved' : null;
    case 'dive':
      return outcome === 'keeper_save' ? 'save' : outcome === 'goal_conceded' ? 'beaten' : null;
    case 'tackle':
      if (['ball_won', 'cleared'].includes(outcome)) return 'won';
      return ['lost_ball', 'foul_conceded', 'shot_conceded'].includes(outcome) ? 'lost' : null;
    default:
      return null;
  }
}

/** Raster scene and variant illustrating the result of an intervention, if the scene has one. */
export function artForResult(situation: string, outcome: string): { scene: Scene; variant: string } | null {
  const scene = sceneForSituation(situation);
  const variant = variantForOutcome(scene, outcome);
  return variant ? { scene, variant } : null;
}
