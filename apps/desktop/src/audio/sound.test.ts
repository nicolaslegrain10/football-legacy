import { describe, expect, it } from 'vitest';
import type { MatchView } from '@fl/game-contracts';
import { cuesForMatchUpdate, sound } from './sound';

function view(p: Partial<MatchView>): MatchView {
  return {
    fixture: { id: 1, week: 3, home: 1, away: 2, result: null },
    minute: 10,
    total_minutes: 70,
    home_goals: 0,
    away_goals: 0,
    protagonist_side: 'home',
    protagonist_on_pitch: true,
    feed: [],
    feed_offset: 0,
    home_stats: {} as MatchView['home_stats'],
    away_stats: {} as MatchView['away_stats'],
    intervention: null,
    last_result: null,
    finished: false,
    lineup: {} as MatchView['lineup'],
    qte_played: 0,
    qte_target: 0,
    ...p,
  };
}

describe('match sound cues', () => {
  it('whistles at kick-off', () => {
    expect(cuesForMatchUpdate(null, view({}))).toEqual(['whistle']);
  });
  it('cheers for our goals and groans for theirs', () => {
    const a = view({});
    expect(cuesForMatchUpdate(a, view({ home_goals: 1 }))).toEqual(['goal_for']);
    expect(cuesForMatchUpdate(a, view({ away_goals: 1 }))).toEqual(['goal_against']);
    const away = view({ protagonist_side: 'away' });
    expect(cuesForMatchUpdate(away, view({ protagonist_side: 'away', away_goals: 1 }))).toEqual(['goal_for']);
  });
  it('blows the final whistle once', () => {
    const a = view({ minute: 69 });
    const b = view({ minute: 70, finished: true });
    expect(cuesForMatchUpdate(a, b)).toEqual(['whistle_end']);
    expect(cuesForMatchUpdate(b, b)).toEqual([]);
  });
  it('is silent without Web Audio and when muted', () => {
    sound.configure({ volume: 0.5, muted: true });
    expect(() => sound.play('goal_for')).not.toThrow();
    expect(sound.log.at(-1)).toBe('goal_for');
  });
});
