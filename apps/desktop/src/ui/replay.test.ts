import { describe, expect, it } from 'vitest';
import type { MatchEvent, MatchView, ReplaySpeed } from '@fl/game-contracts';
import { GOAL_PAUSE_MS, REPLAY_BUDGET_MS, countUpTo, planReplay, scoreAt } from './replay';

const ev = (
  minute: number,
  kind: MatchEvent['kind'] = 'corner',
  side: 'home' | 'away' = 'home',
): MatchEvent => ({
  minute,
  side,
  kind,
  player: null,
  secondary: null,
  xg: null,
  by_protagonist: false,
});

// 18 minutes (23 -> 41), 9 new events, two goals.
const OLD = [ev(5), ev(12)];
const NEW = [
  ev(24),
  ev(26, 'shot_wide'),
  ev(29, 'goal', 'home'),
  ev(29, 'corner', 'away'),
  ev(33, 'foul'),
  ev(36, 'goal', 'away'),
  ev(38, 'shot_saved'),
  ev(40, 'big_chance'),
  ev(41, 'yellow_card'),
];
const FEED = [...OLD, ...NEW];

/** Summed delays of a plan, in ms. */
const planDuration = (steps: readonly { delay: number }[]) => steps.reduce((t, x) => t + x.delay, 0);

describe('planReplay', () => {
  const from = { count: OLD.length, minute: 23 };
  const to = { count: FEED.length, minute: 41 };

  it('moves the clock minute by minute up to the intervention', () => {
    const steps = planReplay(from, to, FEED, 'normal');
    const minutes = [...new Set(steps.map((s) => s.shown.minute))];
    expect(minutes).toEqual(Array.from({ length: 18 }, (_, i) => 24 + i));
    expect(steps.at(-1)?.shown).toEqual(to);
  });

  it('reveals the events one at a time, in order, each at its own minute', () => {
    const steps = planReplay(from, to, FEED, 'normal');
    let previous = from.count;
    for (const s of steps) {
      expect(s.shown.count - previous).toBeLessThanOrEqual(1);
      if (s.shown.count > previous) {
        expect(FEED[s.shown.count - 1]!.minute).toBeLessThanOrEqual(s.shown.minute);
      }
      previous = s.shown.count;
    }
    expect(previous).toBe(FEED.length);
  });

  it('shows a goal in the score at its own step, not before', () => {
    const steps = planReplay(from, to, FEED, 'normal');
    const view = { feed: FEED, feed_offset: 0, home_goals: 1, away_goals: 1 } as unknown as MatchView;
    const before = steps.filter((s) => s.shown.minute < 29);
    expect(before.every((s) => scoreAt(view, s.shown.count)[0] === 0)).toBe(true);
    const goalStep = steps.find((s) => s.shown.count === FEED.indexOf(NEW[2]!) + 1);
    expect(goalStep?.shown.minute).toBe(29);
    expect(scoreAt(view, goalStep!.shown.count)).toEqual([1, 0]);
    expect(scoreAt(view, FEED.length)).toEqual([1, 1]);
  });

  it.each(['slow', 'normal', 'fast'] as ReplaySpeed[])(
    'lasts at most the budget for 20 minutes at speed %s',
    (speed) => {
      const to20 = { count: FEED.length, minute: 43 };
      const steps = planReplay({ count: OLD.length, minute: 23 }, to20, FEED, speed);
      expect(planDuration(steps)).toBeLessThanOrEqual(REPLAY_BUDGET_MS[speed] + 1e-6);
    },
  );

  it('is proportional to the elapsed minutes (RG2)', () => {
    const d = (m: number) =>
      planDuration(planReplay({ count: 0, minute: 0 }, { count: 0, minute: m }, [], 'normal'));
    expect(d(10)).toBeCloseTo(2000);
    expect(d(20)).toBeCloseTo(4000);
  });

  it('pauses after a goal, except in fast mode (RG3)', () => {
    const feed = [ev(10, 'goal'), ev(30)];
    const gaps = (speed: ReplaySpeed) => {
      const steps = planReplay({ count: 0, minute: 0 }, { count: 2, minute: 20 }, feed, speed);
      const i = steps.findIndex((s) => s.shown.count === 1);
      return steps[i + 1]!.delay - steps[i]!.delay;
    };
    expect(gaps('normal')).toBeGreaterThanOrEqual(GOAL_PAUSE_MS.normal - 1);
    expect(gaps('fast')).toBeLessThan(GOAL_PAUSE_MS.normal);
    expect(GOAL_PAUSE_MS.fast).toBe(0);
  });

  it('reveals events at once when no minute elapsed', () => {
    const steps = planReplay({ count: 0, minute: 10 }, { count: 2, minute: 10 }, [ev(10), ev(10)], 'slow');
    expect(steps).toEqual([{ delay: 0, shown: { count: 2, minute: 10 } }]);
  });
});

const fv = (feed: MatchEvent[], feed_offset: number) => ({ feed, feed_offset }) as unknown as MatchView;

describe('sliding feed window (absolute indices)', () => {
  // 100 events seen, then 3 new ones while the 40-event window slides by 3.
  const filler = Array.from({ length: 100 }, (_, i) => ev(i < 50 ? 10 : 20));
  const added = [ev(25, 'corner'), ev(26, 'goal', 'home'), ev(27, 'foul')];
  const window = [...filler, ...added].slice(-40);
  const m = { feed: window, feed_offset: 63, home_goals: 1, away_goals: 0 } as unknown as MatchView;

  it('scores relative to the absolute count', () => {
    expect(scoreAt(m, 100)).toEqual([0, 0]);
    expect(scoreAt(m, 101)).toEqual([0, 0]);
    expect(scoreAt(m, 102)).toEqual([1, 0]);
  });

  it('plans only the new events, one at a time', () => {
    const steps = planReplay({ count: 100, minute: 24 }, { count: 103, minute: 27 }, window, 'normal', 63);
    expect(steps.map((x) => x.shown.count).filter((c, i, a) => c !== a[i - 1])).toEqual([100, 101, 102, 103]);
  });

  it('counts up to a minute as an absolute index', () => {
    expect(countUpTo(m, 26)).toBe(102);
  });
});

describe('countUpTo', () => {
  it('counts the leading events up to a minute', () => {
    expect(countUpTo(fv(FEED, 0), 24)).toBe(OLD.length + 1);
    expect(countUpTo(fv(FEED, 0), 4)).toBe(0);
  });
});
