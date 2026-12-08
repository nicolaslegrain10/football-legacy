import { describe, expect, it } from 'vitest';
import abroad from '../../../game-data/clubs/abroad.json';
import academy from '../../../game-data/clubs/academy_u16.json';
import regional from '../../../game-data/clubs/regional_u14.json';
import senior from '../../../game-data/clubs/senior.json';
import nations from '../../../game-data/international/nations.json';
import {
  contrastRatio,
  MIN_NON_TEXT_CONTRAST,
  paletteContrasts,
  QTE_COLORS,
  qtePalette,
  toPhaser,
} from './palette';

/** Every `*_color` value found in the data files (clubs and national teams). */
function dataColours(): string[] {
  const out = new Set<string>();
  const walk = (v: unknown): void => {
    if (Array.isArray(v)) v.forEach(walk);
    else if (v && typeof v === 'object') {
      for (const [k, x] of Object.entries(v)) {
        if (k.endsWith('_color') && typeof x === 'string') out.add(x.toLowerCase());
        else walk(x);
      }
    }
  };
  [abroad, academy, regional, senior, nations].forEach(walk);
  return [...out].sort();
}

function expectReadable(accent: string, highContrast = false) {
  const ratios = paletteContrasts(qtePalette(accent, { highContrast }));
  for (const [name, ratio] of Object.entries(ratios)) {
    expect(ratio, `${accent} ${name}`).toBeGreaterThanOrEqual(MIN_NON_TEXT_CONTRAST);
  }
}

describe('QTE palette (FOO-30)', () => {
  it('computes WCAG contrast ratios', () => {
    expect(contrastRatio('#000000', '#ffffff')).toBeCloseTo(21, 5);
    expect(contrastRatio('#2563eb', '#2563eb')).toBeCloseTo(1, 5);
    // Values from the audit: the old club-coloured cursor on the pitch.
    expect(contrastRatio('#2563eb', QTE_COLORS.pitch)).toBeCloseTo(2.39, 1);
  });

  it('converts colours for Phaser', () => {
    expect(toPhaser('#1d3a2f')).toBe(0x1d3a2f);
    expect(toPhaser('#fff')).toBe(0xffffff);
  });

  it('finds the club colours in game-data', () => {
    const colours = dataColours();
    expect(colours.length).toBeGreaterThan(20);
    expect(colours).toContain('#2563eb');
  });

  it('keeps ≥ 3:1 between cursor, zone and pitch for every colour in game-data', () => {
    for (const c of dataColours()) {
      expectReadable(c);
      expectReadable(c, true);
    }
  });

  it('blue club #2563eb: cursor vs zone and zone vs pitch ≥ 3:1', () => {
    const r = paletteContrasts(qtePalette('#2563eb'));
    expect(r.cursorVsZone).toBeGreaterThanOrEqual(3);
    expect(r.zoneVsPitch).toBeGreaterThanOrEqual(3);
  });

  it('pitch-green club #1d3a2f: cursor stays distinct from pitch and zone', () => {
    const p = qtePalette('#1d3a2f');
    expectReadable('#1d3a2f');
    // The club colour is only a ring; the cursor itself never takes it.
    expect(p.cursorFill).toBe(QTE_COLORS.chalk);
    expect(p.cursorRing).toBe('#1d3a2f');
    // Unreadable on the pitch, so other player marks fall back to chalk.
    expect(p.mark).toBe(QTE_COLORS.chalk);
  });

  it('keeps a readable club colour for player marks', () => {
    expect(qtePalette('#facc15').mark).toBe('#facc15');
  });

  it('falls back to a default accent for missing or invalid colours', () => {
    expect(qtePalette(undefined).cursorRing).toBe(QTE_COLORS.flood);
    expect(qtePalette('not-a-colour').cursorRing).toBe(QTE_COLORS.flood);
  });

  it('frames the zone in every mode, thicker in high contrast', () => {
    const normal = qtePalette('#2563eb');
    const hc = qtePalette('#2563eb', { highContrast: true });
    expect(normal.zoneBorderWidth).toBeGreaterThanOrEqual(2);
    expect(hc.zoneBorderWidth).toBeGreaterThan(normal.zoneBorderWidth);
    expect(hc.notchLength).toBeGreaterThan(normal.notchLength);
  });
});
