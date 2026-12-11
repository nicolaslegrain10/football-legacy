import { describe, expect, it } from 'vitest';
import fr from '../../../../game-data/localization/fr.json';
import en from '../../../../game-data/localization/en.json';
import { qteTextKey } from './qteText';

const KINDS = [
  'timing',
  'direction',
  'sequence',
  'power',
  'strike',
  'contact',
  'penalty',
  'tackle',
  'intercept',
  'aerial',
  'save',
  'rush_out',
  'distribution',
  'dribble',
  'pass',
  'control',
];

describe('qteTextKey', () => {
  it('uses the touch wording of an untimed penalty on a finger', () => {
    expect(qteTextKey({ kind: 'penalty', untimed: true }, true)).toBe('qte.touch.penalty_untimed');
    expect(qteTextKey({ kind: 'penalty', untimed: true })).toBe('qte.penalty_untimed');
    expect(qteTextKey({ kind: 'penalty', untimed: false }, true)).toBe('qte.touch.penalty');
  });

  it.each([false, true])('every kind has its text in fr and en (touch: %s)', (touch) => {
    for (const kind of KINDS) {
      for (const untimed of [false, true]) {
        const key = qteTextKey({ kind, untimed }, touch);
        expect(fr, key).toHaveProperty([key]);
        expect(en, key).toHaveProperty([key]);
      }
    }
  });

  it('no touch text is left unread', () => {
    const read = new Set<string>();
    for (const kind of KINDS)
      for (const untimed of [false, true]) read.add(qteTextKey({ kind, untimed }, true));
    const unread = Object.keys(en).filter((k) => k.startsWith('qte.touch.') && !read.has(k));
    expect(unread).toEqual([]);
  });
});
