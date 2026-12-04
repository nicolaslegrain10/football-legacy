import { describe, expect, it } from 'vitest';
import { render } from '@testing-library/react';
import { Illustration, sceneForOutcome, sceneForSituation, type Scene } from './Illustration';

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

describe('Illustration', () => {
  it.each(SCENES)('renders the %s scene as an accessible image', (scene) => {
    const { getByRole } = render(<Illustration scene={scene} shirt="#2563eb" label={`scene ${scene}`} />);
    const svg = getByRole('img', { name: `scene ${scene}` });
    expect(svg.getAttribute('data-scene')).toBe(scene);
  });

  it('uses unique SVG ids per instance', () => {
    const { container } = render(
      <>
        <Illustration scene="dive" shirt="#000" label="a" />
        <Illustration scene="dive" shirt="#fff" label="b" />
      </>,
    );
    const ids = [...container.querySelectorAll('[id]')].map((e) => e.id);
    expect(new Set(ids).size).toBe(ids.length);
  });

  it('maps every match situation to a scene', () => {
    const situations = [
      'edge_of_box',
      'in_box_chance',
      'counterattack',
      'cross_incoming',
      'penalty',
      'pressing_trigger',
      'attacker_dribbling',
      'through_ball_defence',
      'aerial_duel',
      'shot_to_block',
      'keeper_shot',
      'keeper_one_on_one',
      'keeper_cross',
      'penalty_against',
      'keeper_distribution',
    ];
    for (const s of situations) expect(sceneForSituation(s)).not.toBe('eye');
    expect(sceneForOutcome('goal')).toBe('celebrate');
    expect(sceneForOutcome('wide')).toBeNull();
  });
});
