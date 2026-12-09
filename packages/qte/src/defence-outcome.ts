// Staging of the end of a defensive or goalkeeper action (FOO-8). The engine
// resolves the action and returns, with the result, the cue that was played,
// the verdict and the point where the ball ends up (`DefenceFinish`). This
// module only turns them into frames: the ball and the defender end exactly
// where the engine's outcome says (ball won = ball at the defender's feet, goal
// = ball in and keeper beaten, foul = whistle). No game rule decides anything.

import type { DefenceFinish, OutcomeKind } from '@fl/game-contracts';
import { AERIAL_TRACK, GOAL, targetPx } from './defence-gesture';
import { INTERCEPT_TRACK, passEndpoints, RUSH } from './defence';
import { clamp01 } from './logic';

export type Ending = 'success' | 'foul' | 'goal' | 'wide' | 'failed';

/** What the staging must show for an engine outcome. */
export function endingOf(outcome: OutcomeKind): Ending {
  switch (outcome) {
    case 'ball_won':
    case 'cleared':
    case 'keeper_save':
    case 'kept_possession':
    case 'assist_chance':
    case 'saved':
    case 'blocked':
      return 'success';
    case 'foul_conceded':
    case 'penalty_conceded':
      return 'foul';
    case 'goal_conceded':
    case 'goal':
      return 'goal';
    case 'wide':
      return 'wide';
    default:
      return 'failed';
  }
}

export interface Point {
  x: number;
  y: number;
}

export interface ReplayFrame {
  ball: Point;
  /** The defender or keeper played. */
  me: Point;
  /** The attacker or opponent concerned, if any. */
  other: Point | null;
  /** Whistle: the action was a foul. */
  whistle: boolean;
  ending: Ending;
}

/** Minimum distance (px) between the keeper and the ball for a goal. */
export const BEATEN_PX = 28;

interface Plan {
  ball: [Point, Point];
  me: [Point, Point];
  other: Point | null;
}

const lerp = (a: Point, b: Point, k: number): Point => ({
  x: a.x + (b.x - a.x) * k,
  y: a.y + (b.y - a.y) * k,
});
const ease = (k: number) => 1 - (1 - clamp01(k)) ** 2;

/** Start and end points of the ball and of the defender, in scene pixels. */
export function planOf(finish: DefenceFinish, ending: Ending): Plan {
  const cue = finish.cue;
  const won = ending === 'success';
  switch (cue.kind) {
    case 'tackle': {
      const side = finish.gesture_x ?? cue.attacker_side;
      const contact: Point = { x: 226, y: 150 + side * 30 };
      const pushed: Point = { x: 110, y: 150 + cue.attacker_side * 60 };
      const ballEnd = won || ending === 'foul' ? contact : pushed;
      return {
        ball: [{ x: 262, y: 150 + cue.attacker_side * 34 }, ballEnd],
        me: [{ x: 190, y: 150 }, contact],
        other: { x: 300, y: 150 },
      };
    }
    case 'intercept': {
      const { passer, receiver } = passEndpoints(cue.lane);
      const meY = INTERCEPT_TRACK.y0 + (finish.gesture_x ?? cue.lane) * INTERCEPT_TRACK.h;
      const me: Point = { x: INTERCEPT_TRACK.x, y: meY };
      return {
        ball: [passer, won ? me : receiver],
        me: [{ x: INTERCEPT_TRACK.x, y: 150 }, me],
        other: receiver,
      };
    }
    case 'aerial': {
      const x = (v: number) => AERIAL_TRACK.x0 + v * AERIAL_TRACK.w;
      const head = 240 - 60;
      const me: Point = { x: x(finish.gesture_x ?? cue.landing), y: head };
      const attacker: Point = { x: x(cue.attacker_at), y: head };
      const top: Point = { x: x(cue.landing), y: head - 140 };
      const clear: Point = { x: x(cue.landing) + (cue.landing < 0.5 ? 150 : -150), y: head - 90 };
      const ballEnd = won ? clear : ending === 'foul' ? { x: x(cue.landing), y: head } : attacker;
      return {
        ball: [top, ballEnd],
        me: [
          { x: x(cue.start), y: 210 },
          { ...me, y: won ? head - 26 : 210 },
        ],
        other: attacker,
      };
    }
    case 'save': {
      const aim: Point = { x: GOAL.x + finish.ball_x * GOAL.w, y: GOAL.y + finish.ball_y * GOAL.h };
      const start: Point = { x: GOAL.x + GOAL.w / 2, y: GOAL.y + GOAL.h - 50 };
      let meEnd: Point = aim;
      if (!won) {
        // Beaten: where he dived, kept clear of the ball.
        const dive: Point =
          finish.gesture_x != null && finish.gesture_y != null
            ? { x: GOAL.x + finish.gesture_x * GOAL.w, y: GOAL.y + finish.gesture_y * GOAL.h }
            : { x: GOAL.x + (1 - finish.ball_x) * GOAL.w, y: aim.y };
        meEnd =
          Math.hypot(dive.x - aim.x, dive.y - aim.y) >= BEATEN_PX
            ? dive
            : { x: aim.x + (dive.x >= aim.x ? 1 : -1) * BEATEN_PX, y: dive.y };
      }
      return { ball: [{ x: GOAL.x + GOAL.w / 2, y: 286 }, aim], me: [start, meEnd], other: null };
    }
    case 'rush_out': {
      const ballY = RUSH.centreY + cue.attacker_x * RUSH.halfWidthPx;
      const keeperY = RUSH.centreY + (finish.gesture_x ?? 0) * RUSH.halfWidthPx;
      const me: Point = { x: 150, y: keeperY };
      const ballStart: Point = { x: 284, y: ballY };
      const side = cue.attacker_x >= 0 ? 1 : -1;
      const ballEnd: Point = won
        ? me
        : ending === 'foul'
          ? { x: 170, y: ballY }
          : ending === 'wide'
            ? { x: RUSH.goalX - 20, y: RUSH.centreY + side * (RUSH.halfWidthPx + 40) }
            : { x: RUSH.goalX, y: RUSH.centreY };
      return {
        ball: [ballStart, ballEnd],
        me: [{ x: 80, y: RUSH.centreY }, me],
        other: { x: 300, y: ballY },
      };
    }
    case 'distribution': {
      const target = targetPx(finish.ball_x, finish.ball_y);
      const from: Point = { x: 320, y: 278 };
      const intercepted: Point = { x: target.x + 16, y: target.y - 12 };
      return { ball: [from, won ? target : intercepted], me: [from, from], other: target };
    }
  }
}

/** Frame at progress `p` (0..1) of the staging. */
export function replayFrame(p: number, finish: DefenceFinish, outcome: OutcomeKind): ReplayFrame {
  const ending = endingOf(outcome);
  const plan = planOf(finish, ending);
  return {
    ball: lerp(plan.ball[0], plan.ball[1], ease(p / 0.7)),
    me: lerp(plan.me[0], plan.me[1], ease(p / 0.5)),
    other: plan.other,
    whistle: ending === 'foul' && p > 0.6,
    ending,
  };
}
