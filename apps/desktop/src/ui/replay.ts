import type { MatchEvent, MatchView, ReplaySpeed } from '@fl/game-contracts';

// FOO-49: pacing of the match between two interventions. The engine has already
// simulated everything; this module only decides when each already-simulated
// event is revealed. No match rule lives here.

/** Maximum replay time for 20 minutes of play, per speed (RG2), in ms. */
export const REPLAY_BUDGET_MS: Record<ReplaySpeed, number> = { slow: 8000, normal: 4000, fast: 1500 };
/** Pause after a goal (RG3), in ms. */
export const GOAL_PAUSE_MS: Record<ReplaySpeed, number> = { slow: 600, normal: 600, fast: 0 };

const REFERENCE_MINUTES = 20;

/** What the player has seen so far: events revealed and the clock. */
export interface Shown {
  count: number;
  minute: number;
}

export interface ReplayStep {
  /** Wait before applying this step, in ms. */
  delay: number;
  shown: Shown;
}

export const isGoal = (e: MatchEvent) => e.kind === 'goal' || e.kind === 'penalty_goal';

/** RG1: the events a new view adds to the previous feed, in order. */
export function newEvents(prev: readonly MatchEvent[], next: readonly MatchEvent[]): MatchEvent[] {
  return next.length > prev.length ? next.slice(prev.length) : [];
}

/** Score as the player sees it: the view's score minus the goals not yet revealed. */
export function scoreAt(m: MatchView, count: number): [number, number] {
  let home = m.home_goals;
  let away = m.away_goals;
  for (const e of m.feed.slice(count)) {
    if (!isGoal(e)) continue;
    if (e.side === 'home') home -= 1;
    else away -= 1;
  }
  return [Math.max(0, home), Math.max(0, away)];
}

/** Number of leading feed events that happened at or before `minute`. */
export function countUpTo(feed: readonly MatchEvent[], minute: number): number {
  let n = 0;
  while (n < feed.length && (feed[n]?.minute ?? Infinity) <= minute) n += 1;
  return n;
}

/**
 * Steps from `from` to `to`: the clock advances minute by minute and each new
 * event appears one at a time, in feed order, once the clock reaches its
 * minute. The summed delays never exceed the speed's budget scaled to the
 * elapsed minutes (goal pauses included).
 */
export function planReplay(
  from: Shown,
  to: Shown,
  feed: readonly MatchEvent[],
  speed: ReplaySpeed,
): ReplayStep[] {
  const minutes = to.minute - from.minute;
  if (minutes <= 0) return to.count > from.count ? [{ delay: 0, shown: to }] : [];
  const budget = (REPLAY_BUDGET_MS[speed] * minutes) / REFERENCE_MINUTES;
  const goals = feed.slice(from.count, to.count).filter(isGoal).length;
  // Pauses may take at most half of the budget so the clock keeps moving.
  const pause = goals > 0 ? Math.min(GOAL_PAUSE_MS[speed], (budget * 0.5) / goals) : 0;
  const perMinute = (budget - pause * goals) / minutes;
  // An event is revealed at its minute, clamped to the replayed span.
  const tickOf = (e: MatchEvent) => Math.min(to.minute, Math.max(from.minute + 1, e.minute));
  const steps: ReplayStep[] = [];
  let count = from.count;
  let carry = 0;
  for (let minute = from.minute + 1; minute <= to.minute; minute += 1) {
    const batch: MatchEvent[] = [];
    for (let e = feed[count]; e && count + batch.length < to.count && tickOf(e) <= minute; ) {
      batch.push(e);
      e = feed[count + batch.length];
    }
    // The minute's time slice is shared between the clock tick and its events.
    const slice = perMinute / (batch.length + 1);
    steps.push({ delay: slice + carry, shown: { count, minute } });
    carry = 0;
    for (const e of batch) {
      count += 1;
      steps.push({ delay: slice + carry, shown: { count, minute } });
      carry = isGoal(e) ? pause : 0;
    }
  }
  return steps;
}

/** Advance of a plan after `elapsedSteps` steps; handy for tests. */
export function planDuration(steps: readonly ReplayStep[]): number {
  return steps.reduce((t, s) => t + s.delay, 0);
}
