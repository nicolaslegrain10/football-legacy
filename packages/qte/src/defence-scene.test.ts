// DefenceScene input and life cycle (FOO-13), with a recording fake of Phaser:
// one finger owns the gesture, a finger lifted outside the canvas ends it, and
// the background freezes the clock and cancels a press without submitting.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { QteInput, QteSpec } from '@fl/game-contracts';

type P = { x: number; y: number; id: number; wasTouch: boolean };

const fake = vi.hoisted(() => {
  const state = {
    handlers: {} as Record<string, (p: P) => void>,
    gameEvents: {} as Record<string, (() => void)[]>,
    delayed: [] as (() => void)[],
  };
  // Every drawing call is a no-op that chains.
  const graphics = (): unknown =>
    new Proxy(
      {},
      {
        get: () => () => graphics(),
      },
    );
  class Scene {
    add = { graphics };
    input = {
      on: (name: string, cb: (p: P) => void) => {
        state.handlers[name] = cb;
      },
    };
    events = { once: () => undefined };
    time = {
      delayedCall: (_ms: number, cb: () => void) => {
        state.delayed.push(cb);
      },
    };
    game = {
      canvas: undefined,
      events: {
        on: (name: string, cb: () => void, ctx?: unknown) => {
          (state.gameEvents[name] ??= []).push(() => cb.call(ctx));
        },
        off: (name: string) => {
          state.gameEvents[name] = [];
        },
      },
    };
  }
  return { state, Scene };
});

vi.mock('phaser', () => ({
  default: {
    Scene: fake.Scene,
    Core: { Events: { HIDDEN: 'hidden', VISIBLE: 'visible', BLUR: 'blur' } },
  },
}));

import { DefenceScene } from './defence-scene';

const spec = (defence: QteSpec['defence']): QteSpec => ({
  kind: (defence as { kind: QteSpec['kind'] }).kind,
  difficulty: 0.4,
  window_ms: 90,
  duration_ms: 3000,
  sequence: [],
  target_power: 0.6,
  drift: 0,
  untimed: false,
  charge_ms: 0,
  cue: null,
  defence,
});

const distribution = spec({
  kind: 'distribution',
  throw: false,
  targets: [
    { x: 0.3, distance: 0.4, marked: false },
    { x: 0.7, distance: 0.6, marked: false },
  ],
});
const aerial = spec({
  kind: 'aerial',
  start: 0.5,
  landing: 0.5,
  peak_ms: 1200,
  attacker_at: 0.8,
  speed: 0.4,
});
const rushOut = spec({
  kind: 'rush_out',
  attacker_x: 0.5,
  touch_ms: 1500,
  depth: 0.5,
  speed: 0.4,
  assist: false,
});

beforeEach(() => {
  fake.state.handlers = {};
  fake.state.gameEvents = {};
  fake.state.delayed.length = 0;
  vi.stubGlobal('window', { addEventListener: () => undefined, removeEventListener: () => undefined });
});
afterEach(() => vi.unstubAllGlobals());

function mount(s: QteSpec) {
  const sent: QteInput[] = [];
  const scene = new DefenceScene({ spec: s, accent: '#1e3a8a', onDone: (i) => sent.push(i) });
  (scene as unknown as { create: () => void }).create();
  return { scene, sent };
}
const frames = (scene: DefenceScene, n: number, dt = 16) => {
  for (let i = 0; i < n; i++) scene.update(0, dt);
};
const flush = () => {
  const calls = [...fake.state.delayed];
  fake.state.delayed.length = 0;
  calls.forEach((c) => c());
};
const ptr = (name: string, id: number, x = 300, y = 150, wasTouch = true) =>
  fake.state.handlers[name]!({ x, y, id, wasTouch });
const emit = (name: string) => fake.state.gameEvents[name]?.forEach((f) => f());

describe('DefenceScene touch input', () => {
  it('a second finger neither starts, moves nor ends the gesture', () => {
    const { scene, sent } = mount(aerial);
    ptr('pointerdown', 1, 100, 150);
    frames(scene, 5);
    ptr('pointerdown', 2, 500, 150);
    ptr('pointermove', 2, 500, 150);
    frames(scene, 2);
    // The defender stays under the first finger, not under the second.
    expect((scene as unknown as { gesture: { pointer: { x: number } } }).gesture.pointer.x).toBe(100);
    ptr('pointerup', 2, 500, 150);
    frames(scene, 2);
    flush();
    expect(sent).toEqual([]);
    ptr('pointerup', 1, 100, 150);
    frames(scene, 2);
    flush();
    expect(sent.map((i) => i.kind)).toEqual(['aerial']);
  });

  it('a mouse hover without a press still moves the pointer', () => {
    const { scene } = mount(aerial);
    ptr('pointermove', 0, 220, 150, false);
    expect((scene as unknown as { gesture: { pointer: { x: number } } }).gesture.pointer.x).toBe(220);
  });

  it('a finger lifted outside the canvas still ends the gesture', () => {
    const { scene, sent } = mount(aerial);
    ptr('pointerdown', 1);
    frames(scene, 5);
    ptr('pointerupoutside', 1);
    frames(scene, 2);
    flush();
    expect(sent.map((i) => i.kind)).toEqual(['aerial']);
  });
});

describe('DefenceScene life cycle', () => {
  it('the background freezes the clock: nothing resolves by timeout', () => {
    const { scene, sent } = mount(rushOut);
    ptr('pointerdown', 1);
    frames(scene, 5);
    emit('hidden');
    frames(scene, 600); // far beyond the deadline
    flush();
    expect(sent).toEqual([]);
    ptr('pointerup', 1); // the old finger is forgotten: no jump
    frames(scene, 2);
    flush();
    expect(sent).toEqual([]);
    emit('visible');
    frames(scene, 5);
    flush();
    expect(sent).toEqual([]);
  });

  it.each([
    ['aerial', aerial],
    ['rush_out', rushOut],
  ])('%s: a held finger is cancelled by the background, not submitted', (_n, s) => {
    const { scene, sent } = mount(s);
    ptr('pointerdown', 1);
    frames(scene, 5);
    emit('hidden');
    ptr('pointerup', 1);
    emit('visible');
    frames(scene, 5);
    flush();
    expect(sent).toEqual([]);
    // Playable again from scratch.
    ptr('pointerdown', 2);
    frames(scene, 3);
    ptr('pointerup', 2);
    frames(scene, 2);
    flush();
    expect(sent.map((i) => i.kind)).toEqual([s.kind]);
  });

  it('distribution: a charge started before the background does not leak into the next tap', () => {
    const { scene, sent } = mount(distribution);
    ptr('pointerdown', 1);
    frames(scene, 40); // 640 ms of charge
    emit('hidden');
    emit('visible');
    ptr('pointerdown', 2);
    frames(scene, 5); // 80 ms
    ptr('pointerup', 2);
    frames(scene, 2);
    flush();
    expect(sent).toHaveLength(1);
    const input = sent[0] as { kind: string; power: number };
    expect(input.kind).toBe('distribution');
    // 80 ms of charge on a 1.2 s ramp, not the 640 ms of the interrupted press.
    expect(input.power).toBeCloseTo(0.067, 2);
  });
});
