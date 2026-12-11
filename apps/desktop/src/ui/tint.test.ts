import { describe, expect, it } from 'vitest';
import { parseHex, tintPixels } from './tint';

describe('shirt tint by mask', () => {
  it('parses hex colours and rejects garbage', () => {
    expect(parseHex('#2563eb')).toEqual([37, 99, 235]);
    expect(parseHex('f00')).toEqual([255, 0, 0]);
    expect(parseHex('nope')).toEqual([255, 255, 255]);
  });

  it('multiplies the colour only where the mask is white', () => {
    // pixel 0: masked (white), pixel 1: unmasked (black), pixel 2: half masked
    const figure = new Uint8ClampedArray([200, 200, 200, 255, 200, 200, 200, 255, 200, 200, 200, 255]);
    const mask = new Uint8ClampedArray([255, 255, 255, 255, 0, 0, 0, 255, 128, 128, 128, 255]);
    const out = tintPixels(figure, mask, '#ff0000');
    expect([...out.slice(0, 4)]).toEqual([200, 0, 0, 255]);
    expect([...out.slice(4, 8)]).toEqual([200, 200, 200, 255]);
    expect(out[8]).toBe(200);
    expect(out[9]).toBeGreaterThan(90);
    expect(out[9]).toBeLessThan(110);
    expect(figure[1]).toBe(200); // input untouched
  });

  it('tints the opponent shirts with the rival mask, independently of the club mask', () => {
    // pixel 0: club shirt, pixel 1: rival shirt, pixel 2: neither
    const figure = new Uint8ClampedArray([200, 200, 200, 255, 200, 200, 200, 255, 200, 200, 200, 255]);
    const club = new Uint8ClampedArray([255, 255, 255, 255, 0, 0, 0, 255, 0, 0, 0, 255]);
    const rival = new Uint8ClampedArray([0, 0, 0, 255, 255, 255, 255, 255, 0, 0, 0, 255]);
    const out = tintPixels(figure, club, '#ff0000', { mask: rival, colour: '#0000ff' });
    expect([...out.slice(0, 4)]).toEqual([200, 0, 0, 255]);
    expect([...out.slice(4, 8)]).toEqual([0, 0, 200, 255]);
    expect([...out.slice(8, 12)]).toEqual([200, 200, 200, 255]);
  });
});
