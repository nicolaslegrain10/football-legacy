import { describe, expect, it } from 'vitest';
import type { OutcomeKind, SituationKind } from '@fl/game-contracts';
import { artForResult } from './Illustration';
import { manifest } from './artManifest';

// `satisfies Record<…, true>` forces these lists to follow the engine contract.
const OUTCOMES = Object.keys({
  goal: true,
  saved: true,
  blocked: true,
  wide: true,
  assist_chance: true,
  kept_possession: true,
  lost_ball: true,
  corner_won: true,
  foul_won: true,
  penalty_won: true,
  ball_won: true,
  no_effect: true,
  cleared: true,
  foul_conceded: true,
  shot_conceded: true,
  goal_conceded: true,
  keeper_save: true,
  penalty_conceded: true,
} satisfies Record<OutcomeKind, true>);
const SITUATIONS = Object.keys({
  edge_of_box: true,
  in_box_chance: true,
  counterattack: true,
  cross_incoming: true,
  penalty: true,
  pressing_trigger: true,
  attacker_dribbling: true,
  through_ball_defence: true,
  aerial_duel: true,
  shot_to_block: true,
  keeper_shot: true,
  keeper_one_on_one: true,
  keeper_cross: true,
  penalty_against: true,
  keeper_distribution: true,
} satisfies Record<SituationKind, true>);

describe('result variants', () => {
  const declared = manifest.scenes.flatMap((s) => s.variants.map((v) => `${s.id}/${v.id}`));
  const reached = new Set<string>();
  for (const situation of SITUATIONS) {
    for (const outcome of OUTCOMES) {
      const a = artForResult(situation, outcome);
      if (a) reached.add(`${a.scene}/${a.variant}`);
    }
  }

  it('every variant of the manifest is reached by at least one (situation, outcome)', () => {
    expect(declared.length).toBe(10);
    expect(declared.filter((v) => !reached.has(v))).toEqual([]);
  });

  it('every variant that can be chosen exists in the manifest', () => {
    expect([...reached].filter((v) => !declared.includes(v))).toEqual([]);
  });

  it('maps representative results to the expected scene and variant', () => {
    expect(artForResult('in_box_chance', 'goal')).toEqual({ scene: 'strike', variant: 'goal' });
    expect(artForResult('in_box_chance', 'wide')).toEqual({ scene: 'strike', variant: 'miss' });
    expect(artForResult('penalty', 'saved')).toEqual({ scene: 'penalty', variant: 'saved' });
    expect(artForResult('keeper_shot', 'keeper_save')).toEqual({ scene: 'dive', variant: 'save' });
    expect(artForResult('keeper_shot', 'goal_conceded')).toEqual({ scene: 'dive', variant: 'beaten' });
    expect(artForResult('attacker_dribbling', 'ball_won')).toEqual({ scene: 'tackle', variant: 'won' });
    expect(artForResult('attacker_dribbling', 'lost_ball')).toEqual({ scene: 'tackle', variant: 'lost' });
    expect(artForResult('keeper_distribution', 'goal')).toBeNull();
  });
});
