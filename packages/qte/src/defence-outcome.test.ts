import { describe, expect, it } from 'vitest';
import type { DefenceCue, DefenceFinish, OutcomeKind } from '@fl/game-contracts';
import { BEATEN_PX, endingOf, planOf, replayFrame } from './defence-outcome';
import { GOAL } from './defence-gesture';

const finish = (cue: DefenceCue, rest: Partial<DefenceFinish>): DefenceFinish => ({
  cue,
  verdict: 'Play',
  ball_x: 0,
  ball_y: 0,
  gesture_x: null,
  gesture_y: null,
  ...rest,
});
const dist = (a: { x: number; y: number }, b: { x: number; y: number }) => Math.hypot(a.x - b.x, a.y - b.y);

const saveCue: DefenceCue = {
  kind: 'save',
  release_ms: 800,
  flight_ms: 850,
  aim_x: 0.1,
  aim_y: 0.8,
  penalty: false,
};

describe('the staging follows the engine outcome', () => {
  it('maps every engine outcome to one ending', () => {
    const all: OutcomeKind[] = [
      'goal',
      'saved',
      'blocked',
      'wide',
      'assist_chance',
      'kept_possession',
      'lost_ball',
      'corner_won',
      'foul_won',
      'penalty_won',
      'ball_won',
      'no_effect',
      'cleared',
      'foul_conceded',
      'shot_conceded',
      'goal_conceded',
      'keeper_save',
      'penalty_conceded',
    ];
    const ends = Object.fromEntries(all.map((o) => [o, endingOf(o)]));
    expect(ends.keeper_save).toBe('success');
    expect(ends.ball_won).toBe('success');
    expect(ends.foul_conceded).toBe('foul');
    expect(ends.penalty_conceded).toBe('foul');
    expect(ends.goal_conceded).toBe('goal');
    expect(ends.wide).toBe('wide');
    expect(ends.shot_conceded).toBe('failed');
  });

  it('save: a stop ends with the keeper on the ball, at the aimed point', () => {
    const f = finish(saveCue, { ball_x: 0.1, ball_y: 0.8, gesture_x: 0.15, gesture_y: 0.7 });
    const end = replayFrame(1, f, 'keeper_save');
    expect(end.ball).toEqual({ x: GOAL.x + 0.1 * GOAL.w, y: GOAL.y + 0.8 * GOAL.h });
    expect(dist(end.ball, end.me)).toBeLessThan(1);
    expect(end.whistle).toBe(false);
  });

  it('save: a goal ends with the ball at the aimed point and the keeper beaten, even on a close dive', () => {
    for (const [gx, gy] of [
      [0.9, 0.8],
      [0.1, 0.8],
      [0.11, 0.79],
    ] as const) {
      const f = finish(saveCue, { ball_x: 0.1, ball_y: 0.8, gesture_x: gx, gesture_y: gy });
      const end = replayFrame(1, f, 'goal_conceded');
      expect(end.ball).toEqual({ x: GOAL.x + 0.1 * GOAL.w, y: GOAL.y + 0.8 * GOAL.h });
      expect(dist(end.ball, end.me)).toBeGreaterThanOrEqual(BEATEN_PX - 1e-6);
    }
    // The engine played for the character: no dive recorded, he is still beaten.
    const auto = replayFrame(1, finish(saveCue, { ball_x: 0.1, ball_y: 0.8 }), 'goal_conceded');
    expect(dist(auto.ball, auto.me)).toBeGreaterThanOrEqual(BEATEN_PX);
  });

  it('the ball always travels towards the point where the engine puts it', () => {
    const f = finish(saveCue, { ball_x: 0.1, ball_y: 0.8, gesture_x: 0.1, gesture_y: 0.8 });
    const start = replayFrame(0, f, 'goal_conceded').ball;
    const mid = replayFrame(0.35, f, 'goal_conceded').ball;
    const end = replayFrame(1, f, 'goal_conceded').ball;
    expect(dist(mid, end)).toBeLessThan(dist(start, end));
  });

  it('a foul blows the whistle, a clean result does not', () => {
    const cue: DefenceCue = { kind: 'tackle', exposed_ms: 1000, attacker_side: 1, sliding: false };
    const f = finish(cue, { gesture_x: 1, verdict: 'Foul' });
    expect(replayFrame(1, f, 'foul_conceded').whistle).toBe(true);
    expect(replayFrame(1, f, 'penalty_conceded').whistle).toBe(true);
    expect(replayFrame(1, f, 'ball_won').whistle).toBe(false);
  });

  it('tackle: won ball at the defender, lost ball pushed past him', () => {
    const cue: DefenceCue = { kind: 'tackle', exposed_ms: 1000, attacker_side: 1, sliding: false };
    const f = finish(cue, { gesture_x: 1 });
    const won = replayFrame(1, f, 'ball_won');
    expect(dist(won.ball, won.me)).toBeLessThan(1);
    const lost = replayFrame(1, f, 'shot_conceded');
    expect(dist(lost.ball, lost.me)).toBeGreaterThan(40);
  });

  it('interception, aerial, rush-out and distribution end where the outcome says', () => {
    const inter: DefenceCue = {
      kind: 'intercept',
      pass_ms: 700,
      cross_ms: 1300,
      lane: 0.7,
      start: 0.5,
      speed: 0.6,
      reach: 0.08,
    };
    const a = replayFrame(1, finish(inter, { ball_x: 0.7, gesture_x: 0.68 }), 'ball_won');
    expect(dist(a.ball, a.me)).toBeLessThan(1);
    const b = replayFrame(1, finish(inter, { ball_x: 0.7, gesture_x: 0.2 }), 'shot_conceded');
    expect(dist(b.ball, b.me)).toBeGreaterThan(100);

    const air: DefenceCue = {
      kind: 'aerial',
      start: 0.5,
      landing: 0.3,
      peak_ms: 1100,
      attacker_at: 0.38,
      speed: 0.5,
    };
    const cleared = replayFrame(1, finish(air, { ball_x: 0.3, gesture_x: 0.3 }), 'cleared');
    const beaten = replayFrame(1, finish(air, { ball_x: 0.3, gesture_x: 0.3 }), 'shot_conceded');
    expect(dist(cleared.ball, beaten.ball)).toBeGreaterThan(50);

    const rush: DefenceCue = {
      kind: 'rush_out',
      attacker_x: 0.4,
      touch_ms: 1100,
      depth: 0.4,
      speed: 1,
      assist: false,
    };
    const stop = replayFrame(1, finish(rush, { ball_x: 0.4, gesture_x: 0.2 }), 'keeper_save');
    expect(dist(stop.ball, stop.me)).toBeLessThan(1);
    const goal = replayFrame(1, finish(rush, { ball_x: 0.4, gesture_x: 0.2 }), 'goal_conceded');
    const wide = replayFrame(1, finish(rush, { ball_x: 0.4, gesture_x: 0.2 }), 'wide');
    expect(dist(goal.ball, wide.ball)).toBeGreaterThan(30);

    const give: DefenceCue = {
      kind: 'distribution',
      throw: false,
      targets: [{ x: 0, distance: 0.5, marked: false }],
    };
    const kept = replayFrame(1, finish(give, { ball_x: 0, ball_y: 0.5, gesture_x: 0 }), 'kept_possession');
    const lost = replayFrame(1, finish(give, { ball_x: 0, ball_y: 0.5, gesture_x: 0 }), 'lost_ball');
    expect(dist(kept.ball, lost.ball)).toBeGreaterThan(10);
    expect(planOf(finish(give, { ball_x: 0, ball_y: 0.5 }), 'success').ball[1]).toEqual(kept.ball);
  });
});
