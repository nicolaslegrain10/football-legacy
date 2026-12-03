import { describe, expect, it } from 'vitest';
import fr from '../../../../game-data/localization/fr.json';
import en from '../../../../game-data/localization/en.json';
import { translate } from './index';

describe('i18n', () => {
  it('interpolates parameters', () => {
    expect(translate('fr', 'common.season_week', { season: 2, week: 5 })).toBe('Saison 2, semaine 5');
    expect(translate('en', 'common.season_week', { season: 2, week: 5 })).toBe('Season 2, week 5');
  });
  it('falls back to the key when missing', () => {
    expect(translate('en', 'does.not.exist')).toBe('does.not.exist');
  });
  it('fr and en define exactly the same keys', () => {
    expect(Object.keys(en).sort()).toEqual(Object.keys(fr).sort());
  });
  it('placeholders match between languages', () => {
    const ph = (s: string) => (s.match(/\{\w+\}/g) ?? []).sort().join();
    const frT = fr as Record<string, string>;
    const enT = en as Record<string, string>;
    for (const k of Object.keys(frT)) expect(ph(enT[k]!), k).toBe(ph(frT[k]!));
  });
});
