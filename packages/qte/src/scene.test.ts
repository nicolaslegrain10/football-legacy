// Scene tests with a recording fake of Phaser: they check what the scene
// draws and what it sends, frame by frame, without a browser.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { QteInput, QteSpec } from '@fl/game-contracts';

type Op = {
  fn: string;
  args: number[];
  fill: number;
  stroke: number;
  width: number;
  frame: number;
};

const fake = vi.hoisted(() => {
  const state = {
    ops: [] as Op[],
    frame: 0,
    delayed: [] as { ms: number; cb: () => void }[],
    handlers: {} as Record<string, (p: { x: number; y: number; id?: number }) => void>,
    /** App life-cycle events (HIDDEN, VISIBLE, BLUR) of the fake Phaser game. */
    gameEvents: {} as Record<string, (() => void)[]>,
  };
  class Graphics {
    fill = 0;
    stroke = 0;
    width = 0;
    private rec(fn: string, args: number[]) {
      state.ops.push({
        fn,
        args,
        fill: this.fill,
        stroke: this.stroke,
        width: this.width,
        frame: state.frame,
      });
      return this;
    }
    clear() {
      return this;
    }
    fillStyle(c: number) {
      this.fill = c;
      return this;
    }
    lineStyle(w: number, c: number) {
      this.width = w;
      this.stroke = c;
      return this;
    }
  }
  for (const fn of [
    'fillRect',
    'fillCircle',
    'fillEllipse',
    'fillTriangle',
    'fillRoundedRect',
    'strokeRect',
    'strokeCircle',
    'strokeTriangle',
    'strokeRoundedRect',
    'lineBetween',
  ]) {
    (Graphics.prototype as unknown as Record<string, unknown>)[fn] = function (
      this: { rec: (f: string, a: number[]) => unknown },
      ...args: number[]
    ) {
      return this.rec(fn, args);
    };
  }
  class Scene {
    add = { graphics: () => new Graphics() };
    input = {
      on: (name: string, cb: (p: { x: number; y: number; id?: number }) => void) => {
        state.handlers[name] = cb;
      },
    };
    game = {
      events: {
        // Like Phaser's emitter: the third argument is the callback's `this`.
        on: (name: string, cb: () => void, ctx?: unknown) => {
          (state.gameEvents[name] ??= []).push(() => cb.call(ctx));
        },
        off: (name: string) => {
          state.gameEvents[name] = [];
        },
      },
    };
    events = { once: () => undefined };
    time = {
      delayedCall: (ms: number, cb: () => void) => {
        state.delayed.push({ ms, cb });
      },
    };
  }
  return { state, Scene };
});

vi.mock('phaser', () => ({
  default: {
    Scene: fake.Scene,
    Game: class {},
    AUTO: 0,
    Scale: { FIT: 0, CENTER_BOTH: 0 },
    Core: { Events: { HIDDEN: 'hidden', VISIBLE: 'visible', BLUR: 'blur' } },
  },
}));

import { QteScene } from './scene';

const CHALK = 0xf1efe6;
const PITCH = 0x1d3a2f;
const GOOD = 0x9fe2a8;
const BAD = 0xff8c7a;
const CLUB = '#1e3a8a'; // one of the 21 club colours under 3:1 on the pitch
const CLUB_HEX = 0x1e3a8a;

const base: QteSpec = {
  kind: 'dribble',
  difficulty: 0.4,
  window_ms: 350,
  duration_ms: 2200,
  sequence: [],
  target_power: 0.6,
  drift: 0.2,
  untimed: false,
  charge_ms: 0,
  cue: { kind: 'dribble', defender_side: 1, commit_ms: 900, weak_side: 0 },
  defence: null,
};

const passCue = {
  kind: 'pass',
  mate_from: 0.1,
  mate_speed: 0.2,
  interceptor: 0.5,
  interceptor_reach: 0.1,
  weak_foot: false,
  tolerance: 0.2,
  through_power: 0.7,
  charge_ms: 1400,
  flight_fast_ms: 400,
  flight_slow_ms: 1100,
} as const;

const controlCue = {
  kind: 'control',
  ball_height: 0.6,
  ball_pace: 0.7,
  arrival_ms: 1200,
  pressure_side: -1,
  weak_foot: false,
  cushion_full_ms: 700,
} as const;

const passSpec: QteSpec = { ...base, kind: 'pass', window_ms: 200, cue: passCue };
const controlSpec: QteSpec = { ...base, kind: 'control', window_ms: 150, cue: controlCue };

type Listener = (e: { code: string; repeat: boolean; preventDefault: () => void }) => void;
let listeners: Record<string, Listener> = {};

beforeEach(() => {
  fake.state.ops.length = 0;
  fake.state.frame = 0;
  fake.state.delayed.length = 0;
  fake.state.handlers = {};
  fake.state.gameEvents = {};
  listeners = {};
  vi.stubGlobal('window', {
    addEventListener: (name: string, cb: Listener) => {
      listeners[name] = cb;
    },
    removeEventListener: () => undefined,
  });
});
afterEach(() => vi.unstubAllGlobals());

function mount(spec: QteSpec, extra: { accent?: string; stateTarget?: HTMLElement } = {}) {
  const sent: QteInput[] = [];
  const scene = new QteScene({
    spec,
    onDone: (i) => sent.push(i),
    accent: extra.accent ?? CLUB,
    stateTarget: extra.stateTarget,
  });
  (scene as unknown as { create: () => void }).create();
  return { scene, sent };
}

function frames(scene: QteScene, count: number, dt = 16) {
  for (let i = 0; i < count; i++) {
    fake.state.frame += 1;
    scene.update(0, dt);
  }
}

const key = (name: 'keydown' | 'keyup', code: string) =>
  listeners[name]!({ code, repeat: false, preventDefault: () => undefined });

const opsAt = (frame: number, fn: string) => fake.state.ops.filter((o) => o.frame === frame && o.fn === fn);

/** The protagonist: the disc filled in the club colour. */
const club = (frame: number) => opsAt(frame, 'fillCircle').find((o) => o.fill === CLUB_HEX)!;
/** The ball: the small chalk disc. */
const ball = (frame: number) => opsAt(frame, 'fillCircle').find((o) => o.fill === CHALK && o.args[2] === 7)!;

function flush() {
  const calls = [...fake.state.delayed];
  fake.state.delayed.length = 0;
  for (const c of calls) c.cb();
}

describe('feedback after the gesture (FOO-7 review #1)', () => {
  it('the dribbler and the ball keep moving after the escape', () => {
    const { scene, sent } = mount(base);
    frames(scene, 10);
    key('keydown', 'ArrowUp');
    frames(scene, 1);
    const start = { p: club(fake.state.frame), b: ball(fake.state.frame) };
    frames(scene, 40); // 640 ms: the escape lasts 400 ms
    const end = { p: club(fake.state.frame), b: ball(fake.state.frame) };
    expect(end.p.args[0]! - start.p.args[0]!).toBeGreaterThan(120);
    expect(start.p.args[1]! - end.p.args[1]!).toBeGreaterThan(50); // up
    expect(end.b.args[0]! - start.b.args[0]!).toBeGreaterThan(120);
    // The result is shown long enough for the whole escape to play.
    const wait = fake.state.delayed[0]!.ms;
    expect(wait).toBeGreaterThanOrEqual(400);
    flush();
    expect(sent).toHaveLength(1);
  });

  it('the passed ball leaves the passer and reaches the aimed point', () => {
    const { scene } = mount(passSpec);
    frames(scene, 5);
    key('keydown', 'Space');
    frames(scene, 30);
    key('keyup', 'Space');
    frames(scene, 1);
    const released = ball(fake.state.frame);
    frames(scene, 80);
    const later = ball(fake.state.frame);
    expect(later.args[0]! - released.args[0]!).toBeGreaterThan(100);
    expect(released.args[1]! - later.args[1]!).toBeGreaterThan(100);
    expect(fake.state.delayed[0]!.ms).toBeGreaterThanOrEqual(400 + 250);
  });

  it('in slow (untimed) mode the whole flight is still shown', () => {
    const slow = { ...passSpec, untimed: true };
    const { scene } = mount(slow);
    frames(scene, 5);
    key('keydown', 'Space');
    frames(scene, 20);
    key('keyup', 'Space');
    const wait = fake.state.delayed[0]!.ms;
    // Flight is 400..1100 engine ms, played 2.5x slower: never cut at 1200 ms.
    expect(wait).toBeGreaterThan(1200);
    expect(wait).toBeGreaterThanOrEqual(400 * 2.5 + 250);
    frames(scene, Math.ceil(wait / 16));
    const last = ball(fake.state.frame);
    const aimX = 90 + 0.6 * (600 - 90); // default aim 0.6 on the run line
    expect(last.args[0]).toBeCloseTo(aimX, 0);
  });

  it('the teammate keeps running while the ball flies', () => {
    const { scene } = mount(passSpec);
    frames(scene, 5);
    key('keydown', 'Space');
    frames(scene, 10);
    key('keyup', 'Space');
    frames(scene, 1);
    const mate = (f: number) => opsAt(f, 'fillCircle').find((o) => o.fill === 0x7fc8f8)!;
    const a = mate(fake.state.frame);
    frames(scene, 30);
    expect(mate(fake.state.frame).args[0]!).toBeGreaterThan(a.args[0]!);
  });
});

describe('the scene shows geometry, not engine verdicts (review #4)', () => {
  it('the escape line is the same whichever side is chosen', () => {
    const lineColors = (code: string) => {
      fake.state.ops.length = 0;
      const { scene } = mount(base);
      frames(scene, 70); // the defender has committed down (side 1)
      key('keydown', code);
      frames(scene, 30);
      return new Set(
        fake.state.ops
          .filter((o) => o.fn === 'lineBetween' && o.args[0] === 220 && o.args[1] === 150)
          .map((o) => o.stroke),
      );
    };
    const good = lineColors('ArrowUp');
    const bad = lineColors('ArrowDown');
    expect([...good]).toEqual([...bad]);
    expect(good.has(GOOD)).toBe(false);
    expect(good.has(BAD)).toBe(false);
  });

  it('the pass flight comes from the cue, not from a copied formula', () => {
    const slowCue = { ...passCue, flight_fast_ms: 800, flight_slow_ms: 2000 };
    const { scene } = mount({ ...passSpec, cue: slowCue });
    frames(scene, 5);
    key('keydown', 'Space');
    frames(scene, 20);
    key('keyup', 'Space');
    expect(fake.state.delayed[0]!.ms).toBeGreaterThanOrEqual(800 + 250);
  });
});

describe('pointer (review #7)', () => {
  const pointer = (name: string, y: number) => fake.state.handlers[name]!({ x: 300, y });

  it('hovering never picks a side at the control', () => {
    const { scene, sent } = mount(controlSpec);
    pointer('pointermove', 5); // far above the receiver
    frames(scene, 70);
    key('keydown', 'Space');
    frames(scene, 20);
    key('keyup', 'Space');
    flush();
    expect(sent[0]).toMatchObject({ kind: 'control', turn: 0 });
  });

  it('a click away from the neutral band orients the touch; near the player it shields', () => {
    for (const [y, turn] of [
      [20, -1],
      [290, 1],
      [175, 0],
    ] as const) {
      fake.state.delayed.length = 0;
      const { scene, sent } = mount(controlSpec);
      frames(scene, 70);
      pointer('pointerdown', y);
      frames(scene, 20);
      fake.state.handlers['pointerup']!({ x: 300, y });
      flush();
      expect(sent[0], `y=${y}`).toMatchObject({ kind: 'control', turn });
    }
  });

  it('a hover over the dribbler does not start the dribble, a click above it does', () => {
    const { scene, sent } = mount(base);
    pointer('pointermove', 10);
    frames(scene, 40);
    key('keydown', 'Space'); // action key without a used mouse: no side
    frames(scene, 5);
    expect(fake.state.delayed).toHaveLength(0);
    pointer('pointerdown', 10);
    flush();
    expect(sent[0]).toMatchObject({ kind: 'dribble', side: -1 });
  });
});

describe('mouse and keyboard (FOO-7 review 2, #6)', () => {
  const pointer = (name: string, y: number) => fake.state.handlers[name]!({ x: 300, y });
  const controlTurn = (play: (scene: QteScene) => void) => {
    const { scene, sent } = mount(controlSpec);
    frames(scene, 70);
    play(scene);
    flush();
    return sent[0];
  };

  it('a hover while the touch is held does not orient it', () => {
    const sentInput = controlTurn((scene) => {
      key('keydown', 'Space');
      frames(scene, 5);
      pointer('pointermove', 5); // far above the receiver, no click
      frames(scene, 5);
      key('keyup', 'Space');
    });
    expect(sentInput).toMatchObject({ kind: 'control', turn: 0 });
  });

  it('after a click, a key press hands the orientation back to the keyboard', () => {
    const sentInput = controlTurn((scene) => {
      pointer('pointerdown', 20); // click above: would orient to -1
      frames(scene, 5);
      key('keydown', 'ArrowLeft'); // any control key: the keyboard takes over
      frames(scene, 5);
      fake.state.handlers['pointerup']!({ x: 300, y: 20 });
    });
    expect(sentInput).toMatchObject({ kind: 'control', turn: 0 });
  });

  it('without a key press, the same click does orient the touch', () => {
    const sentInput = controlTurn((scene) => {
      pointer('pointerdown', 20);
      frames(scene, 10);
      fake.state.handlers['pointerup']!({ x: 300, y: 20 });
    });
    expect(sentInput).toMatchObject({ kind: 'control', turn: -1 });
  });
});

describe('the cue parameters are wired, whatever their value (FOO-7 review 2, #8)', () => {
  it('draws the through-pace line where the cue puts it', () => {
    const dashesAt = (y: number) => {
      const { scene } = mount({ ...passSpec, cue: { ...passCue, through_power: 0.45 } });
      frames(scene, 2);
      return opsAt(fake.state.frame, 'lineBetween').filter((o) => o.args[1] === y && o.args[3] === y).length;
    };
    expect(dashesAt(270 - 0.45 * 120)).toBeGreaterThanOrEqual(3);
    expect(dashesAt(270 - 0.7 * 120)).toBe(0);
  });

  it('the pace sent follows the cue charge time', () => {
    const power = (charge_ms: number) => {
      fake.state.ops.length = 0;
      const { scene, sent } = mount({ ...passSpec, cue: { ...passCue, charge_ms } });
      frames(scene, 5);
      key('keydown', 'Space');
      frames(scene, 25); // about 400 ms held
      key('keyup', 'Space');
      flush();
      return (sent[0] as { power: number }).power;
    };
    expect(power(800)).toBeCloseTo(0.5, 1); // half-way up a 800 ms charge
    expect(power(1600)).toBeCloseTo(0.25, 1);
    expect(power(800)).toBeGreaterThan(power(1400) + 0.1);
  });

  it('the cushion sent follows the cue full-cushion time', () => {
    const cushion = (cushion_full_ms: number) => {
      const { scene, sent } = mount({ ...controlSpec, cue: { ...controlCue, cushion_full_ms } });
      frames(scene, 70);
      key('keydown', 'Space');
      frames(scene, 11); // about 175 ms held
      key('keyup', 'Space');
      flush();
      return (sent[0] as { cushion: number }).cushion;
    };
    expect(cushion(350)).toBeCloseTo(0.5, 1);
    expect(cushion(1400)).toBeCloseTo(0.125, 1);
    expect(cushion(350)).toBeGreaterThan(cushion(700) + 0.1);
  });
});

describe('visibility of the club colour (review #6)', () => {
  const twinOf = (o: Op, ops: Op[]) =>
    ops.some((c) => {
      if (c.frame !== o.frame || c.stroke !== CHALK) return false;
      const same = JSON.stringify(c.args) === JSON.stringify(o.args);
      if (o.fn === 'fillCircle') return c.fn === 'strokeCircle' && same;
      if (o.fn === 'fillRect') return c.fn === 'strokeRect' && same;
      // A stroked accent mark has a chalk underlay of the same geometry, at least as wide.
      return c.fn === o.fn && same && c.width >= o.width;
    });

  it('every club-coloured mark has a chalk outline of the same shape', () => {
    const cases: QteSpec[] = [base, passSpec, controlSpec];
    for (const spec of cases) {
      fake.state.ops.length = 0;
      const { scene } = mount(spec);
      frames(scene, 40);
      if (spec.kind !== 'dribble') {
        key('keydown', 'Space');
        frames(scene, 25);
      }
      const last = fake.state.frame;
      const ops = fake.state.ops.filter((o) => o.frame === last);
      const marks = ops.filter(
        (o) =>
          (o.fn.startsWith('fill') && o.fill === CLUB_HEX) ||
          (o.fn.startsWith('stroke') || o.fn === 'lineBetween' ? o.stroke === CLUB_HEX : false),
      );
      expect(marks.length, spec.kind).toBeGreaterThan(0);
      for (const m of marks) expect(twinOf(m, ops), `${spec.kind}: ${m.fn} ${m.args}`).toBe(true);
    }
  });

  it('chalk keeps at least 3:1 against the pitch', () => {
    const lum = (c: number) => {
      const ch = [(c >> 16) & 255, (c >> 8) & 255, c & 255].map((v) => {
        const x = v / 255;
        return x <= 0.03928 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4;
      });
      return 0.2126 * ch[0]! + 0.7152 * ch[1]! + 0.0722 * ch[2]!;
    };
    const [a, b] = [lum(CHALK), lum(PITCH)];
    expect((a + 0.05) / (b + 0.05)).toBeGreaterThanOrEqual(3);
  });
});

describe('what the cue says is drawn (reviews #5, #11, #12)', () => {
  it('the green zone is the engine tolerance, narrower on the weaker foot', () => {
    const height = (tolerance: number) => {
      fake.state.ops.length = 0;
      const { scene } = mount({ ...passSpec, cue: { ...passCue, tolerance } });
      frames(scene, 2);
      return opsAt(fake.state.frame, 'fillRect').find((o) => o.fill === GOOD)!.args[3]!;
    };
    expect(height(0.2)).toBeCloseTo(0.4 * 120, 5);
    expect(height(0.16)).toBeCloseTo(0.32 * 120, 5);
  });

  it('marks the pace above which a pass goes through the interceptor', () => {
    const { scene } = mount(passSpec);
    frames(scene, 2);
    const y = 270 - 0.7 * 120;
    const dashes = opsAt(fake.state.frame, 'lineBetween').filter((o) => o.args[1] === y && o.args[3] === y);
    expect(dashes.length).toBeGreaterThanOrEqual(3);
  });

  it('shows the weaker foot with a filled marker, never without', () => {
    const triangles = (spec: QteSpec) => {
      fake.state.ops.length = 0;
      const { scene } = mount(spec);
      frames(scene, 2);
      return opsAt(fake.state.frame, 'fillTriangle').filter((o) => o.fill === CHALK).length;
    };
    const dribble = (weak_side: number) =>
      triangles({ ...base, cue: { kind: 'dribble', defender_side: 1, commit_ms: 900, weak_side } });
    expect(dribble(0)).toBe(0);
    expect(dribble(1)).toBe(1);
    expect(dribble(-1)).toBe(1);
    // Pass and control: a filled square, not a triangle that could read as "up".
    const squares = (spec: QteSpec) => {
      fake.state.ops.length = 0;
      const { scene } = mount(spec);
      frames(scene, 2);
      return opsAt(fake.state.frame, 'fillRect').filter(
        (o) => o.fill === CHALK && o.args[2] === 14 && o.args[3] === 14,
      ).length;
    };
    const weakPass = { ...passSpec, cue: { ...passCue, weak_foot: true } };
    const weakControl = { ...controlSpec, cue: { ...controlCue, weak_foot: true } };
    expect(squares(weakPass)).toBe(1);
    expect(squares(passSpec)).toBe(0);
    expect(squares(weakControl)).toBe(1);
    expect(squares(controlSpec)).toBe(0);
    expect(triangles(weakPass)).toBe(0);
    expect(triangles(weakControl)).toBe(0);
  });

  it('the danger zones carry a pattern, not only a colour', () => {
    const { scene } = mount(passSpec);
    frames(scene, 2);
    const hatching = opsAt(fake.state.frame, 'lineBetween').filter(
      (o) => o.stroke === CHALK && o.width === 1,
    );
    expect(hatching.length).toBeGreaterThan(3);
  });
});

describe('inconsistent specs never soft-lock (review #13)', () => {
  it('a gesture QTE without its cue ends with auto', () => {
    const { scene, sent } = mount({ ...controlSpec, cue: null });
    frames(scene, 2);
    flush();
    expect(sent).toEqual([{ kind: 'auto' }]);
  });
  it('a cue of another kind ends with auto too', () => {
    const { scene, sent } = mount({ ...controlSpec, cue: passCue });
    frames(scene, 2);
    flush();
    expect(sent).toEqual([{ kind: 'auto' }]);
  });
});

describe('published scene state (read by the E2E tests)', () => {
  it('flags the cue moment, the phase and the ball position', () => {
    const target = { dataset: {} as Record<string, string> } as unknown as HTMLElement;
    const { scene } = mount(base, { stateTarget: target });
    frames(scene, 10);
    expect(target.dataset['phase']).toBe('playing');
    expect(target.dataset['cueReady']).toBe('false'); // the defender has not committed yet
    frames(scene, 60); // 970 ms > commit_ms 900
    expect(target.dataset['cueReady']).toBe('true');
    expect(Number(target.dataset['ballX'])).toBe(240);
    key('keydown', 'ArrowUp');
    frames(scene, 1);
    expect(target.dataset['phase']).toBe('done');
    frames(scene, 30);
    expect(Number(target.dataset['ballX'])).toBeGreaterThan(300);
  });
});

describe('touch input and life cycle (FOO-13)', () => {
  const powerSpec: QteSpec = { ...base, kind: 'power', duration_ms: 1500, cue: null, sequence: [] };
  const pointer = (name: string, id: number, x = 300, y = 150) => fake.state.handlers[name]!({ x, y, id });
  const emit = (name: string) => fake.state.gameEvents[name]?.forEach((f) => f());

  it('the first finger owns the gesture: a second finger neither starts nor ends it', () => {
    const { scene, sent } = mount(powerSpec);
    pointer('pointerdown', 1);
    frames(scene, 20);
    pointer('pointerdown', 2);
    pointer('pointerup', 2);
    frames(scene, 2);
    flush();
    expect(sent).toEqual([]);
    pointer('pointerup', 1);
    frames(scene, 2);
    flush();
    expect(sent.map((i) => i.kind)).toEqual(['power']);
  });

  it('a second finger never moves the aim of the first', () => {
    const direction: QteSpec = {
      ...base,
      kind: 'strike',
      duration_ms: 3200,
      charge_ms: 1000,
      cue: null,
      drift: 0,
    };
    const play = (withSecondFinger: boolean) => {
      const { scene, sent } = mount(direction);
      pointer('pointerdown', 1, 200, 100);
      frames(scene, 5);
      if (withSecondFinger) {
        pointer('pointerdown', 2, 450, 200);
        pointer('pointermove', 2, 450, 200);
        frames(scene, 2);
      }
      pointer('pointerup', 1, 200, 100);
      frames(scene, 2);
      flush();
      return sent;
    };
    const alone = play(false);
    expect(alone).toHaveLength(1);
    // Same aim (the extra frames only change the charge).
    const aim = ({ aim_x, aim_y }: { aim_x: number; aim_y: number }) => ({ aim_x, aim_y });
    expect(aim(play(true)[0] as never)).toEqual(aim(alone[0] as never));
  });

  it('a mouse hover without a press still aims', () => {
    const direction: QteSpec = {
      ...base,
      kind: 'strike',
      duration_ms: 3200,
      charge_ms: 1000,
      cue: null,
      drift: 0,
    };
    const { scene, sent } = mount(direction);
    pointer('pointermove', 0, 200, 100);
    frames(scene, 2);
    key('keydown', 'Space');
    key('keyup', 'Space');
    frames(scene, 2);
    flush();
    const hover = sent[0];
    const b = mount(direction);
    pointer('pointermove', 0, 450, 200);
    frames(b.scene, 2);
    key('keydown', 'Space');
    key('keyup', 'Space');
    frames(b.scene, 2);
    flush();
    expect(b.sent[0]).not.toEqual(hover);
  });

  it('a finger lifted outside the canvas still ends the hold', () => {
    const { scene, sent } = mount(powerSpec);
    pointer('pointerdown', 1);
    frames(scene, 20);
    pointer('pointerupoutside', 1);
    frames(scene, 2);
    flush();
    expect(sent.map((i) => i.kind)).toEqual(['power']);
  });

  it('a quick swipe is an arrow in a sequence QTE, and only there', () => {
    const seq: QteSpec = { ...base, kind: 'sequence', duration_ms: 6000, cue: null, sequence: ['right'] };
    const a = mount(seq);
    pointer('pointerdown', 1, 300, 150);
    frames(a.scene, 3);
    pointer('pointerup', 1, 420, 150);
    frames(a.scene, 2);
    flush();
    expect(a.sent[0]).toMatchObject({ kind: 'sequence', correct: 1, total: 1 });
    // A stroke on a pointer-aimed QTE is only an aim, never an arrow.
    const b = mount(powerSpec);
    pointer('pointerdown', 1, 300, 150);
    frames(b.scene, 3);
    pointer('pointerup', 1, 420, 150);
    frames(b.scene, 2);
    flush();
    expect(b.sent.map((i) => i.kind)).toEqual(['power']);
  });

  it('the background freezes the clock and drops the held press', () => {
    const { scene, sent } = mount(powerSpec);
    pointer('pointerdown', 1);
    frames(scene, 10);
    emit('hidden');
    // Far beyond the QTE timeout (2.5 x 1500 ms): nothing may resolve.
    frames(scene, 400);
    flush();
    expect(sent).toEqual([]);
    pointer('pointerup', 1);
    frames(scene, 2);
    flush();
    expect(sent).toEqual([]);
    emit('visible');
    frames(scene, 20);
    flush();
    expect(sent).toEqual([]);
    // Back in the foreground the QTE plays normally from where it was.
    pointer('pointerdown', 3);
    frames(scene, 10);
    pointer('pointerup', 3);
    frames(scene, 2);
    flush();
    expect(sent.map((i) => i.kind)).toEqual(['power']);
  });
});
